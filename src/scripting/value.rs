use crate::core::{
    TrackChoices, TrackValue,
    types::{Color, LatexSelection, Quad, valid_latex_mark},
};
use mlua::{FromLua, IntoLua, Lua, MetaMethod, Result, UserData, UserDataMethods, Value};

#[derive(Clone, Debug)]
pub(crate) struct ValueHandle(pub TrackValue);

impl UserData for ValueHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::ToString, |_, this, ()| Ok(this.0.to_string()));
        methods.add_meta_method(MetaMethod::Index, |_, this, name: String| {
            let index = if matches!(this.0, TrackValue::Quaternion(_)) {
                ["x", "y", "z", "w"]
                    .iter()
                    .position(|field| *field == name)
                    .ok_or_else(|| mlua::Error::runtime("Unknown quaternion component."))?
            } else {
                super::animation::channel(&this.0, &name)? as usize
            };
            let channels = match &this.0 {
                TrackValue::Vector2(v) => vec![v.x, v.y],
                TrackValue::Vector3(v) => vec![v.x, v.y, v.z],
                TrackValue::Quaternion(v) => vec![v.x, v.y, v.z, v.w],
                TrackValue::Color(v) => v.rgba().to_vec(),
                TrackValue::Quad(v) => vec![v.a, v.b, v.c, v.d],
                _ => Vec::new(),
            };

            channels
                .get(index)
                .copied()
                .ok_or_else(|| mlua::Error::runtime("Value component is out of range."))
        });

        for (op, subtract) in [(MetaMethod::Add, false), (MetaMethod::Sub, true)] {
            methods.add_meta_method(op, move |_, this, rhs: mlua::UserDataRef<ValueHandle>| {
                let sign = if subtract { -1.0 } else { 1.0 };
                let value = match (&this.0, &rhs.0) {
                    (TrackValue::Vector2(a), TrackValue::Vector2(b)) => {
                        TrackValue::Vector2(*a + *b * sign)
                    }
                    (TrackValue::Vector3(a), TrackValue::Vector3(b)) => {
                        TrackValue::Vector3(*a + *b * sign)
                    }
                    (TrackValue::Color(a), TrackValue::Color(b)) => {
                        TrackValue::Color(Color::from(std::array::from_fn::<_, 4, _>(|i| {
                            a.rgba()[i] + b.rgba()[i] * sign
                        })))
                    }
                    _ => {
                        return Err(mlua::Error::runtime(
                            "Arithmetic requires matching vectors or colors.",
                        ));
                    }
                };

                Ok(Self(value))
            });
        }

        methods.add_meta_method(MetaMethod::Mul, |_, this, rhs: Value| {
            let result = if let Value::Number(n) = rhs {
                scale(&this.0, n as f32)?
            } else if let Value::Integer(n) = rhs {
                scale(&this.0, n as f32)?
            } else if let (TrackValue::Quaternion(a), Value::UserData(rhs)) = (&this.0, rhs) {
                match &rhs.borrow::<Self>()?.0 {
                    TrackValue::Quaternion(b) => TrackValue::Quaternion(*a * *b),
                    TrackValue::Vector3(b) => TrackValue::Vector3(*a * *b),
                    _ => {
                        return Err(mlua::Error::runtime(
                            "Rotation requires a quaternion or vec3.",
                        ));
                    }
                }
            } else {
                return Err(mlua::Error::runtime("Expected a scalar multiplier."));
            };

            result.validate().map_err(mlua::Error::runtime)?;

            Ok(Self(result))
        });
        methods.add_meta_method(MetaMethod::Div, |_, this, n: f32| {
            Ok(Self(scale(&this.0, 1.0 / n)?))
        });
        methods.add_meta_method(MetaMethod::Unm, |_, this, ()| {
            Ok(Self(scale(&this.0, -1.0)?))
        });
        methods.add_method("dot", |_, this, other: mlua::UserDataRef<Self>| {
            match (&this.0, &other.0) {
                (TrackValue::Vector2(a), TrackValue::Vector2(b)) => Ok(a.dot(*b)),
                (TrackValue::Vector3(a), TrackValue::Vector3(b)) => Ok(a.dot(*b)),
                _ => Err(mlua::Error::runtime("Dot product needs matching vectors.")),
            }
        });
        methods.add_method("cross", |_, this, other: mlua::UserDataRef<Self>| {
            match (&this.0, &other.0) {
                (TrackValue::Vector3(a), TrackValue::Vector3(b)) => {
                    Ok(Self(TrackValue::Vector3(a.cross(*b))))
                }
                _ => Err(mlua::Error::runtime("Cross product needs vec3 values.")),
            }
        });
        methods.add_method("length", |_, this, ()| match this.0 {
            TrackValue::Vector2(v) => Ok(v.length()),
            TrackValue::Vector3(v) => Ok(v.length()),
            _ => Err(mlua::Error::runtime("Expected a vector.")),
        });
        methods.add_method("normalized", |_, this, ()| match this.0 {
            TrackValue::Vector2(v) => Ok(Self(TrackValue::Vector2(v.normalize_or_zero()))),
            TrackValue::Vector3(v) => Ok(Self(TrackValue::Vector3(v.normalize_or_zero()))),
            TrackValue::Quaternion(v) => Ok(Self(TrackValue::Quaternion(v.normalize()))),
            _ => Err(mlua::Error::runtime("Expected a vector or quaternion.")),
        });
        methods.add_method(
            "lerp",
            |_, this, (other, t): (mlua::UserDataRef<Self>, f32)| {
                if std::mem::discriminant(&this.0) != std::mem::discriminant(&other.0)
                    || !t.is_finite()
                {
                    return Err(mlua::Error::runtime(
                        "Interpolation needs compatible finite values.",
                    ));
                }

                Ok(Self(this.0.lerp(&other.0, t)))
            },
        );

        for (name, index) in [("set_r", 0), ("set_g", 1), ("set_b", 2), ("set_a", 3)] {
            methods.add_method(name, move |lua, this, value: Value| {
                let TrackValue::Color(color) = this.0 else {
                    return Err(mlua::Error::runtime("Expected a color."));
                };

                let mut rgba = color.rgba();
                rgba[index] = number(&value)?;

                ValueHandle(TrackValue::Color(Color::from(rgba))).into_lua(lua)
            });
        }
    }
}

