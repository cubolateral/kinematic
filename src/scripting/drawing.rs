use super::{
    extension::{self, ScriptObject, ScriptState},
    value::ValueHandle,
};
use crate::core::{
    TrackValue,
    components::{GeometryKey, Material, RenderContext3D, Simulation},
    objects::{
        global_matrix3d,
        latex_geometry::{FormulaGeometry, try_geometry},
    },
    types::{Color, Gradient, GradientGeometry, Paint, Vector2},
};
use mlua::{Lua, Result, Table, UserData, UserDataMethods, Value};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
    sync::{
        Arc, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

#[derive(Clone, Debug)]
pub(super) struct Matrix(pub glam::Mat4);
impl UserData for Matrix {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(
            mlua::MetaMethod::Mul,
            |_, this, rhs: mlua::UserDataRef<Self>| Ok(Self(this.0 * rhs.0)),
        );
        m.add_method("translate", |_, this, v: mlua::UserDataRef<ValueHandle>| {
            let TrackValue::Vector3(v) = v.0 else {
                return Err(mlua::Error::runtime("Translation needs vec3."));
            };

            Ok(Self(this.0 * glam::Mat4::from_translation(v)))
        });
        m.add_method("scale", |_, this, v: mlua::UserDataRef<ValueHandle>| {
            let TrackValue::Vector3(v) = v.0 else {
                return Err(mlua::Error::runtime("Scale needs vec3."));
            };

            Ok(Self(this.0 * glam::Mat4::from_scale(v)))
        });
        m.add_method("rotate", |_, this, v: mlua::UserDataRef<ValueHandle>| {
            let TrackValue::Quaternion(v) = v.0 else {
                return Err(mlua::Error::runtime("Rotation needs a quaternion."));
            };

            Ok(Self(this.0 * glam::Mat4::from_quat(v)))
        });
    }
}
#[derive(Clone)]
struct PathHandle {
    builder: skia_safe::PathBuilder,
    snapshot: std::cell::OnceCell<skia_safe::Path>,
}

impl PathHandle {
    fn snapshot(&self) -> skia_safe::Path {
        self.snapshot
            .get_or_init(|| self.builder.snapshot())
            .clone()
    }

    fn builder_mut(&mut self) -> &mut skia_safe::PathBuilder {
        self.snapshot.take();

        &mut self.builder
    }
}

impl UserData for PathHandle {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method_mut("move_to", |_, this, (x, y): (f32, f32)| {
            finite(&[x, y])?;

            this.builder_mut().move_to((x, y));

            Ok(())
        });
        m.add_method_mut("line_to", |_, this, (x, y): (f32, f32)| {
            finite(&[x, y])?;

            this.builder_mut().line_to((x, y));

            Ok(())
        });
        m.add_method_mut(
            "quad_to",
            |_, this, (x1, y1, x2, y2): (f32, f32, f32, f32)| {
                finite(&[x1, y1, x2, y2])?;

                this.builder_mut().quad_to((x1, y1), (x2, y2));

                Ok(())
            },
        );
        m.add_method_mut(
            "cubic_to",
            |_, this, (x1, y1, x2, y2, x3, y3): (f32, f32, f32, f32, f32, f32)| {
                finite(&[x1, y1, x2, y2, x3, y3])?;

                this.builder_mut().cubic_to((x1, y1), (x2, y2), (x3, y3));

                Ok(())
            },
        );
        m.add_method_mut("close", |_, this, ()| {
            this.builder_mut().close();

            Ok(())
        });
    }
}
fn finite(values: &[f32]) -> Result<()> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(mlua::Error::runtime("Drawing coordinates must be finite."))
    }
}
#[derive(Clone)]
pub(super) struct MeshHandle(Arc<MeshData>);
struct MeshData {
    id: u64,
    mesh: three_d::CpuMesh,
    explicit_normals: bool,
}
impl std::fmt::Debug for MeshHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Mesh").field(&self.0.id).finish()
    }
}
impl UserData for MeshHandle {}
static NEXT_MESH: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static MESHES: RefCell<HashMap<u64, Vec<Weak<MeshData>>>> = RefCell::new(HashMap::new());
}

fn mesh_key(mesh: &three_d::CpuMesh) -> u64 {
    let (three_d::Positions::F32(positions), three_d::Indices::U32(indices)) =
        (&mesh.positions, &mesh.indices)
    else {
        unreachable!("Lua meshes use f32 positions and u32 indices.");
    };
    let mut hash = DefaultHasher::new();
    let vec3_bits = |v: &three_d::Vec3| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];

    positions.len().hash(&mut hash);
    for position in positions {
        vec3_bits(position).hash(&mut hash);
    }
    indices.hash(&mut hash);
    if let Some(normals) = &mesh.normals {
        for normal in normals {
            vec3_bits(normal).hash(&mut hash);
        }
    }
    if let Some(uvs) = &mesh.uvs {
        for uv in uvs {
            [uv.x.to_bits(), uv.y.to_bits()].hash(&mut hash);
        }
    }
    mesh.colors.hash(&mut hash);

    hash.finish()
}

