use std::{collections::HashMap, rc::Rc};

use glow::HasContext;

use crate::{
    core::{
        TrackValue,
        objects::{CanvasTexture, ImageShaderData, validate_shader_values},
    },
    renderer::{
        profile::{self, Stage},
        shader_programs::image_program,
        target::{Target, reset_gl},
    },
};

#[derive(PartialEq, Eq, Hash)]
struct ProgramKey {
    shader: u64,
    uniforms: Vec<String>,
    textures: Vec<String>,
}

struct Program {
    handle: glow::NativeProgram,
    uniforms: HashMap<String, (glow::NativeUniformLocation, u32)>,
}

impl Program {
    fn uniform(&self, name: &str) -> Result<&(glow::NativeUniformLocation, u32), String> {
        self.uniforms
            .get(name)
            .ok_or_else(|| format!("Image shader uniform `{name}` is missing or inactive."))
    }
}

pub(crate) struct ImageShaders {
    programs: HashMap<ProgramKey, Program>,
    max_texture_units: usize,
    vao: Option<glow::NativeVertexArray>,
    gl: Rc<glow::Context>,
}

impl ImageShaders {
    pub(crate) fn new(gl: &Rc<glow::Context>) -> Self {
        Self {
            programs: HashMap::new(),
            max_texture_units: unsafe { gl.get_parameter_i32(glow::MAX_TEXTURE_IMAGE_UNITS) }
                as usize,
            vao: None,
            gl: Rc::clone(gl),
        }
    }

    pub(crate) fn apply(
        &mut self,
        input: &Target,
        output: &Target,
        data: &ImageShaderData,
        time: f32,
        alpha: f32,
        texture: impl Fn(CanvasTexture) -> Option<glow::NativeTexture>,
    ) -> Result<(), String> {
        validate_shader_values(data)?;

        let vao = match self.vao {
            Some(vao) => vao,
            None => {
                let vao = unsafe { self.gl.create_vertex_array()? };

                self.vao = Some(vao);

                vao
            }
        };
        if data.textures.len() + 1 > self.max_texture_units {
            return Err(format!(
                "Image shader uses {} textures, but OpenGL supports {}.",
                data.textures.len() + 1,
                self.max_texture_units,
            ));
        }

        let gl = &self.gl;
        let program = Self::program(gl, &mut self.programs, data)?;
        let location = |name: &str| program.uniforms.get(name).map(|(location, _)| location);

        reset_gl(&self.gl, output.size);

        unsafe {
            self.gl
                .bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(output.framebuffer()));
            gl.use_program(Some(program.handle));
            gl.bind_vertex_array(Some(vao));

            bind_texture(gl, location("k_image"), 0, input.texture());
            gl.uniform_2_f32(
                location("k_resolution"),
                output.size.0 as f32,
                output.size.1 as f32,
            );
            gl.uniform_1_f32(location("k_time"), time);
            gl.uniform_1_f32(location("k_alpha"), alpha);

            for (name, value) in &data.uniforms {
                let (location, actual) = program.uniform(name)?;

                if let TrackValue::Color(value) = value {
                    let [r, g, b, a] = value.rgba();

                    match *actual {
                        glow::FLOAT_VEC3 => self.gl.uniform_3_f32(Some(location), r, g, b),
                        glow::FLOAT_VEC4 => self.gl.uniform_4_f32(Some(location), r, g, b, a),
                        _ => {
                            return Err(format!(
                                "Image shader uniform `{name}` has an incompatible GLSL type."
                            ));
                        }
                    }

                    continue;
                }

                let expected = match value {
                    TrackValue::F32(_) => glow::FLOAT,
                    TrackValue::Vector2(_) => glow::FLOAT_VEC2,
                    TrackValue::Vector3(_) => glow::FLOAT_VEC3,
                    TrackValue::Quad(_) | TrackValue::Quaternion(_) => glow::FLOAT_VEC4,
                    TrackValue::Color(_) => unreachable!(),
                    TrackValue::I32(_) => glow::INT,
                    TrackValue::U32(_) => glow::UNSIGNED_INT,
                    TrackValue::Bool(_) => glow::BOOL,
                    TrackValue::Enum(_)
                    | TrackValue::String(_)
                    | TrackValue::CodeRanges(_)
                    | TrackValue::LatexSelection(_)
                    | TrackValue::Paint(_) => {
                        unreachable!()
                    }
                };

                validate_uniform_type(name, *actual, expected)?;

                match value {
                    TrackValue::F32(value) => self.gl.uniform_1_f32(Some(location), *value),
                    TrackValue::Vector2(value) => {
                        self.gl.uniform_2_f32(Some(location), value.x, value.y)
                    }
                    TrackValue::Vector3(value) => {
                        self.gl
                            .uniform_3_f32(Some(location), value.x, value.y, value.z)
                    }
                    TrackValue::Quad(value) => {
                        let [x, y, z, w] = value.to_array();

                        self.gl.uniform_4_f32(Some(location), x, y, z, w)
                    }
                    TrackValue::Quaternion(value) => {
                        self.gl
                            .uniform_4_f32(Some(location), value.x, value.y, value.z, value.w)
                    }
                    TrackValue::Color(_) => unreachable!(),
                    TrackValue::I32(value) => self.gl.uniform_1_i32(Some(location), *value),
                    TrackValue::U32(value) => self.gl.uniform_1_u32(Some(location), *value),
                    TrackValue::Bool(value) => {
                        self.gl.uniform_1_i32(Some(location), i32::from(*value))
                    }
                    TrackValue::Enum(_)
                    | TrackValue::String(_)
                    | TrackValue::CodeRanges(_)
                    | TrackValue::LatexSelection(_)
                    | TrackValue::Paint(_) => {
                        unreachable!()
                    }
                }
            }

            for (index, (name, canvas)) in data.textures.iter().enumerate() {
                let (location, actual) = program.uniform(name)?;
                validate_uniform_type(name, *actual, glow::SAMPLER_2D)?;

                let texture = texture(*canvas)
                    .ok_or_else(|| format!("Image shader texture `{name}` is unavailable."))?;

                bind_texture(gl, Some(location), index as u32 + 1, texture);
            }

            profile::gpu(gl, Stage::ShaderEffect, || {
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            });
        }

