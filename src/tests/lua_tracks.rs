use crate::{
    core::{
        CustomTracks, Margin, ProjectContext, TrackValue,
        components::{Draw2D, Transform2D},
    },
    scripting::{LuaScene, Sources},
};

fn sources(source: &str) -> Sources {
    [("tracks.lua".into(), source.to_owned())].into()
}

fn load(source: &str) -> mlua::Result<LuaScene> {
    LuaScene::load(
        ProjectContext::new(".").unwrap(),
        "tracks.lua",
        sources(source),
        (640, 480),
        60,
        Margin::default(),
    )
}

fn opacity(scene: &LuaScene, id: &str) -> f32 {
    scene
        .scene()
        .world()
        .get::<&Draw2D>(scene.entity(id).unwrap())
        .unwrap()
        .opacity
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.00001,
        "Expected {expected}, got {actual}."
    );
}

#[test]
fn a_delayed_tween_samples_the_link_at_its_start_then_detaches_it() {
    let script = |branches: &str| {
        format!(
            r#"
return function()
    local luz = k.track(0.2)
    local world = k.world_2d()
    local ball = world:add(k.circle {{id = "ball", opacity = luz}})
    local linked = world:add(k.circle {{id = "linked", opacity = luz}})
    local computed = world:add(k.circle {{id = "computed", opacity = function() return luz:get() end}})
    assert(ball.opacity == ball:track("opacity") and ball.opacity ~= luz)
    local light = function() luz:to(0.8):play(2, "linear") end
    local fade = function() ball.opacity:to(0):delay(1):play(1, "linear") end
    k.all(function() {branches} end)
    luz:to(0.4):play(1, "linear")
    ball.opacity:set(luz)
    luz:to(0.6):play(1, "linear")
end
"#
        )
    };
    let first = script("light(); fade()");
    let second = script("fade(); light()");
    let scenes = [load(&first).unwrap(), load(&second).unwrap()];
    let samples = [
        (0.5, 0.35, 0.35),
        (1.0, 0.5, 0.5),
        (1.5, 0.65, 0.25),
        (2.0, 0.8, 0.0),
        (2.5, 0.6, 0.0),
        (3.0, 0.4, 0.4),
        (3.5, 0.5, 0.5),
    ];
    for scene in &scenes {
        for &(time, light, ball) in samples.iter().chain(samples.iter().rev()) {
            scene.update(time).unwrap();
            near(opacity(scene, "linked"), light);
            near(opacity(scene, "computed"), light);
            near(opacity(scene, "ball"), ball);
        }
    }

    let direct = load(&second).unwrap();
    direct.update(1.5).unwrap();
    near(opacity(&direct, "ball"), 0.25);

    let mut scene = load(&first).unwrap();
    let ball = scene.entity("ball").unwrap();
    scene.update(1.5).unwrap();
    let edited = second.replace("local luz", "local unused = k.track(1)\n    local luz");
    let candidate = scene.prepare_reload(sources(&edited)).unwrap();
    scene.apply_reload(candidate);
    assert_eq!(scene.entity("ball"), Some(ball));
    near(opacity(&scene, "ball"), 0.25);
    scene.update(0.5).unwrap();
    near(opacity(&scene, "ball"), 0.35);
}

#[test]
fn channel_writes_preserve_other_bindings_and_read_historical_dependencies() {
    let scene = load(
        r#"
return function()
    local world = k.world_2d()
    local source = k.track(k.vec2(0, 0))
    local ball = world:add(k.circle {id = "ball", position = source})
    local watcher = world:add(k.circle {id = "watcher", position = {
        x = function() return ball.position.x:get() * 2 end,
        y = ball.position.y,
    }})
    k.all(function()
        ball:to {position = {x = 0}}:delay(1):play(1, "linear")
        source:to(k.vec2(20, 40)):play(2, "linear")
    end)
    ball.position.x:set(function() return ball.position.y:get() / 2 end)
    source:to(k.vec2(30, 60)):play(1, "linear")
end
"#,
    )
    .unwrap();

    let position = |id| {
        scene
            .scene()
            .world()
            .get::<&Transform2D>(scene.entity(id).unwrap())
            .unwrap()
            .position
    };
    for (time, x, y) in [(2.5, 25.0, 50.0), (1.5, 5.0, 30.0), (0.5, 5.0, 10.0)] {
        scene.update(time).unwrap();
        assert_eq!(position("ball").to_array(), [x, y]);
        assert_eq!(position("watcher").to_array(), [2.0 * x, y]);
    }
}

