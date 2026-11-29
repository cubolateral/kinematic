use super::Canvases;
use crate::renderer::target::{Target, reset_gl};
use crate::test_support::*;
use glow::HasContext;

/// Exercises real GPU interop; run with SDL_VIDEODRIVER=offscreen when available.
#[test]
#[ignore = "Requires an SDL OpenGL 3.3 context and FFmpeg."]
fn graphics_canvas_projection_alpha_orientation() {
    let sdl = sdl3::init().unwrap();
    let video = sdl.video().unwrap();

    video.gl_attr().set_context_version(3, 3);
    video
        .gl_attr()
        .set_context_profile(sdl3::video::GLProfile::Core);

    let window = video
        .window("Canvas test", 64, 64)
        .hidden()
        .opengl()
        .build()
        .unwrap();
    let context = window.gl_create_context().unwrap();

    window.gl_make_current(&context).unwrap();

    let load = |name: &str| {
        video
            .gl_get_proc_address(name)
            .map(|p| p as *const std::ffi::c_void)
            .unwrap_or(std::ptr::null())
    };
    let gl = std::rc::Rc::new(unsafe { glow::Context::from_loader_function(load) });
    let shader_gl = gl.clone();

    crate::renderer::shader_programs::with_context(
        move || Ok(shader_gl.clone()),
        || {
            crate::tests::lua_scene::declared_uniforms_use_the_same_properties_in_2d_and_3d();
            crate::tests::lua_scene::signal_uses_declared_uniforms_and_restores_shader_defaults();
        },
    );

    let three_gl = unsafe { glow::Context::from_loader_function(load) };
    let three = three_d::Context::from_gl_context(std::sync::Arc::new(three_gl)).unwrap();
    let interface = skia_safe::gpu::gl::Interface::new_load_with(|name| {
        if name == "eglGetCurrentDisplay" {
            std::ptr::null()
        } else {
            load(name)
        }
    })
    .unwrap();
    let mut skia = skia_safe::gpu::direct_contexts::make_gl(interface, None).unwrap();
    let mut renderer = Canvases::new(three, &gl);
    let mut output = Target::new((64, 64), false, &mut skia, &gl).unwrap();
    let mut scene = Scene::new_with_resolution((64, 64));
    let overlay = scene.world_2d();
    let top = panel()
        .size(vec2(64.0, 32.0))
        .position(vec2(0.0, -16.0))
        .fill(Color::new(0.5, 0.25, 0.0, 0.5))
        .build(&mut scene);
    let bottom = panel()
        .size(vec2(64.0, 32.0))
        .position(vec2(0.0, 16.0))
        .fill(Color::BLUE)
        .build(&mut scene);

    overlay.add(&top);
    overlay.add(&bottom);

    let world = scene.world_3d();

    world
        .camera_position(vec3(0.0, 0.0, 2.0))
        .camera_fov(std::f32::consts::FRAC_PI_2)
        .immediate();

    let screen = projection_3d()
        .source(&overlay)
        .size(vec2(4.0, 4.0))
        .build(&mut scene);

    world.add(&screen);

    scene.root().view_2d(false).immediate();
    scene.update(0.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    for scale in [0.125, 0.25, 0.5, 1.0, 2.0, 1.0] {
        renderer
            .render(&scene, &mut output, &mut skia, scale)
            .unwrap();

        let expected = super::scaled_size((64, 64), scale);
        let pixels = read(&gl, &output);

        assert_eq!(renderer.targets[&overlay.texture()].size, expected);
        assert_eq!(renderer.targets[&world.texture()].size, expected);
        assert_eq!(output.size, (64, 64));
        assert_eq!(
            scene
                .world()
                .get::<&CanvasSettings>(overlay.entity())
                .unwrap()
                .resolution,
            (64, 64),
        );
        assert_pixel(&pixels, 32, 48, [64, 32, 0, 255]);
        assert_pixel(&pixels, 32, 16, [0, 0, 255, 255]);
    }

    let mut editor_2d = Target::new((64, 64), false, &mut skia, &gl).unwrap();
    let mut editor_3d = Target::new((64, 64), true, &mut skia, &gl).unwrap();
    let camera = (*scene.world().get::<&Camera3D>(world.entity()).unwrap()).clone();
    let guides = crate::renderer::editor_guides::EditorGuides3D {
        axes: [false; 3],
        canvas_camera: None,
        selection: None,
    };

    for scale in [0.125, 0.25, 0.5, 1.0, 2.0, 1.0] {
        renderer
            .render_editor_2d(
                &scene,
                overlay.entity(),
                &mut editor_2d,
                &mut skia,
                [0.0; 2],
                1.0,
                0.0,
                [1.0; 2],
                true,
                scale,
            )
            .unwrap();
        renderer
            .render_editor_3d(
                &scene,
                world.entity(),
                &mut editor_3d,
                &mut skia,
                &camera,
                None,
                &guides,
                scale,
            )
            .unwrap();

        for target in [&editor_2d, &editor_3d] {
            let pixels = read(&gl, target);

            assert_eq!(target.size, (64, 64));
            assert_pixel(&pixels, 32, 48, [64, 32, 0, 128]);
            assert_pixel(&pixels, 32, 16, [0, 0, 255, 255]);
        }

        if scale != 1.0 {
            for target in &renderer.editor_targets {
                assert_eq!(
                    target.as_ref().unwrap().size,
                    super::scaled_size((64, 64), scale)
                );
            }
        }

        assert_eq!(unsafe { gl.get_error() }, glow::NO_ERROR);
    }

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    let source_texture = renderer.targets[&overlay.texture()].texture();
    let first = read(&gl, &output);

    assert_pixel(&first, 32, 48, [64, 32, 0, 255]);
    assert_pixel(
        &read(&gl, &renderer.targets[&world.texture()]),
        32,
        48,
        [64, 32, 0, 128],
    );
    assert_pixel(&first, 32, 16, [0, 0, 255, 255]);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_eq!(read(&gl, &output), first);

    verify_export(&gl, &output, &first);

    assert_eq!(
        renderer.targets[&overlay.texture()].texture(),
        source_texture
    );

    world.clear(Color::BLUE).play();

    scene.update(0.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 48, [64, 32, 127, 255]);

    screen.remove();

    scene.update(1.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 48, [0, 0, 255, 255]);

    let cube = cube().size(vec3(0.8, 0.8, 0.8)).build(&mut scene);
    let ball = sphere()
        .radius(0.3)
        .position(vec3(1.0, 0.0, 0.0))
        .unlit(true)
        .albedo(Color::GREEN)
        .build(&mut scene);
    let plane = plane()
        .size(vec2(0.5, 0.5))
        .position(vec3(-1.0, 0.0, 0.0))
        .unlit(true)
        .albedo(Color::RED)
        .build(&mut scene);

    world.add(&cube);
    world.add(&ball);
    world.add(&plane);

    scene.update(1.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    let pixels = read(&gl, &output);

    assert_ne!(
        &pixels[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4],
        &[0, 0, 255, 255]
    );

    assert_pixel(&pixels, 48, 32, [0, 255, 0, 255]);
    assert_pixel(&pixels, 16, 32, [255, 0, 0, 255]);

    let light = directional_light()
        .color(Color::RED)
        .intensity(2.0)
        .build(&mut scene);

    world.add(&light);

    scene.update(1.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    let lit = read(&gl, &output);

    assert_ne!(
        &lit[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4],
        &pixels[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4]
    );

    light.remove();

    scene.update(1.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_eq!(read(&gl, &output), pixels);

    let projection = projection_2d().source(&world).build(&mut scene);

    overlay.add(&projection);

    scene.root().view_2d(true).immediate();
    scene.update(1.0);

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_eq!(read(&gl, &output), pixels);

    let target_texture = renderer.targets[&overlay.texture()].texture();
    let geometries: Vec<_> = renderer.geometries.keys().copied().collect();

    assert!(!geometries.is_empty());

    let second = Scene::new_with_resolution((64, 64));

    second.update(0.0);

    renderer
        .render(&second, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_eq!(
        renderer.targets[&overlay.texture()].texture(),
        target_texture
    );
    assert!(
        geometries
            .iter()
            .all(|key| renderer.geometries.contains_key(key))
    );

    renderer
        .render(&scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_eq!(
        renderer.targets[&overlay.texture()].texture(),
        target_texture
    );
    assert_eq!(read(&gl, &output), pixels);

    let group_shader = ImageShader::new(
        "#version 330 core\n\
         in vec2 k_uv;\n\
         out vec4 k_color;\n\
         uniform sampler2D k_image;\n\
         uniform float gain = 0.25;\n\
         uniform float unused;\n\
         void main() {\n\
             vec4 color = texture(k_image, k_uv);\n\
             k_color = vec4(color.b * gain, 0.0, 0.0, color.a);\n\
         }",
    );
    let canvas_shader = ImageShader::new(
        "#version 330 core\n\
         in vec2 k_uv;\n\
         out vec4 k_color;\n\
         uniform sampler2D k_image;\n\
         uniform vec2 k_resolution;\n\
         uniform float k_time;\n\
         void main() {\n\
             vec4 color = texture(k_image, k_uv);\n\
             k_color = vec4(0.0, color.r * step(63.5, k_resolution.x), k_time * color.a, color.a);\n\
         }",
    );
    let mut shader_scene = Scene::new_with_canvases(
        canvas_2d().resolution((64, 64)).shader(&canvas_shader),
        canvas_3d().resolution((64, 64)),
    );
    let group = group_2d()
        .shader(&group_shader)
        .uniform("gain", 1.0)
        .shader_padding(4.0)
        .build(&mut shader_scene);
    let child = panel()
        .size(vec2(24.0, 24.0))
        .fill(Color::BLUE)
        .build(&mut shader_scene);

    group.add(&child);

    shader_scene.world_2d().add(&group);
    shader_scene.update(0.25);

    renderer
        .render(&shader_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [0, 255, 64, 255]);

    group.set_uniform("gain", 0.5_f32);

    assert_eq!(group.get_uniform::<f32>("gain"), 0.5);

    shader_scene.update(0.25);

    renderer
        .render(&shader_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [0, 128, 64, 255]);

    let mut default_image_scene = Scene::new_with_canvases(
        canvas_2d().resolution((64, 64)).shader(&group_shader),
        canvas_3d().resolution((64, 64)),
    );
    let default_panel = panel()
        .size(vec2(24.0, 24.0))
        .fill(Color::BLUE)
        .build(&mut default_image_scene);

    default_image_scene.world_2d().add(&default_panel);
    default_image_scene.update(0.0);

    renderer
        .render(&default_image_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [64, 0, 0, 255]);

    let group_key = (shader_scene.render_key().0, group.entity());
    assert!(renderer.object_targets.contains_key(&group_key));

    renderer.frame += 601;
    for _ in 0..renderer.object_targets.len() {
        renderer
            .render(&default_image_scene, &mut output, &mut skia, 1.0)
            .unwrap();
    }
    assert!(!renderer.object_targets.contains_key(&group_key));

    renderer
        .render(&shader_scene, &mut output, &mut skia, 1.0)
        .unwrap();
    assert_pixel(&read(&gl, &output), 32, 32, [0, 128, 64, 255]);

    let mut panel_scene = Scene::new_with_resolution((64, 64));
    let shader_panel = panel()
        .size(vec2(24.0, 24.0))
        .fill(Color::BLUE)
        .shader(&group_shader)
        .uniform("gain", 1.0)
        .build(&mut panel_scene);

    panel_scene.world_2d().add(&shader_panel);
    panel_scene.update(0.0);
    renderer
        .render(&panel_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    let key = (panel_scene.render_key().0, shader_panel.entity());
    assert!(renderer.object_targets[&key].source.is_some());
    assert_pixel(&read(&gl, &output), 32, 32, [255, 0, 0, 255]);

    shader_panel.set_uniform("gain", 0.5_f32);
    renderer
        .render(&panel_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [128, 0, 0, 255]);

    shader_panel.fill(Color::RED).immediate();
    renderer
        .render(&panel_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [0, 0, 0, 255]);

    let inherited_mesh_shader = MeshShader::fragment(
        "in vec3 k_world_position;\n\
         in vec3 k_normal;\n\
         in vec2 k_uv;\n\
         uniform vec4 materialColor;\n\
         uniform float sceneTime;\n\
         uniform float gain;\n\
         out vec4 outColor;\n\
         void main() {\n\
             outColor = vec4(materialColor.r * gain, sceneTime, k_uv.x, materialColor.a);\n\
         }",
    );
    let mut mesh_scene = Scene::new_with_resolution((64, 64));

    mesh_scene
        .world_3d()
        .camera_position(vec3(0.0, 0.0, 2.0))
        .camera_fov(std::f32::consts::FRAC_PI_2)
        .immediate();

    let group = group_3d()
        .mesh_shader(&inherited_mesh_shader)
        .mesh_uniform("gain", 1.0)
        .build(&mut mesh_scene);
    let child = crate::core::objects::cube()
        .size(vec3(1.0, 1.0, 1.0))
        .albedo(Color::RED)
        .mesh_uniform("gain", 0.5)
        .build(&mut mesh_scene);

    group.add(&child);

    mesh_scene.world_3d().add(&group);
    mesh_scene.root().view_2d(false).immediate();
    mesh_scene.update(0.25);

    renderer
        .render(&mesh_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [128, 64, 0, 255]);

    child.set_uniform("gain", 0.25_f32);

    mesh_scene.update(0.25);

    renderer
        .render(&mesh_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [64, 64, 0, 255]);

    let mut default_mesh_scene = Scene::new_with_resolution((64, 64));

    default_mesh_scene
        .world_3d()
        .camera_position(vec3(0.0, 0.0, 2.0))
        .camera_fov(std::f32::consts::FRAC_PI_2)
        .immediate();

    let child = crate::core::objects::cube()
        .size(vec3(1.0, 1.0, 1.0))
        .albedo(Color::RED)
        .mesh_shader(&inherited_mesh_shader)
        .build(&mut default_mesh_scene);

    default_mesh_scene.world_3d().add(&child);
    default_mesh_scene.root().view_2d(false).immediate();
    default_mesh_scene.update(0.25);

    renderer
        .render(&default_mesh_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [0, 64, 0, 255]);
    let custom_mesh_shader = MeshShader::program(
        "in vec3 position;\n\
         uniform mat4 modelMatrix;\n\
         uniform mat4 viewProjection;\n\
         void main() {\n\
             gl_Position = viewProjection * modelMatrix * vec4(position, 1.0);\n\
         }",
        "out vec4 outColor;\n\
         void main() { outColor = vec4(0.0, 0.0, 1.0, 1.0); }",
    );
    let mut program_scene = Scene::new_with_resolution((64, 64));

    program_scene
        .world_3d()
        .camera_position(vec3(0.0, 0.0, 2.0))
        .camera_fov(std::f32::consts::FRAC_PI_2)
        .immediate();

    let object = crate::core::objects::cube()
        .size(vec3(1.0, 1.0, 1.0))
        .mesh_shader(&custom_mesh_shader)
        .build(&mut program_scene);

    program_scene.world_3d().add(&object);
    program_scene.root().view_2d(false).immediate();
    program_scene.update(0.0);

    renderer
        .render(&program_scene, &mut output, &mut skia, 1.0)
        .unwrap();

    assert_pixel(&read(&gl, &output), 32, 32, [0, 0, 255, 255]);

    let mut filter_scene = Scene::new_with_canvases(
        canvas_2d().resolution((2, 2)),
        canvas_3d().resolution((64, 64)),
    );
    let source = filter_scene.world_2d();
    let stripe = panel()
        .size(vec2(1.0, 2.0))
        .position(vec2(0.5, 0.0))
        .fill(Color::WHITE)
        .build(&mut filter_scene);

    source.add(&stripe);

    let spatial = filter_scene.world_3d();

    spatial
        .camera_position(vec3(0.0, 0.0, 2.0))
        .camera_fov(std::f32::consts::FRAC_PI_2)
        .immediate();

    let projection = projection_3d()
        .source(&source)
        .size(vec2(4.0, 4.0))
        .build(&mut filter_scene);

    spatial.add(&projection);

    let flat = canvas_2d().resolution((64, 64)).build(&mut filter_scene);

    filter_scene.add_canvas_2d(&flat);

    let projection = projection_2d()
        .source(&source)
        .size(vec2(64.0, 64.0))
        .build(&mut filter_scene);

    flat.add(&projection);

    for filter in [
        CanvasFilter::Nearest,
        CanvasFilter::Linear,
        CanvasFilter::Nearest,
    ] {
        source.filter(filter).immediate();

        for output_canvas in [source.texture(), spatial.texture(), flat.texture()] {
            filter_scene.update(0.0);

            let plan = crate::renderer::plan::canvas_plan_for(&filter_scene, output_canvas.entity)
                .unwrap();

            renderer
                .render_targets(&filter_scene, &plan.order, &plan, &mut skia, 1.0)
                .unwrap();
            renderer
                .rendered_target(output_canvas)
                .unwrap()
                .present_to(&mut output);

            let pixels = read(&gl, &output);
            let red = pixels[(32 * 64 + 31) * 4];

            match filter {
                CanvasFilter::Nearest => assert_eq!(red, 0),
                CanvasFilter::Linear => {
                    assert!((100..155).contains(&red), "Red channel was {red}.")
                }
            }

            assert_eq!(
                output.filter(),
                if output_canvas == source.texture() {
                    filter
                } else {
                    CanvasFilter::Nearest
                }
            );
        }
    }

    reset_gl(&gl, (64, 64));

    assert_eq!(unsafe { gl.get_error() }, glow::NO_ERROR);

    let allocations: Vec<_> = renderer
        .targets
        .values()
        .map(|target| (target.texture(), target.framebuffer()))
        .collect();

    drop(renderer);

    for (texture, framebuffer) in allocations {
        assert!(!unsafe { gl.is_texture(texture) });
        assert!(!unsafe { gl.is_framebuffer(framebuffer) });
    }

    drop(output);

    skia.flush_and_submit();
}

fn read(gl: &glow::Context, target: &Target) -> Vec<u8> {
    let mut pixels = vec![0; 64 * 64 * 4];

    unsafe {
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(target.framebuffer()));
        gl.read_pixels(
            0,
            0,
            64,
            64,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixels)),
        );
    }

    pixels
}
fn assert_pixel(pixels: &[u8], x: usize, y: usize, expected: [u8; 4]) {
    let actual = &pixels[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];

    assert!(
        actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2),
        "Pixel ({x}, {y}): {actual:?}, expected {expected:?}."
    );
}

fn verify_export(gl: &glow::Context, target: &Target, preview: &[u8]) {
    use crate::renderer::{Encoder, Export, FrameResult, Renderer};

    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "kinematic-canvas-{}-{nonce}.mp4",
        std::process::id()
    ));
    let mut exporter = Renderer::new(target.size);

    exporter.export = Some(Export {
        encoder: Encoder::new(&path, target.size, 30, true).unwrap(),
        output_path: path.clone(),
        frame_count: 1,
        frame_index: 0,
        readback_index: 0,
        fps: 30,
    });

    exporter.write_audio(&vec![0.0; 3200]).unwrap();

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !matches!(
        exporter
            .process_frame(gl, target.framebuffer(), target.size)
            .unwrap(),
        FrameResult::Finished
    ) {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    exporter.shutdown(gl);

    let decoded = std::process::Command::new(crate::dependencies::executable("ffmpeg").unwrap())
        .args(["-v", "error", "-i"])
        .arg(&path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .output()
        .unwrap();

    std::fs::remove_file(path).unwrap();

    assert!(decoded.status.success());
    assert_eq!(decoded.stdout.len(), preview.len());

    for (x, y) in [(32, 16), (32, 48)] {
        let source = &preview[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        let destination = &decoded.stdout[((63 - y) * 64 + x) * 4..((63 - y) * 64 + x) * 4 + 4];

        assert!(
            source
                .iter()
                .zip(destination)
                .all(|(a, b)| a.abs_diff(*b) <= 5),
            "Preview {source:?} differs from MP4 {destination:?}."
        );
    }
}