fn number(value: &Value) -> Result<f32> {
    match value {
        Value::Integer(value) => Ok(*value as f32),
        Value::Number(value) => Ok(*value as f32),
        _ => Err(mlua::Error::runtime("Expected a color number.")),
    }
}

fn scale(value: &TrackValue, n: f32) -> Result<TrackValue> {
    let value = match value {
        TrackValue::Vector2(v) => TrackValue::Vector2(*v * n),
        TrackValue::Vector3(v) => TrackValue::Vector3(*v * n),
        TrackValue::Color(v) => TrackValue::Color(Color::from(v.rgba().map(|v| v * n))),
        TrackValue::Quad(v) => TrackValue::Quad(Quad::new(v.a * n, v.b * n, v.c * n, v.d * n)),
        _ => return Err(mlua::Error::runtime("Expected a vector, color or quad.")),
    };

    value.validate().map_err(mlua::Error::runtime)?;

    Ok(value)
}

pub(crate) fn to_lua(lua: &Lua, value: TrackValue) -> Result<Value> {
    match value {
        TrackValue::Bool(v) => v.into_lua(lua),
        TrackValue::U32(v) => v.into_lua(lua),
        TrackValue::I32(v) => v.into_lua(lua),
        TrackValue::F32(v) => v.into_lua(lua),
        TrackValue::String(v) => v.into_lua(lua),
        TrackValue::CodeRanges(v) => super::code::ranges_to_lua(lua, &v),
        TrackValue::LatexSelection(v) => lua.create_sequence_from(v.marks())?.into_lua(lua),
        TrackValue::Enum(v) => v.into_lua(lua),
        TrackValue::Paint(v) if v.gradient.is_none() => {
            ValueHandle(TrackValue::Color(v.color)).into_lua(lua)
        }
        other => ValueHandle(other).into_lua(lua),
    }
}

