use std::{cell::RefCell, collections::HashMap, rc::Rc};

use glow::HasContext;

use crate::core::{TrackValue, shader_uniforms::ShaderUniforms};

pub(super) const IMAGE_VERTEX: &str = "#version 330 core
out vec2 k_uv;
void main() {
    vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    k_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
";

type ContextProvider = dyn Fn() -> Result<Rc<glow::Context>, String>;

thread_local! {
    static CONTEXT: RefCell<Option<Rc<ContextProvider>>> = RefCell::new(None);
}

pub(crate) fn with_context<T>(
    provider: impl Fn() -> Result<Rc<glow::Context>, String> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<Rc<ContextProvider>>);

    impl Drop for Restore {
        fn drop(&mut self) {
            CONTEXT.with(|context| context.replace(self.0.take()));
        }
    }

    let _restore = Restore(CONTEXT.with(|context| context.replace(Some(Rc::new(provider)))));

    run()
}

pub(crate) fn reflect(
    vertex: Option<&str>,
    fragment: &str,
    image: bool,
) -> Result<Option<ShaderUniforms>, String> {
    let Some(provider) = CONTEXT.with(|context| context.borrow().clone()) else {
        if cfg!(test) {
            return Ok(None);
        }

        return Err("Shader reflection needs an OpenGL context.".into());
    };
    let gl = provider()?;
    let program = if image {
        image_program(&gl, fragment)?
    } else {
        let vertex = vertex
            .map(str::to_owned)
            .unwrap_or_else(crate::core::components::mesh_reflection_vertex);

        link(
            &gl,
            &format!("#version 330 core\n{vertex}"),
            &format!("#version 330 core\n{fragment}"),
        )?
    };

    let uniforms = unsafe {
        let uniforms = (0..gl.get_active_uniforms(program))
            .filter_map(|index| {
                let uniform = gl.get_active_uniform(program, index)?;
                let name = &uniform.name;
                let base = uniform_base(name);

                if base.starts_with("gl_")
                    || !(if image {
                        crate::core::objects::valid_binding_name(base)
                    } else {
                        crate::core::objects::valid_mesh_uniform_name(base)
                    })
                {
                    return None;
                }

                let location = gl.get_uniform_location(program, name)?;
                let default = if uniform.size == 1 && base == name {
                    read_value(&gl, program, &location, uniform.utype)
                } else {
                    None
                };

                Some((uniform.name, default))
            })
            .collect::<Vec<_>>();

        gl.delete_program(program);

        uniforms
    };

    let vertex = if image { None } else { vertex };

    Ok(Some(order_uniforms(uniforms, vertex, fragment)))
}

fn uniform_base(name: &str) -> &str {
    name.split(['[', '.']).next().unwrap_or(name)
}

fn order_uniforms(
    mut uniforms: Vec<(String, Option<TrackValue>)>,
    vertex: Option<&str>,
    fragment: &str,
) -> ShaderUniforms {
    let mut positions = HashMap::new();

    for source in vertex.into_iter().chain([fragment]) {
        for name in uniform_declarations(source) {
            let position = positions.len();

            positions.entry(name).or_insert(position);
        }
    }

    uniforms.sort_by(|(left, _), (right, _)| {
        positions
            .get(uniform_base(left))
            .unwrap_or(&usize::MAX)
            .cmp(positions.get(uniform_base(right)).unwrap_or(&usize::MAX))
            .then_with(|| left.cmp(right))
    });

    ShaderUniforms(uniforms)
}

fn uniform_declarations(source: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut depth = 0;
    let mut declaration = false;
    let mut initializer = false;
    let mut name = None;

    for token in glsl_tokens(source) {
        match token {
            "uniform" => {
                declaration = true;
                initializer = false;
                depth = 0;
                name = None;
            }
            _ if !declaration => {}
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            _ if depth != 0 => {}
            ";" | "," => {
                names.extend(name.take());
                declaration = token == ",";
                initializer = false;
            }
            "=" => initializer = true,
            _ if !initializer && token.starts_with(is_identifier_start) => {
                name = Some(token);
            }
            _ => {}
        }
    }

    names
}