#[test]
fn factories_create_independent_tracks_with_their_declared_limits_and_choices() {
    let scene = load(
        r#"
local calls = 0
local created = {}
local control = k.component("Control", function()
    calls = calls + 1
    local field = k.track {default = 0, min = 0, max = 10}
    created[calls] = field
    return {field = field, mode = k.track {default = "dry", choices = {"dry", "wet"}}}
end)
local meter = k.object_2d("Meter", {components = {control}})
return function()
    local world = k.world_2d()
    local a = world:add(meter {id = "a"})
    local b = world:add(meter {id = "b", field = 2})
    assert(calls == 2 and created[1] == a.field and created[2] == b.field)
    assert(a.field ~= b.field)
    assert(not pcall(function() a.field:set(11) end))
    assert(not pcall(function() a.mode:set("other") end))
    local ok, message = pcall(function() a.field:to(b.field) end)
    assert(not ok and tostring(message):match("Use set"))
    assert(not pcall(function() a:from {field = {0, function() return 2 end}} end))
    k.all(function()
        created[1]:to(8):play(2, "linear")
        b:by {field = 2}:play(2, "linear")
    end)
    a.mode:set("wet")
end
"#,
    )
    .unwrap();

    scene.update(1.5).unwrap();
    let value = |id, name: &str| {
        scene
            .scene()
            .world()
            .get::<&CustomTracks>(scene.entity(id).unwrap())
            .unwrap()
            .fields[name]
            .1
            .clone()
    };
    assert_eq!(value("a", "field"), TrackValue::F32(6.0));
    assert_eq!(value("b", "field"), TrackValue::F32(3.5));
    assert_eq!(value("a", "mode"), TrackValue::String("dry".into()));
    scene.update(2.0).unwrap();
    assert_eq!(value("a", "mode"), TrackValue::String("wet".into()));
}

#[test]
fn uniforms_and_frame_signals_share_tracks_and_restore_frame_writes() {
    let scene = load(
        r#"
return function()
    local source = k.track(0.2)
    local shader = k.image_shader {source = [[#version 330 core
        uniform float gain;
        out vec4 outColor; void main() { outColor = vec4(gain); }
    ]]}
    local ball = k.world_2d():add(k.circle {
        id = "ball", shader = shader, uniforms = {gain = source},
        opacity = function() return source:get() end,
    })
    assert(ball:uniform("gain") == ball:track("uniforms.gain"))
    local signal = source:signal(function(track, frame)
        track:set(0.75)
    end)
    ball:signal(function(object, frame)
        if frame.time < 1 then
            assert(object.opacity:get() == 0.75)
            object:uniform("gain"):set(function() return 0.9 end)
        end
    end)
    k.wait(1)
    signal:stop()
    k.wait(1)
end
"#,
    )
    .unwrap();

    let entity = scene.entity("ball").unwrap();
    for (time, expected_opacity, gain) in [(0.5, 0.75, 0.9), (1.5, 0.2, 0.2), (0.0, 0.75, 0.9)] {
        scene.update(time).unwrap();
        near(opacity(&scene, "ball"), expected_opacity);
        assert_eq!(
            crate::core::objects::shader_uniform(&scene.scene().world(), entity, "gain").unwrap(),
            TrackValue::F32(gain),
        );
    }
}