pub(super) fn latex_selection(lua: &Lua, value: Value) -> Result<LatexSelection> {
    let mark = |value: Value| {
        let id = match value {
            Value::String(value) => value.to_str()?.to_owned(),
            Value::Integer(value) => value.to_string(),
            Value::Number(_) => lua
                .coerce_integer(value)?
                .map(|id| id.to_string())
                .ok_or_else(|| {
                    mlua::Error::runtime("Numeric LaTeX mark identifiers must be integers.")
                })?,
            _ => {
                return Err(mlua::Error::runtime(
                    "Expected an integer or string LaTeX mark identifier.",
                ));
            }
        };

        if !valid_latex_mark(&id) {
            return Err(mlua::Error::runtime(
                "A LaTeX mark identifier needs letters, digits, underscores, or hyphens.",
            ));
        }

        Ok(id)
    };

    let marks = match value {
        Value::Nil => Vec::new(),
        Value::Table(table) => {
            let length = table.raw_len();
            let mut marks = Vec::new();

            for pair in table.pairs::<Value, Value>() {
                let (key, value) = pair?;
                if !matches!(key, Value::Integer(index) if index > 0 && index as usize <= length) {
                    return Err(mlua::Error::runtime(
                        "Expected a list of LaTeX mark identifiers.",
                    ));
                }

                marks.push(mark(value)?);
            }

            if marks.len() != length {
                return Err(mlua::Error::runtime(
                    "Expected a list of LaTeX mark identifiers.",
                ));
            }

            marks
        }
        value => vec![mark(value)?],
    };

    Ok(LatexSelection::new(marks))
}

fn named_color(name: &str) -> Option<Color> {
    if name.eq_ignore_ascii_case("transparent") {
        return Some(Color::TRANSPARENT);
    }

    let [r, g, b] = match name.to_ascii_lowercase().as_str() {
        "red" => [255, 0, 0],
        "green" => [0, 128, 0],
        "blue" => [0, 0, 255],
        "yellow" => [255, 255, 0],
        "orange" => [255, 165, 0],
        "purple" => [128, 0, 128],
        "pink" => [255, 192, 203],
        "cyan" | "aqua" => [0, 255, 255],
        "magenta" | "fuchsia" => [255, 0, 255],
        "black" => [0, 0, 0],
        "white" => [255, 255, 255],
        "gray" | "grey" => [128, 128, 128],
        "maroon" => [128, 0, 0],
        "olive" => [128, 128, 0],
        "lime" => [0, 255, 0],
        "teal" => [0, 128, 128],
        "navy" => [0, 0, 128],
        "silver" => [192, 192, 192],
        "coral" => [255, 127, 80],
        "tomato" => [255, 99, 71],
        "salmon" => [250, 128, 114],
        "gold" => [255, 215, 0],
        "khaki" => [240, 230, 140],
        "turquoise" => [64, 224, 208],
        "violet" => [238, 130, 238],
        "indigo" => [75, 0, 130],
        "brown" => [165, 42, 42],
        "chocolate" => [210, 105, 30],
        "beige" => [245, 245, 220],
        "ivory" => [255, 255, 240],
        "lavender" => [230, 230, 250],
        "plum" => [221, 160, 221],
        "orchid" => [218, 112, 214],
        "crimson" => [220, 20, 60],
        "rebeccapurple" => [102, 51, 153],
        "dark_red" => [139, 0, 0],
        "dark_green" => [0, 100, 0],
        "dark_blue" => [0, 0, 139],
        "light_blue" => [173, 216, 230],
        "sky_blue" => [135, 206, 235],
        "steel_blue" => [70, 130, 180],
        "royal_blue" => [65, 105, 225],
        "forest_green" => [34, 139, 34],
        "sea_green" => [46, 139, 87],
        "slate_gray" => [112, 128, 144],
        _ => return None,
    };

    Some(Color::from([
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        1.0,
    ]))
}

fn hex_color(hex: &str) -> Result<Color> {
    if !matches!(hex.len(), 6 | 8) {
        return Err(mlua::Error::runtime(
            "Color needs six or eight hexadecimal digits.",
        ));
    }

    let n = u32::from_str_radix(hex, 16).map_err(mlua::Error::external)?;
    let n = if hex.len() == 6 { (n << 8) | 255 } else { n };

    Ok(Color::from([
        ((n >> 24) & 255) as f32 / 255.0,
        ((n >> 16) & 255) as f32 / 255.0,
        ((n >> 8) & 255) as f32 / 255.0,
        (n & 255) as f32 / 255.0,
    ]))
}