fn is_identifier_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn glsl_tokens(mut source: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        loop {
            source = source.trim_start();

            if let Some(comment) = source.strip_prefix("/*") {
                source = comment.split_once("*/").map_or("", |(_, rest)| rest);
            } else if source.starts_with("//") || source.starts_with('#') {
                loop {
                    let (line, rest) = source.split_once('\n').unwrap_or((source, ""));
                    source = rest;
                    if !line.trim_end_matches('\r').ends_with('\\') {
                        break;
                    }
                }
            } else {
                let first = source.chars().next()?;
                let end = if is_identifier_start(first) {
                    source
                        .find(|c: char| !is_identifier_start(c) && !c.is_ascii_digit())
                        .unwrap_or(source.len())
                } else {
                    first.len_utf8()
                };
                let (token, rest) = source.split_at(end);
                source = rest;

                return Some(token);
            }
        }
    })
}

fn read_value(
    gl: &glow::Context,
    program: glow::NativeProgram,
    location: &glow::NativeUniformLocation,
    kind: u32,
) -> Option<TrackValue> {
    unsafe {
        Some(match kind {
            glow::FLOAT | glow::FLOAT_VEC2 | glow::FLOAT_VEC3 | glow::FLOAT_VEC4 => {
                let mut value = [0.0; 4];

                gl.get_uniform_f32(program, location, &mut value);

                match kind {
                    glow::FLOAT => TrackValue::F32(value[0]),
                    glow::FLOAT_VEC2 => TrackValue::Vector2(glam::vec2(value[0], value[1])),
                    glow::FLOAT_VEC3 => {
                        TrackValue::Vector3(glam::vec3(value[0], value[1], value[2]))
                    }
                    _ => TrackValue::Quad(value.into()),
                }
            }
            glow::INT | glow::BOOL => {
                let mut value = [0];

                gl.get_uniform_i32(program, location, &mut value);

                if kind == glow::BOOL {
                    TrackValue::Bool(value[0] != 0)
                } else {
                    TrackValue::I32(value[0])
                }
            }
            glow::UNSIGNED_INT => {
                let mut value = [0];

                gl.get_uniform_u32(program, location, &mut value);

                TrackValue::U32(value[0])
            }
            _ => return None,
        })
    }
}

pub(super) fn image_program(
    gl: &glow::Context,
    fragment: &str,
) -> Result<glow::NativeProgram, String> {
    if fragment.lines().next().map(str::trim) != Some("#version 330 core") {
        return Err("Image shader must start with `#version 330 core`.".into());
    }

    link(gl, IMAGE_VERTEX, fragment)
}

fn link(gl: &glow::Context, vertex: &str, fragment: &str) -> Result<glow::NativeProgram, String> {
    unsafe {
        let program = gl.create_program()?;
        let result = (|| {
            for (kind, source) in [
                (glow::VERTEX_SHADER, vertex),
                (glow::FRAGMENT_SHADER, fragment),
            ] {
                let shader = gl.create_shader(kind)?;

                gl.shader_source(shader, source);
                gl.compile_shader(shader);

                if !gl.get_shader_compile_status(shader) {
                    let diagnostic = gl.get_shader_info_log(shader);

                    gl.delete_shader(shader);

                    return Err(format!("Shader compilation failed:\n{diagnostic}"));
                }

                gl.attach_shader(program, shader);
                gl.delete_shader(shader);
            }

            gl.link_program(program);

            if !gl.get_program_link_status(program) {
                return Err(format!(
                    "Shader link failed:\n{}",
                    gl.get_program_info_log(program)
                ));
            }

            Ok(program)
        })();

        if result.is_err() {
            gl.delete_program(program);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflected_uniforms_follow_glsl_declarations() {
        let vertex = "
            // uniform float alpha;
            uniform float zebra, amount = min(1.0, 2.0);
        ";
        let fragment = "
            /* uniform float alpha; */
            uniform vec4 colors[2];
            uniform float alpha, amount;
        ";
        let reflected = ["alpha", "amount", "colors[0]", "generated", "zebra"]
            .map(|name| (name.to_owned(), None))
            .into();

        let ordered = order_uniforms(reflected, Some(vertex), fragment);

        assert_eq!(
            ordered.0.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            ["zebra", "amount", "colors[0]", "alpha", "generated"]
        );
    }
}