#[test]
fn expression_errors_report_the_cycle_path_and_forbid_scene_writes() {
    let scene = load(
        r#"
return function()
    local world = k.world_2d()
    local a = world:add(k.circle {id = "a", name = "A", opacity = 0.4})
    local b = world:add(k.circle {id = "b", name = "B", opacity = a.opacity})
    k.wait(1)
    a.opacity:set(function() return b.opacity:get() end)
    k.wait(1)
end
"#,
    )
    .unwrap();

    let error = scene.update(1.5).unwrap_err();
    let message = error.to_string();
    assert!(
        message.contains("A.opacity -> B.opacity -> A.opacity")
            || message.contains("B.opacity -> A.opacity -> B.opacity"),
        "{message}"
    );
    near(opacity(&scene, "a"), 0.4);
    near(opacity(&scene, "b"), 0.4);

    let error = load(
        r#"
return function()
    local source = k.track(0)
    local world = k.world_2d()
    world:add(k.circle {opacity = function()
        source:set(1)
        return source:get()
    end})
end
"#,
    )
    .err()
    .unwrap();
    assert!(
        error
            .to_string()
            .contains("Track expressions cannot write scene state"),
        "{error}"
    );
}

#[test]
fn snapshots_and_reset_resolve_concrete_values_at_their_historical_times() {
    let scene = load(
        r#"
return function()
    local source = k.track(0.2)
    local ball = k.world_2d():add(k.circle {id = "ball", opacity = source})
    source:to(0.8):play(2, "linear")
    local saved = ball:snapshot()
    ball.opacity:set(0)
    k.wait(1)
    ball:restore(saved):play(1, "linear")
    ball:reset():play(1, "linear")
end
"#,
    )
    .unwrap();
    for (time, expected) in [
        (0.5, 0.35),
        (2.5, 0.0),
        (3.5, 0.4),
        (4.0, 0.8),
        (5.0, 0.2),
        (1.0, 0.5),
    ] {
        scene.update(time).unwrap();
        near(opacity(&scene, "ball"), expected);
    }
}

#[test]
fn simultaneous_source_sets_are_visible_at_the_tween_boundary() {
    let input = r#"
return function()
    local source = k.track(0.2)
    local ball = k.world_2d():add(k.circle {id = "ball", opacity = source})
    k.all(function()
        ball.opacity:to(0):delay(1):play(1, "linear")
        k.delay(1, function() source:set(0.8) end)
    end)
end
"#;
    let scene = load(input).unwrap();
    scene.update(1.0).unwrap();
    near(opacity(&scene, "ball"), 0.8);
    scene.update(1.5).unwrap();
    near(opacity(&scene, "ball"), 0.4);
    scene.update(0.9).unwrap();
    near(opacity(&scene, "ball"), 0.2);
}

#[test]
fn repeat_and_finite_tweens_use_the_same_chronological_track_history() {
    let scene = load(
        r#"
return function()
    local source = k.track(0.2)
    local ball = k.world_2d():add(k.circle {id = "ball", opacity = source})
    local watcher = k.world_2d():add(k.circle {id = "watcher", opacity = ball.opacity})
    k.loop(function()
        k.wait(1)
        ball.opacity:set(source)
        ball.opacity:to(0):play(1, "linear")
    end)
    k.all(function()
        source:to(0.8):delay(0.5):play(1, "linear")
        watcher.opacity:to(0):delay(3.5):play(0.5, "linear")
    end)
end
"#,
    )
    .unwrap();

    for (time, expected) in [(1.0, 0.5), (1.5, 0.25), (3.0, 0.5), (3.5, 0.25)] {
        scene.update(time).unwrap();
        near(opacity(&scene, "ball"), expected);
        near(opacity(&scene, "watcher"), expected);
    }
    scene.update(3.75).unwrap();
    near(opacity(&scene, "watcher"), 0.125);
}