pub(crate) fn from_lua(
    lua: &Lua,
    value: Value,
    expected: &TrackValue,
    choices: TrackChoices,
) -> Result<TrackValue> {
    let compatible = match expected {
        TrackValue::Bool(_) => matches!(value, Value::Boolean(_)),
        TrackValue::CodeRanges(_) => matches!(value, Value::Table(_) | Value::Nil),
        TrackValue::LatexSelection(_) => matches!(
            value,
            Value::Table(_) | Value::Nil | Value::String(_) | Value::Integer(_) | Value::Number(_)
        ),
        TrackValue::String(_) | TrackValue::Enum(_) => matches!(value, Value::String(_)),
        TrackValue::F32(_) => matches!(value, Value::Integer(_) | Value::Number(_)),
        TrackValue::U32(_) | TrackValue::I32(_) => {
            matches!(value, Value::Integer(_))
                || matches!(value,Value::Number(v)if v.is_finite()&&v.fract()==0.0)
        }
        _ => matches!(value, Value::UserData(_)),
    };

    if !compatible {
        return Err(mlua::Error::runtime(
            "Track value has an incompatible Lua type.",
        ));
    }

    let result = match expected {
        TrackValue::Bool(_) => TrackValue::Bool(bool::from_lua(value, lua)?),
        TrackValue::CodeRanges(_) => TrackValue::CodeRanges(super::code::parse_ranges(lua, value)?),
        TrackValue::LatexSelection(_) => TrackValue::LatexSelection(latex_selection(lua, value)?),
        TrackValue::U32(_) => TrackValue::U32(u32::from_lua(value, lua)?),
        TrackValue::I32(_) => TrackValue::I32(i32::from_lua(value, lua)?),
        TrackValue::F32(_) => TrackValue::F32(f32::from_lua(value, lua)?),
        TrackValue::String(_) => TrackValue::String(String::from_lua(value, lua)?),
        TrackValue::Enum(_) => {
            let name = String::from_lua(value, lua)?;
            let TrackChoices::Enum(choices) = choices else {
                return Err(mlua::Error::runtime("Missing enum choices."));
            };

            TrackValue::Enum(
                choices
                    .iter()
                    .copied()
                    .find(|choice| *choice == name)
                    .ok_or_else(|| mlua::Error::runtime(format!("Unknown enum value '{name}'.")))?,
            )
        }
        _ => {
            let Value::UserData(value) = value else {
                return Err(mlua::Error::runtime("Expected a Kinematic value."));
            };
            let actual = value.borrow::<ValueHandle>()?.0.clone();
            let actual = match (expected, actual) {
                (TrackValue::Paint(_), TrackValue::Color(color)) => TrackValue::Paint(color.into()),
                (_, actual) => actual,
            };

            if std::mem::discriminant(&actual) != std::mem::discriminant(expected) {
                return Err(mlua::Error::runtime("Incompatible track value type."));
            }

            actual
        }
    };

    result.validate().map_err(mlua::Error::runtime)?;

    Ok(result)
}