fn same_mesh(existing: &MeshData, b: &three_d::CpuMesh) -> bool {
    let a = &existing.mesh;

    matches!((&a.positions, &b.positions),
        (three_d::Positions::F32(a), three_d::Positions::F32(b)) if a == b)
        && matches!((&a.indices, &b.indices),
            (three_d::Indices::U32(a), three_d::Indices::U32(b)) if a == b)
        && existing.explicit_normals == b.normals.is_some()
        && (!existing.explicit_normals || a.normals == b.normals)
        && a.uvs == b.uvs
        && a.colors == b.colors
}
thread_local! {
    static DRAWING_TYPEFACE: Option<skia_safe::Typeface> = skia_safe::FontMgr::default()
        .legacy_make_typeface(None, skia_safe::FontStyle::normal());
}

const TEXT_CACHE_SLOTS: usize = 256;

struct CachedText {
    text: String,
    typeface: u32,
    size: u32,
    blob: skia_safe::TextBlob,
}

thread_local! {
    static DRAWING_TEXT: RefCell<[Option<CachedText>; TEXT_CACHE_SLOTS]> =
        const { RefCell::new([const { None }; TEXT_CACHE_SLOTS]) };
}

fn text_blob(text: String, font: &skia_safe::Font) -> Option<skia_safe::TextBlob> {
    if text.len() > 1024 {
        return skia_safe::TextBlob::from_str(text, font);
    }

    let typeface = font.typeface().unique_id();
    let size = font.size().to_bits();
    let mut hash = DefaultHasher::new();
    (&text, typeface, size).hash(&mut hash);
    let slot = hash.finish() as usize % TEXT_CACHE_SLOTS;

    DRAWING_TEXT.with_borrow_mut(|cache| {
        let cached = &mut cache[slot];
        if let Some(cached) = cached
            && cached.text == text
            && cached.typeface == typeface
            && cached.size == size
        {
            return Some(cached.blob.clone());
        }

        let blob = skia_safe::TextBlob::from_str(&text, font)?;
        *cached = Some(CachedText {
            text,
            typeface,
            size,
            blob: blob.clone(),
        });

        Some(blob)
    })
}

pub(super) fn release_unused() {
    MESHES.with(|cache| {
        cache.borrow_mut().retain(|_, meshes| {
            meshes.retain(|mesh| mesh.strong_count() > 0);
            !meshes.is_empty()
        })
    });
}