        Ok(())
    }

    fn program<'a>(
        gl: &glow::Context,
        programs: &'a mut HashMap<ProgramKey, Program>,
        data: &ImageShaderData,
    ) -> Result<&'a Program, String> {
        // Omitted bindings retain their GLSL defaults in a separate program.
        let key = ProgramKey {
            shader: data.shader.id,
            uniforms: data.uniforms.keys().cloned().collect(),
            textures: data.textures.keys().cloned().collect(),
        };

        match programs.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => Ok(entry.into_mut()),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let handle = image_program(gl, &data.shader.source)?;
                let program = unsafe { inspect_program(gl, handle) };

                match program {
                    Ok(program) => Ok(entry.insert(program)),
                    Err(error) => {
                        unsafe { gl.delete_program(handle) };
                        Err(error)
                    }
                }
            }
        }
    }
}

unsafe fn inspect_program(
    gl: &glow::Context,
    handle: glow::NativeProgram,
) -> Result<Program, String> {
    let mut uniforms = HashMap::new();

    unsafe {
        for index in 0..gl.get_active_uniforms(handle) {
            if let Some(uniform) = gl.get_active_uniform(handle, index)
                && let Some(location) = gl.get_uniform_location(handle, &uniform.name)
            {
                uniforms.insert(uniform.name, (location, uniform.utype));
            }
        }

        let program = Program { handle, uniforms };
        for (name, expected) in [
            ("k_image", glow::SAMPLER_2D),
            ("k_resolution", glow::FLOAT_VEC2),
            ("k_time", glow::FLOAT),
            ("k_alpha", glow::FLOAT),
        ] {
            if gl.get_uniform_location(handle, name).is_some() {
                validate_uniform_type(name, program.uniform(name)?.1, expected)?;
            }
        }

        Ok(program)
    }
}

fn validate_uniform_type(name: &str, actual: u32, expected: u32) -> Result<(), String> {
    if actual != expected {
        return Err(format!(
            "Image shader uniform `{name}` has an incompatible GLSL type."
        ));
    }

    Ok(())
}

unsafe fn bind_texture(
    gl: &glow::Context,
    location: Option<&glow::NativeUniformLocation>,
    unit: u32,
    texture: glow::NativeTexture,
) {
    unsafe {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(texture));
        gl.uniform_1_i32(location, unit as i32);
    }
}

impl Drop for ImageShaders {
    fn drop(&mut self) {
        unsafe {
            for (_, program) in self.programs.drain() {
                self.gl.delete_program(program.handle);
            }

            if let Some(vao) = self.vao.take() {
                self.gl.delete_vertex_array(vao);
            }
        }
    }
}