pub(crate) fn register(lua: &Lua, api: &mlua::Table) -> Result<()> {
    api.set(
        "rect2",
        lua.create_function(|_, (x, y, width, height): (f32, f32, f32, f32)| {
            if ![x, y, width, height].iter().all(|v| v.is_finite()) || width < 0.0 || height < 0.0 {
                return Err(mlua::Error::runtime(
                    "Rectangle needs finite coordinates and nonnegative size.",
                ));
            }

            Ok(Rect2Handle(crate::core::types::Rect2::new(
                x, y, width, height,
            )))
        })?,
    )?;

    api.set(
        "rect3",
        lua.create_function(
            |_, (x, y, z, width, height, depth): (f32, f32, f32, f32, f32, f32)| {
                let values = [x, y, z, width, height, depth];
                if !values.iter().all(|value| value.is_finite())
                    || values[3..].iter().any(|value| *value < 0.0)
                {
                    return Err(mlua::Error::runtime(
                        "Rect3 needs finite coordinates and nonnegative size.",
                    ));
                }
                Ok(Rect3Handle(values))
            },
        )?,
    )?;

    api.set(
        "axis_angle",
        lua.create_function(|_, (axis, angle): (mlua::UserDataRef<ValueHandle>, f32)| {
            let TrackValue::Vector3(axis) = axis.0 else {
                return Err(mlua::Error::runtime("Rotation axis must be vec3."));
            };

            if !angle.is_finite() || !axis.is_finite() || axis.length_squared() < f32::EPSILON {
                return Err(mlua::Error::runtime(
                    "Rotation needs a finite angle and nonzero axis.",
                ));
            }

            Ok(ValueHandle(TrackValue::Quaternion(
                glam::Quat::from_axis_angle(axis.normalize(), angle),
            )))
        })?,
    )?;

    api.set(
        "vec2",
        lua.create_function(|_, (x, y): (f32, f32)| {
            Ok(ValueHandle(TrackValue::Vector2(glam::vec2(x, y))))
        })?,
    )?;

    api.set(
        "vec3",
        lua.create_function(|_, (x, y, z): (f32, f32, f32)| {
            Ok(ValueHandle(TrackValue::Vector3(glam::vec3(x, y, z))))
        })?,
    )?;

    api.set(
        "quat",
        lua.create_function(|_, (x, y, z, w): (f32, f32, f32, f32)| {
            let value = TrackValue::Quaternion(glam::Quat::from_xyzw(x, y, z, w));

            value.validate().map_err(mlua::Error::runtime)?;

            Ok(ValueHandle(value))
        })?,
    )?;

    api.set(
        "quad",
        lua.create_function(|_, (a, b, c, d): (f32, f32, f32, f32)| {
            Ok(ValueHandle(TrackValue::Quad(Quad::new(a, b, c, d))))
        })?,
    )?;

    api.set(
        "color",
        lua.create_function(|_, args: mlua::Variadic<Value>| {
            let color = if let Some(Value::String(value)) = args.first() {
                let value = value.to_str()?;

                if let Some(name) = value.strip_prefix('#') {
                    hex_color(name)?
                } else if let Some(color) = named_color(&value) {
                    color
                } else {
                    hex_color(&value)?
                }
            } else {
                let mut rgba = [0.0, 0.0, 0.0, 1.0];

                if !(3..=4).contains(&args.len()) {
                    return Err(mlua::Error::runtime("Color needs RGB or RGBA components."));
                }

                for (i, value) in args.iter().enumerate() {
                    rgba[i] = number(value)?;
                }

                Color::from(rgba)
            };

            Ok(ValueHandle(TrackValue::Color(color)))
        })?,
    )?;

    Ok(())
}

#[derive(Clone, Copy)]
pub(super) struct Rect2Handle(pub crate::core::types::Rect2);
impl UserData for Rect2Handle {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method(MetaMethod::Index, |_, this, name: String| {
            match name.as_str() {
                "x" => Ok(this.0.x),
                "y" => Ok(this.0.y),
                "width" => Ok(this.0.width),
                "height" => Ok(this.0.height),
                _ => Err(mlua::Error::runtime("Unknown rectangle field.")),
            }
        });

        m.add_method("size", |_, this, ()| {
            Ok(ValueHandle(TrackValue::Vector2(glam::vec2(
                this.0.width,
                this.0.height,
            ))))
        });

        for (name, anchor) in [
            (
                "middle",
                crate::core::types::Rect2::middle as fn(crate::core::types::Rect2) -> glam::Vec2,
            ),
            ("top", crate::core::types::Rect2::top),
            ("bottom", crate::core::types::Rect2::bottom),
            ("left", crate::core::types::Rect2::left),
            ("right", crate::core::types::Rect2::right),
            ("top_left", crate::core::types::Rect2::top_left),
            ("bottom_right", crate::core::types::Rect2::bottom_right),
            ("top_right", crate::core::types::Rect2::top_right),
            ("bottom_left", crate::core::types::Rect2::bottom_left),
        ] {
            m.add_method(name, move |_, this, ()| {
                Ok(ValueHandle(TrackValue::Vector2(anchor(this.0))))
            });
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Rect3Handle(pub [f32; 6]);
impl UserData for Rect3Handle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::Index, |_, this, name: String| {
            let index = ["x", "y", "z", "width", "height", "depth"]
                .iter()
                .position(|field| *field == name)
                .ok_or_else(|| mlua::Error::runtime("Unknown box field."))?;
            Ok(this.0[index])
        });

        methods.add_method("position", |_, this, ()| {
            Ok(ValueHandle(TrackValue::Vector3(glam::vec3(
                this.0[0], this.0[1], this.0[2],
            ))))
        });
        methods.add_method("size", |_, this, ()| {
            Ok(ValueHandle(TrackValue::Vector3(glam::vec3(
                this.0[3], this.0[4], this.0[5],
            ))))
        });
    }
}