#[test]
fn world_trajectory_uses_the_fixed_start_and_samples_the_animated_parent() {
    use crate::core::{objects::object_global_position, trajectory::Vertex};
    use glam::vec2;

    let script = r#"
return function()
    local group = k.world_2d():add(k.group_2d{position=k.vec2(20,0)})
    local ball = group:add(k.circle{id="ball"})
    local path = k.trajectory("entrance", k.vec2(10,10))
    local other = k.trajectory("other")
    assert(other:length()==0)
    k.all(function()
        group.position:by(k.vec2(16,0)):play(1,"linear")
        ball.position:along(path):play(1,"linear")
    end)
end"#;
    let mut scene = load(script).unwrap();
    assert_eq!(scene.duration(), 1.0);
    assert_eq!(scene.scene.trajectories.len(), 2);
    let mut file = scene.scene.event_definitions();
    file.trajectories.insert(
        "entrance".into(),
        vec![
            Vertex {
                point: vec2(-99.0, 0.0),
                outgoing: vec2(0.0, 40.0),
                ..Default::default()
            },
            Vertex {
                point: vec2(110.0, 10.0),
                incoming: vec2(0.0, 40.0),
                ..Default::default()
            },
        ],
    );
    let candidate = scene.prepare_scene_metadata(file).unwrap();
    scene.apply_reload(candidate);
    let path = &scene.scene.trajectories[0].curve;
    assert!(path.length() > 100.0);
    assert!(path.tangent(0.5).distance(glam::Vec2::X) < 0.001);
    let ball = scene.entity("ball").unwrap();
    for (time, expected) in [
        (1.0, vec2(110.0, 10.0)),
        (0.0, vec2(10.0, 10.0)),
        (0.5, vec2(60.0, 40.0)),
    ] {
        scene.update(time).unwrap();
        let actual = object_global_position(&scene.scene.world(), ball);
        assert!(
            actual.distance(expected) < 0.001,
            "Expected {expected}, got {actual}."
        );
    }
}

#[test]
fn converted_trajectory_keeps_editor_progress_and_writes_local_position() {
    use crate::core::trajectory::Vertex;
    use glam::vec2;

    let script = r#"
return function()
    local parent = k.world_2d():add(k.group_2d{position=k.vec2(30, 20)})
    local ball = parent:add(k.circle{id="ball"})
    local original = k.trajectory("route")
    assert(original:origin().x == 0 and original:scale().y == 1)
    assert(not pcall(function() original:to_local(nil, 10) end))
    assert(not pcall(function() original:to_local(nil, k.vec2(0, 1)) end))

    local route = original:to_local(nil, k.vec2(10, -20)):to_local(k.vec2(100, 60))
    local changed_scale = route:to_local(nil, k.vec2(20, -10))
    assert(route:scale().x == 10 and route:scale().y == -20)
    assert(changed_scale:origin().x == 100 and changed_scale:origin().y == 60)
    if original:length() > 0 then
        local middle = route:point(0.5)
        local direction = route:tangent(0.75)
        assert(math.abs(route:length() - 6) < 0.001)
        assert(math.abs(middle.x - 4) < 0.001 and math.abs(middle.y) < 0.001)
        assert(direction.x == 0 and direction.y == -1)
        assert(math.abs(changed_scale:point(0.5).x - 2) < 0.001)
    end
    ball.position:along(route):play(1, "linear")
end"#;
    let mut scene = load(script).unwrap();
    let mut file = scene.scene.event_definitions();
    file.trajectories.insert(
        "route".into(),
        [vec2(100.0, 60.0), vec2(140.0, 60.0), vec2(140.0, 100.0)]
            .map(Vertex::at)
            .to_vec(),
    );
    let candidate = scene.prepare_scene_metadata(file).unwrap();
    scene.apply_reload(candidate);

    let ball = scene.entity("ball").unwrap();
    for (time, expected) in [
        (0.0, vec2(0.0, 0.0)),
        (0.5, vec2(4.0, 0.0)),
        (1.0, vec2(4.0, -2.0)),
    ] {
        scene.update(time).unwrap();
        let point = scene
            .scene
            .world()
            .get::<&Transform2D>(ball)
            .unwrap()
            .position;
        assert!(
            point.distance(expected) < 0.001,
            "Expected {expected}, got {point}."
        );
    }
}