pub(super) fn register(lua: &Lua, api: &Table) -> Result<()> {
    for name in ["gradient_linear", "gradient_radial", "gradient_sweep"] {
        api.set(
            name,
            lua.create_function(move |_, options: Table| {
                Ok(ValueHandle(TrackValue::Paint(gradient(name, &options)?)))
            })?,
        )?;
    }

    api.set(
        "path",
        lua.create_function(|_, ()| {
            Ok(PathHandle {
                builder: skia_safe::PathBuilder::new(),
                snapshot: std::cell::OnceCell::new(),
            })
        })?,
    )?;

    api.set(
        "mat4",
        lua.create_function(|_, values: Option<Vec<f32>>| {
            let matrix = if let Some(values) = values {
                finite(&values)?;

                let values: [f32; 16] = values.try_into().map_err(|_| {
                    mlua::Error::runtime("Matrix needs sixteen column-major values.")
                })?;

                glam::Mat4::from_cols_array(&values)
            } else {
                glam::Mat4::IDENTITY
            };

            Ok(Matrix(matrix))
        })?,
    )?;

    api.set(
        "mesh",
        lua.create_function(|_, options: Table| {
            let vertices = options.get::<Vec<Vec<f32>>>("vertices")?;

            if vertices.is_empty() || vertices.len() > 1_000_000 {
                return Err(mlua::Error::runtime(
                    "Mesh needs between one and one million vertices.",
                ));
            }

            let vector3 = |v: Vec<f32>| -> Result<three_d::Vec3> {
                finite(&v)?;

                if v.len() != 3 {
                    return Err(mlua::Error::runtime("Mesh vertex needs three components."));
                }

                Ok(three_d::vec3(v[0], v[1], v[2]))
            };
            let positions = vertices
                .into_iter()
                .map(vector3)
                .collect::<Result<Vec<_>>>()?;
            let mut indices = options.get::<Vec<u32>>("indices")?;

            if !indices.len().is_multiple_of(3)
                || indices.len() > 3_000_000
                || indices
                    .iter()
                    .any(|i| *i == 0 || *i as usize > positions.len())
            {
                return Err(mlua::Error::runtime(
                    "Mesh indices must be one-based valid triangles.",
                ));
            }

            for index in &mut indices {
                *index -= 1;
            }

            let normals = options
                .get::<Option<Vec<Vec<f32>>>>("normals")?
                .map(|vs| vs.into_iter().map(vector3).collect::<Result<Vec<_>>>())
                .transpose()?;
            let uvs = options
                .get::<Option<Vec<Vec<f32>>>>("uvs")?
                .map(|vs| {
                    vs.into_iter()
                        .map(|v| {
                            finite(&v)?;

                            if v.len() != 2 {
                                return Err(mlua::Error::runtime("UV needs two components."));
                            }

                            Ok(three_d::vec2(v[0], v[1]))
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .transpose()?;
            let colors = options
                .get::<Option<Vec<mlua::UserDataRef<ValueHandle>>>>("colors")?
                .map(|vs| {
                    vs.into_iter()
                        .map(|v| {
                            let TrackValue::Color(c) = v.0 else {
                                return Err(mlua::Error::runtime(
                                    "Vertex color needs a color value.",
                                ));
                            };
                            let c = c.rgba().map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8);

                            Ok(three_d::Srgba::new(c[0], c[1], c[2], c[3]))
                        })
                        .collect::<Result<Vec<_>>>()
                })
                .transpose()?;

            if normals.as_ref().is_some_and(|v| v.len() != positions.len())
                || uvs.as_ref().is_some_and(|v| v.len() != positions.len())
                || colors.as_ref().is_some_and(|v| v.len() != positions.len())
            {
                return Err(mlua::Error::runtime(
                    "Mesh attributes must match the vertex count.",
                ));
            }

            let mut mesh = three_d::CpuMesh {
                positions: three_d::Positions::F32(positions),
                indices: three_d::Indices::U32(indices),
                normals,
                uvs,
                colors,
                ..Default::default()
            };

            let explicit_normals = mesh.normals.is_some();
            let key = mesh_key(&mesh);

            Ok(MESHES.with(|cache| {
                let mut cache = cache.borrow_mut();

                if cache.len().is_multiple_of(256) && !cache.contains_key(&key) {
                    cache.retain(|_, meshes| meshes.iter().any(|mesh| mesh.strong_count() > 0));
                }

                let meshes = cache.entry(key).or_default();
                meshes.retain(|mesh| mesh.strong_count() > 0);

                if let Some(existing) = meshes
                    .iter()
                    .filter_map(Weak::upgrade)
                    .find(|existing| same_mesh(existing, &mesh))
                {
                    return MeshHandle(existing);
                };

                if !explicit_normals {
                    mesh.compute_normals();
                }

                let data = Arc::new(MeshData {
                    explicit_normals,
                    id: NEXT_MESH.fetch_add(1, Ordering::Relaxed),
                    mesh,
                });

                meshes.push(Arc::downgrade(&data));

                MeshHandle(data)
            }))
        })?,
    )?;

    Ok(())
}

enum Command2D {
    Save,
    Restore,
    Layer(f32),
    Translate(f32, f32),
    Scale(f32, f32),
    Rotate(f32),
    Clip(skia_safe::Path),
    Path(skia_safe::Path, skia_safe::Paint),
    Rect(skia_safe::Rect, skia_safe::Paint),
    Circle(skia_safe::Point, f32, skia_safe::Paint),
    Text(Option<skia_safe::TextBlob>, f32, f32, skia_safe::Paint),
    Latex(Rc<FormulaGeometry>, f32, f32, f32, skia_safe::Paint),
    Image(skia_safe::Image, skia_safe::Rect),
}
#[derive(Clone)]
struct Context2D {
    active: Rc<Cell<bool>>,
    commands: Rc<RefCell<Vec<Command2D>>>,
    depth: Rc<Cell<u32>>,
}
impl Context2D {
    fn push(&self, command: Command2D) -> Result<()> {
        if !self.active.get() {
            return Err(mlua::Error::runtime("Drawing context has expired."));
        }

        let mut commands = self.commands.borrow_mut();

        if commands.len() >= 100_000 {
            return Err(mlua::Error::runtime("Drawing exceeds 100000 commands."));
        }

        commands.push(command);

        Ok(())
    }
}
fn gradient_point(options: &Table, key: &str) -> Result<Vector2> {
    let point = match options.get::<Value>(key)? {
        Value::UserData(value) => match value.borrow::<ValueHandle>()?.0 {
            TrackValue::Vector2(point) => point,
            _ => {
                return Err(mlua::Error::runtime(
                    "Expected a vec2 for the gradient point.",
                ));
            }
        },
        Value::Table(table) => {
            let coordinates = table.sequence_values::<f32>().collect::<Result<Vec<_>>>()?;
            let [x, y] = coordinates.as_slice() else {
                return Err(mlua::Error::runtime(
                    "Gradient points need two coordinates.",
                ));
            };

            Vector2::new(*x, *y)
        }
        _ => return Err(mlua::Error::runtime("Expected a gradient point.")),
    };

    finite(&point.to_array())?;

    Ok(point)
}

fn gradient_color(value: &ValueHandle) -> Result<Color> {
    match value.0 {
        TrackValue::Color(color) => {
            finite(&color.rgba())?;

            Ok(color)
        }
        _ => Err(mlua::Error::runtime("Gradient stops need colors.")),
    }
}

fn gradient(name: &str, options: &Table) -> Result<Paint> {
    let geometry = match name {
        "gradient_linear" => GradientGeometry::Linear {
            from: gradient_point(options, "from")?,
            to: gradient_point(options, "to")?,
        },
        "gradient_radial" => {
            let center = gradient_point(options, "center")?;
            let radius = options.get::<f32>("radius")?;

            if !radius.is_finite() || radius <= 0.0 {
                return Err(mlua::Error::runtime(
                    "Gradient radius must be finite and positive.",
                ));
            }

            GradientGeometry::Radial { center, radius }
        }
        "gradient_sweep" => {
            let center = gradient_point(options, "center")?;
            let start_angle = options.get::<Option<f32>>("start_angle")?.unwrap_or(0.0);

            finite(&[start_angle])?;

            GradientGeometry::Sweep {
                center,
                start_angle: start_angle.rem_euclid(std::f32::consts::TAU),
            }
        }
        _ => unreachable!(),
    };
    let tile = match options.get::<Option<String>>("tile")?.as_deref() {
        None | Some("clamp") => skia_safe::TileMode::Clamp,
        Some("repeat") => skia_safe::TileMode::Repeat,
        Some("mirror") => skia_safe::TileMode::Mirror,
        _ => {
            return Err(mlua::Error::runtime(
                "Gradient tile must be clamp, repeat, or mirror.",
            ));
        }
    };
    let (colors, positions) = match (
        options.get::<Option<Table>>("colors")?,
        options.get::<Option<Table>>("stops")?,
    ) {
        (Some(colors), None) => (
            colors
                .sequence_values::<mlua::UserDataRef<ValueHandle>>()
                .map(|color| color.and_then(|color| gradient_color(&color)))
                .collect::<Result<Vec<_>>>()?,
            None,
        ),
        (None, Some(stops)) => {
            let mut colors = Vec::new();
            let mut positions = Vec::new();

            for stop in stops.sequence_values::<Table>() {
                let stop = stop?;
                let position = stop.get::<f32>(1)?;

                if !(0.0..=1.0).contains(&position)
                    || positions
                        .last()
                        .is_some_and(|previous| position <= *previous)
                {
                    return Err(mlua::Error::runtime(
                        "Gradient stop positions must increase strictly from 0 to 1.",
                    ));
                }

                let color = stop.get::<mlua::UserDataRef<ValueHandle>>(2)?;

                colors.push(gradient_color(&color)?);
                positions.push(position);
            }

            (colors, Some(positions))
        }
        _ => {
            return Err(mlua::Error::runtime(
                "Specify either gradient colors or gradient stops.",
            ));
        }
    };

    if colors.len() < 2 {
        return Err(mlua::Error::runtime("Gradient needs at least two colors."));
    }

    let gradient = Gradient::new(geometry, &colors, positions.as_deref(), tile)
        .ok_or_else(|| mlua::Error::runtime("Invalid gradient."))?;

    Ok(Paint {
        gradient: Some(Arc::new(gradient)),
        ..Paint::default()
    })
}

fn paint(value: Value, stroke: Option<f32>) -> Result<skia_safe::Paint> {
    let paint = match value {
        Value::UserData(value) => match &value.borrow::<ValueHandle>()?.0 {
            TrackValue::Color(color) => (*color).into(),
            TrackValue::Paint(paint) => paint.clone(),
            _ => return Err(mlua::Error::runtime("Paint needs a color or gradient.")),
        },
        Value::Table(options) => gradient("gradient_linear", &options)?,
        _ => return Err(mlua::Error::runtime("Paint needs a color or gradient.")),
    };
    let mut paint = paint.to_skia(1.0, None);

    if let Some(width) = stroke {
        finite(&[width])?;

        if width < 0.0 {
            return Err(mlua::Error::runtime("Stroke width must be nonnegative."));
        }

        paint
            .set_style(skia_safe::paint::Style::Stroke)
            .set_stroke_width(width);
    }

    Ok(paint)
}
impl UserData for Context2D {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("save", |_, this, ()| {
            this.push(Command2D::Save)?;

            this.depth.set(this.depth.get() + 1);

            Ok(())
        });
        m.add_method("restore", |_, this, ()| {
            if this.depth.get() == 0 {
                return Err(mlua::Error::runtime("Unbalanced drawing restore."));
            }

            this.push(Command2D::Restore)?;

            this.depth.set(this.depth.get() - 1);

            Ok(())
        });
        m.add_method("layer", |_, this, alpha: f32| {
            finite(&[alpha])?;

            if !(0.0..=1.0).contains(&alpha) {
                return Err(mlua::Error::runtime(
                    "Layer opacity must be between zero and one.",
                ));
            }

            this.push(Command2D::Layer(alpha))?;

            this.depth.set(this.depth.get() + 1);

            Ok(())
        });
        m.add_method("translate", |_, this, (x, y): (f32, f32)| {
            finite(&[x, y])?;

            this.push(Command2D::Translate(x, y))
        });
        m.add_method("scale", |_, this, (x, y): (f32, f32)| {
            finite(&[x, y])?;

            this.push(Command2D::Scale(x, y))
        });
        m.add_method("rotate", |_, this, r: f32| {
            finite(&[r])?;

            this.push(Command2D::Rotate(r))
        });
        m.add_method("clip", |_, this, path: mlua::UserDataRef<PathHandle>| {
            this.push(Command2D::Clip(path.snapshot()))
        });
        m.add_method(
            "fill",
            |_, this, (path, color): (mlua::UserDataRef<PathHandle>, Value)| {
                this.push(Command2D::Path(path.snapshot(), paint(color, None)?))
            },
        );
        m.add_method(
            "stroke",
            |_, this, (path, color, width): (mlua::UserDataRef<PathHandle>, Value, f32)| {
                this.push(Command2D::Path(path.snapshot(), paint(color, Some(width))?))
            },
        );
        m.add_method(
            "rect",
            |_, this, (x, y, w, h, color): (f32, f32, f32, f32, Value)| {
                finite(&[x, y, w, h])?;

                this.push(Command2D::Rect(
                    skia_safe::Rect::from_xywh(x, y, w, h).sorted(),
                    paint(color, None)?,
                ))
            },
        );
        m.add_method(
            "circle",
            |_, this, (x, y, r, color): (f32, f32, f32, Value)| {
                finite(&[x, y, r])?;

                if r < 0.0 {
                    return Err(mlua::Error::runtime("Circle radius must be nonnegative."));
                }

                this.push(Command2D::Circle(
                    skia_safe::Point::new(x, y),
                    r,
                    paint(color, None)?,
                ))
            },
        );
        m.add_method(
            "image",
            |_,
             this,
             (image, x, y, width, height): (
                mlua::UserDataRef<super::resources::ImageHandle>,
                f32,
                f32,
                f32,
                f32,
            )| {
                finite(&[x, y, width, height])?;

                if width < 0.0 || height < 0.0 {
                    return Err(mlua::Error::runtime("Image size must be nonnegative."));
                }

                this.push(Command2D::Image(
                    super::resources::image(&image).clone(),
                    skia_safe::Rect::from_xywh(x, y, width, height),
                ))
            },
        );
        m.add_method(
            "text",
            |_,
             this,
             (text, x, y, size, color, font): (
                String,
                f32,
                f32,
                f32,
                Value,
                Option<mlua::UserDataRef<super::resources::FontHandle>>,
            )| {
                finite(&[x, y, size])?;

                if !(0.0..=4096.0).contains(&size) || text.len() > 100_000 {
                    return Err(mlua::Error::runtime("Text exceeds drawing limits."));
                }

                let font = if let Some(font) = font {
                    font.0.skia_font(size)
                } else {
                    skia_safe::Font::new(
                        DRAWING_TYPEFACE
                            .with(Clone::clone)
                            .ok_or_else(|| mlua::Error::runtime("No drawing font is available."))?,
                        size,
                    )
                };

                this.push(Command2D::Text(
                    text_blob(text, &font),
                    x,
                    y,
                    paint(color, None)?,
                ))
            },
        );
        m.add_method(
            "latex",
            |_, this, (text, x, y, size, color): (String, f32, f32, f32, Value)| {
                finite(&[x, y, size])?;

                if !(0.0..=4096.0).contains(&size) || text.len() > 100_000 {
                    return Err(mlua::Error::runtime("LaTeX exceeds drawing limits."));
                }

                let paint = paint(color, None)?;
                let geometry = try_geometry(&text).map_err(mlua::Error::runtime)?;

                this.push(Command2D::Latex(geometry, x, y, size, paint))
            },
        );
    }
}
fn arguments(
    runtime: &super::runtime::Runtime,
    world: &hecs::World,
    entity: hecs::Entity,
) -> Result<Table> {
    let props = runtime.lua.create_table()?;
    let uniforms = runtime.lua.create_table()?;

    for target in super::native::tracks(world, entity) {
        let fields = if target.uniform_name().is_some() {
            &uniforms
        } else {
            &props
        };

        let value = if runtime.building.get() {
            runtime
                .animator
                .borrow()
                .sample_scheduled(
                    world,
                    &crate::core::TrackAddress {
                        entity,
                        storage: target.clone(),
                    },
                    None,
                    runtime,
                )
                .map_err(mlua::Error::runtime)?
        } else {
            target.get(world, entity)
        };

        fields.set(target.name(), super::value::to_lua(&runtime.lua, value)?)?;
    }

    props.set("uniforms", extension::readonly(&runtime.lua, uniforms)?)?;

    let state = world
        .get::<&Simulation>(entity)
        .ok()
        .map(|s| s.read_state::<ScriptState, _>(|s| s.data.clone()))
        .unwrap_or(super::snapshot::Snapshot::Nil);
    if matches!(state, super::snapshot::Snapshot::Table(_)) {
        let load_state = runtime
            .lua
            .create_function(move |lua, ()| state.readonly_value(lua))?;
        extension::readonly(&runtime.lua, (props, load_state))
    } else {
        props.set("state", state.value(&runtime.lua)?)?;
        extension::readonly(&runtime.lua, props)
    }
}
pub(super) fn bounds_2d(world: &hecs::World, entity: hecs::Entity) -> skia_safe::Rect {
    let result = (|| {
        let id = world
            .get::<&ScriptObject>(entity)
            .map_err(mlua::Error::external)?
            .runtime;
        let runtime = extension::runtime(id)?;
        let callback = runtime
            .callbacks
            .borrow()
            .get(&entity)
            .and_then(|c| c.bounds.clone());
        let Some(callback) = callback else {
            return Ok(skia_safe::Rect::new_empty());
        };
        let receiver = arguments(&runtime, world, entity)?;
        let bounds = runtime.draw_call(|| callback.call::<mlua::AnyUserData>(receiver))?;
        let bounds = bounds.borrow::<super::value::Rect2Handle>()?.0;

        Ok(skia_safe::Rect::from_xywh(
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
        ))
    })();

    match result {
        Ok(bounds) => bounds,
        Err(error) => {
            report(world, entity, "Bounds", error);

            skia_safe::Rect::new_empty()
        }
    }
}
pub(super) fn bounds_3d(world: &hecs::World, entity: hecs::Entity) -> (glam::Vec3, glam::Vec3) {
    let result = (|| {
        let id = world
            .get::<&ScriptObject>(entity)
            .map_err(mlua::Error::external)?
            .runtime;
        let runtime = extension::runtime(id)?;
        let callback = runtime
            .callbacks
            .borrow()
            .get(&entity)
            .and_then(|c| c.bounds.clone());
        let Some(callback) = callback else {
            return Ok((glam::Vec3::ZERO, glam::Vec3::ZERO));
        };
        let receiver = arguments(&runtime, world, entity)?;
        let bounds = runtime.draw_call(|| callback.call::<mlua::AnyUserData>(receiver))?;
        let [x, y, z, width, height, depth] = bounds.borrow::<super::value::Rect3Handle>()?.0;
        let min = glam::vec3(x, y, z);

        Ok((min, min + glam::vec3(width, height, depth)))
    })();

    match result {
        Ok(bounds) => bounds,
        Err(error) => {
            report(world, entity, "Bounds", error);

            (glam::Vec3::ZERO, glam::Vec3::ZERO)
        }
    }
}
fn report(world: &hecs::World, entity: hecs::Entity, phase: &str, error: mlua::Error) {
    if let Ok(object) = world.get::<&ScriptObject>(entity) {
        if let Ok(runtime) = extension::runtime(object.runtime) {
            runtime
                .errors
                .borrow_mut()
                .push(runtime.diagnostic(phase, entity, error));
        }
    }
}
pub(super) fn draw_2d(
    world: &hecs::World,
    entity: hecs::Entity,
    canvas: &skia_safe::Canvas,
    _opacity: f32,
) {
    let result = (|| {
        let id = world
            .get::<&ScriptObject>(entity)
            .map_err(mlua::Error::external)?
            .runtime;
        let runtime = extension::runtime(id)?;
        let callback = runtime
            .callbacks
            .borrow()
            .get(&entity)
            .and_then(|c| c.draw.clone());
        let Some(callback) = callback else {
            return Ok(());
        };
        let context = Context2D {
            active: Rc::new(Cell::new(true)),
            commands: Rc::new(RefCell::new(Vec::new())),
            depth: Rc::new(Cell::new(0)),
        };
        let receiver = arguments(&runtime, world, entity)?;
        let result = runtime.draw_call(|| callback.call::<()>((receiver, context.clone())));

        context.active.set(false);
        let commands = context.commands.take();

        result?;

        if context.depth.get() != 0 {
            return Err(mlua::Error::runtime("Unbalanced drawing save/layer."));
        }

        let save = canvas.save();

        for command in commands.iter() {
            match command {
                Command2D::Save => {
                    canvas.save();
                }
                Command2D::Restore => {
                    canvas.restore();
                }
                Command2D::Layer(alpha) => {
                    let mut paint = skia_safe::Paint::default();

                    paint.set_alpha_f(*alpha);

                    canvas.save_layer(&skia_safe::canvas::SaveLayerRec::default().paint(&paint));
                }
                Command2D::Translate(x, y) => {
                    canvas.translate((*x, *y));
                }
                Command2D::Scale(x, y) => {
                    canvas.scale((*x, *y));
                }
                Command2D::Rotate(r) => {
                    canvas.rotate(r.to_degrees(), None);
                }
                Command2D::Clip(path) => {
                    canvas.clip_path(path, None, true);
                }
                Command2D::Path(path, paint) => {
                    canvas.draw_path(path, paint);
                }
                Command2D::Rect(rect, paint) => {
                    canvas.draw_rect(rect, paint);
                }
                Command2D::Circle(center, radius, paint) => {
                    canvas.draw_circle(*center, *radius, paint);
                }
                Command2D::Text(blob, x, y, paint) => {
                    if let Some(blob) = blob {
                        canvas.draw_text_blob(blob, (*x, *y), paint);
                    }
                }
                Command2D::Latex(geometry, x, y, size, paint) => {
                    if *size == 0.0 {
                        continue;
                    }

                    let mut matrix = skia_safe::Matrix::scale((*size, *size));

                    matrix.post_translate((*x, *y));

                    for part in &geometry.parts {
                        let path = part.path.with_transform(&matrix);

                        if let Some(color) = part.color {
                            let mut paint = paint.clone();
                            let [r, g, b, a] = color.rgba();

                            paint.set_shader(None);
                            paint.set_color4f(skia_safe::Color4f::new(r, g, b, a), None);
                            canvas.draw_path(&path, &paint);
                        } else {
                            canvas.draw_path(&path, paint);
                        }
                    }
                }
                Command2D::Image(image, rect) => {
                    canvas.draw_image_rect(image, None, *rect, &skia_safe::Paint::default());
                }
            }
        }

        canvas.restore_to_count(save);

        Ok(())
    })();

    if let Err(error) = result {
        report(world, entity, "Draw", error);
    }
}
#[derive(Clone)]
struct Context3D {
    active: Rc<Cell<bool>>,
    commands: Rc<RefCell<Vec<(MeshHandle, glam::Mat4)>>>,
}
impl UserData for Context3D {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method(
            "mesh",
            |_,
             this,
             (mesh, matrix): (
                mlua::UserDataRef<MeshHandle>,
                Option<mlua::UserDataRef<Matrix>>,
            )| {
                if !this.active.get() {
                    return Err(mlua::Error::runtime("Drawing context has expired."));
                }

                if this.commands.borrow().len() >= 100_000 {
                    return Err(mlua::Error::runtime(
                        "Mesh submissions exceed the frame limit.",
                    ));
                }

                this.commands
                    .borrow_mut()
                    .push((mesh.clone(), matrix.map_or(glam::Mat4::IDENTITY, |m| m.0)));

                Ok(())
            },
        );
        m.add_method(
            "instances",
            |_,
             this,
             (mesh, matrices): (
                mlua::UserDataRef<MeshHandle>,
                Vec<mlua::UserDataRef<Matrix>>,
            )| {
                if !this.active.get() || matrices.len() + this.commands.borrow().len() > 100_000 {
                    return Err(mlua::Error::runtime(
                        "Invalid drawing context or instance count.",
                    ));
                }

                this.commands
                    .borrow_mut()
                    .extend(matrices.into_iter().map(|m| (mesh.clone(), m.0)));

                Ok(())
            },
        );
    }
}
pub(super) fn draw_3d(
    world: &hecs::World,
    entity: hecs::Entity,
    render: &mut RenderContext3D<'_>,
) -> std::result::Result<(), String> {
    let result = (|| {
        let id = world
            .get::<&ScriptObject>(entity)
            .map_err(mlua::Error::external)?
            .runtime;
        let runtime = extension::runtime(id)?;
        let callback = runtime
            .callbacks
            .borrow()
            .get(&entity)
            .and_then(|c| c.draw.clone());
        let Some(callback) = callback else {
            return Ok(());
        };
        let context = Context3D {
            active: Rc::new(Cell::new(true)),
            commands: Rc::new(RefCell::new(Vec::new())),
        };
        let receiver = arguments(&runtime, world, entity)?;
        let result = runtime.draw_call(|| callback.call::<()>((receiver, context.clone())));

        context.active.set(false);
        let commands = context.commands.take();

        result?;

        let material = world
            .get::<&Material>(entity)
            .map_err(mlua::Error::external)?;
        let global = global_matrix3d(world, entity);

        for (mesh, matrix) in commands.iter() {
            render
                .render_material(
                    GeometryKey::new::<MeshData>(mesh.0.id),
                    || mesh.0.mesh.clone(),
                    global * *matrix,
                    &material,
                )
                .map_err(mlua::Error::runtime)?;
        }

        Ok(())
    })();

    result.map_err(|error: mlua::Error| {
        world
            .get::<&ScriptObject>(entity)
            .ok()
            .and_then(|object| extension::runtime(object.runtime).ok())
            .map_or_else(
                || format!("Draw {entity:?}: {error}"),
                |runtime| runtime.diagnostic("Draw", entity, &error),
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_mesh_cache_distinguishes_vertex_positions() {
        let lua = Lua::new();
        let api = lua.create_table().unwrap();

        register(&lua, &api).unwrap();
        lua.globals().set("k", api).unwrap();

        let (first, repeated, different) = lua
            .load(
                r#"
local function mesh(x)
    return k.mesh {
        vertices = {{0, 0, 0}, {x, 0, 0}, {0, 1, 0}},
        indices = {1, 2, 3},
    }
end
return mesh(1), mesh(1), mesh(2)
"#,
            )
            .eval::<(mlua::AnyUserData, mlua::AnyUserData, mlua::AnyUserData)>()
            .unwrap();
        let first = first.borrow::<MeshHandle>().unwrap();
        let repeated = repeated.borrow::<MeshHandle>().unwrap();
        let different = different.borrow::<MeshHandle>().unwrap();

        assert!(Arc::ptr_eq(&first.0, &repeated.0));
        assert!(!Arc::ptr_eq(&first.0, &different.0));
    }

    #[test]
    fn cached_text_matches_direct_text_drawing() {
        let Some(face) = DRAWING_TYPEFACE.with(Clone::clone) else {
            return;
        };
        let font = skia_safe::Font::new(face, 18.0);
        let mut paint = skia_safe::Paint::default();
        paint.set_anti_alias(true);
        let mut direct = skia_safe::surfaces::raster_n32_premul((120, 32)).unwrap();
        let mut cached = skia_safe::surfaces::raster_n32_premul((120, 32)).unwrap();

        let first = text_blob("AV Café".to_owned(), &font).unwrap();
        let reused = text_blob("AV Café".to_owned(), &font).unwrap();
        direct
            .canvas()
            .draw_str("AV Café", (2.5, 24.0), &font, &paint);
        cached.canvas().draw_text_blob(&reused, (2.5, 24.0), &paint);

        assert_eq!(first.unique_id(), reused.unique_id());
        let direct = direct.peek_pixels().unwrap();
        let cached = cached.peek_pixels().unwrap();
        for y in 0..32 {
            for x in 0..120 {
                assert_eq!(direct.get_color((x, y)), cached.get_color((x, y)));
            }
        }
    }

    #[test]
    fn path_snapshots_preserve_queued_geometry_after_edits() {
        let mut path = PathHandle {
            builder: skia_safe::PathBuilder::new(),
            snapshot: std::cell::OnceCell::new(),
        };
        path.builder_mut().move_to((0.0, 0.0)).line_to((1.0, 1.0));

        let queued = path.snapshot();
        path.builder_mut().line_to((2.0, 2.0));

        assert_eq!(queued.bounds().right, 1.0);
        assert_eq!(path.snapshot().bounds().right, 2.0);
    }
}
