---
pageClass: guide-page
---

# Animation

An animation schedules changes to a track over time. Create an object, attach it,
and schedule a destination with `play`. Lua prepares the timeline. It does not run a
frame loop while the video plays.

## Tracks and channels

`ball.position` and `ball:track("position")` refer to the same scene track.
`ball.position:get()` reads its current value. A write to `ball.position.x` affects only
X. Call `set` to schedule an immediate value at the current timeline time:

```lua
ball.position.x:set(-200)
ball.position.x:to(200):play(2, "linear")
```

### World-space trajectories

Declare a trajectory in Lua and shape it in the 2D editor. Each ID belongs to
one scene. A position track follows the same world coordinates even inside a
moving group.

```lua
local entrance = k.trajectory("entrance", ball:global_position())
ball.position:along(entrance):play(1.2, "linear")
```

The optional start fixes the first vertex to the supplied value each time the
scene is built. Omit it to place the first vertex with the mouse. Until the
trajectory has two vertices, playing it advances time without moving the object.
The easing controls progress by distance along the complete trajectory.
Use `entrance:length()` for its approximate length in world units,
`entrance:point(0.5)` for its halfway point, and `entrance:tangent(0.5)` for
the direction there. An empty trajectory returns a zero vector for both queries.

Use `to_local(origin, scale)` when the destination track stores simulation
coordinates or other units. Both arguments are optional `Vec2` values. Pass
`nil` to preserve the origin while changing the scale.

```lua
local entrance = k.trajectory("entrance")
local route = entrance:to_local(k.vec2(320, 180), k.vec2(40, -40))

sim_position:along(route):play(1.2, "linear")
local origin, scale = route:origin(), route:scale()
local zoomed_route = route:to_local(nil, k.vec2(20, -20))
```

The conversion is `(point - origin) / scale` on each axis, starting from the
original editor curve. Its default origin is `(0, 0)` and its default scale is
`(1, 1)`. Each nonzero scale component can be negative to flip its axis.
Progress still follows distance on the editor curve, so half progress refers
to the same spot on the original and converted routes. Point, tangent, and
length queries return values in the converted coordinates. A converted route
writes directly to the destination track's own coordinates.

### Link tracks

Pass a track or a function when creating an object or calling `set`. The destination
keeps its own identity and reads the source at the sampled time. An expression can
read several tracks with `get()`. Keep expressions free of side effects. Kinematic
reports dependency cycles and rejects scene writes during expression evaluation.

```lua
local light = k.track {default = 0.2, min = 0, max = 1}
local ball = k.world_2d():add(k.circle {opacity = light})
local echo = k.world_2d():add(k.circle {
    opacity = function() return light:get() end,
})

k.all(function()
    light:to(0.8):play(2, "linear")
    ball.opacity:to(0):delay(1):play(1, "linear")
end)
```

Both circles have opacity 0.35 at 0.5 seconds. At one second, the ball starts its
tween at 0.5, the sampled value of `light`. At 1.5 seconds, the ball is at 0.25
and the echo is at 0.65. These values are the same when seeking in either direction
or reordering the parallel branches.

Writing a concrete value or starting a tween takes over the addressed track or
channel. Other consumers keep following the source. Use `ball.opacity:set(light)`
to reconnect the ball at the current timeline time. Tween endpoints in `to`,
`by`, and `from` take concrete values.

## Prepare and schedule animations

`to`, `by`, and `from` prepare animation definitions. Nothing is scheduled until `play`.
A definition can be reused:

```lua
local step = ball:by {position = {x = 100}}

step:play(1)
step:play(1)
```

Each play adds 100 units. Its implicit starting value is resolved at the scheduled
time, rather than being frozen when `step` is created.

| Operation | Example | Meaning |
| --- | --- | --- |
| `to` | `ball:to {radius = 50}` | Move to an absolute destination. |
| `by` | `ball:by {radius = 10}` | Add a relative amount. |
| `from` | `ball:from {radius = {20, 50}}` or `ball.radius:from(20, 50)` | Supply both endpoints explicitly. |

Omitted channels keep their existing values. For example,
`ball:from {position = {x = {-120, 240}}}:play(2)` specifies X's endpoints while
preserving Y. Do not declare the same channel twice in one animation table.

## Compare destinations and increments

Both circles begin at X = -256. The white circle plays the same destination twice.
The blue circle plays the same increment twice. Watch what happens in the second
second.

<GuideDemo name="animation-modes" caption="Top: repeating to stays at zero. Bottom: repeating by adds another 256 units.">

<!-- focus: animation-modes -->
```lua
k.all(function()
    k.chain(function()
        target.position.x:to(0):play(1, "linear")
        target.position.x:to(0):play(1, "linear")
    end)
    k.chain(function()
        increment.position.x:by(256):play(1, "linear")
        increment.position.x:by(256):play(1, "linear")
    end)
end)
```

<template #source>

<!-- demo: animation-modes -->
<<< ./projects/animation/scenes/01-animation-modes.lua

</template>

</GuideDemo>

`chain` keeps each pair sequential. `all` starts the two chains together. The
[sequences guide](sequences.md) explains these scheduling scopes in detail.

## Duration and easing

`play(seconds, easing)` schedules a duration in seconds. `play()` and `play(0)` apply
the change instantly. The default easing is `"cubic_in_out"`. Use `"linear"` for a
constant speed or `"cubic_out"` to slow near the destination.

```lua
ball:to {radius = 50}:play(1, "cubic_out")
```

See [easing](easing.md) to compare curves. Easing names are exact `snake_case` strings.
An animation definition exposes `delay` and `play`. Schedule the next animation on
the object itself.

## Delay an animation

Use `:delay(seconds)` before `:play` to offset the whole animation, including all
properties in a `to`, `by`, or `from` table:

```lua
ball:to {
    position = {x = 200, y = 100},
    radius = 50,
    opacity = 0.5,
}:delay(0.3):play(1, "cubic_out")
```

All tracks start after 0.3 seconds and animate together for one second. The operation
occupies 1.3 seconds in the current sequence. Delay must be finite and nonnegative.
Zero adds no pause, including when `play()` applies an instantaneous change.

`delay` returns a new definition without scheduling or changing the original. Each
play of that definition includes its delay; calling `delay` again replaces the delay.
Implicit starting values are resolved at the delayed start time.

For different delays per property, schedule separate animations in `all`:

```lua
k.all(function()
    ball.position:to(k.vec2(200, 100)):play(1)
    ball.radius:to(50):delay(0.2):play(1)
    ball.opacity:to(0.5):delay(0.4):play(1)
end)
```

The block takes 1.4 seconds. To delay a whole sequence, use
[`k.delay(seconds, schedule)`](sequences.md#delay-a-sequence).

## Sequences, parallel work, and loops

A normal `play` advances the scheduling cursor. `all` waits for its longest child.
`parallel` and `loop` leave the parent cursor unchanged. Use the
[sequences and events guide](sequences.md) for runnable comparisons and editable pauses.

## Return to a saved pose

Capture a pose before a temporary change. `restore` returns to that captured state.
`reset` returns to the constructor values. Here the saved position is left of center,
while the constructor position is the center.

<GuideDemo name="animation-snapshot" caption="The circle grows and moves, restores its left pose, then resets to the center.">

<!-- focus: animation-snapshot -->
```lua
ball.position.x:set(-256)
local pose = ball:snapshot()

ball:to { position = { x = 256 }, radius = 64 }:play(1)
ball:restore(pose):play(1)
ball:reset():play(1)
```

<template #source>

<!-- demo: animation-snapshot -->
<<< ./projects/animation/scenes/02-animation-snapshot.lua

</template>

</GuideDemo>

## Snapshots and time

Snapshots capture concrete values of native tracks, custom tracks, and uniforms at
the scheduling time. They belong to the object that created them. `save()` pushes a
snapshot. `restore():play(1)` pops it. `reset():play(1)` uses the initial track values,
sampling any initial binding at construction time. Simulation state has its own
[checkpoint and replay operations](simulation.md).

## Timeline events and independent tracks

Use `k.event("Reading")` for a pause you can adjust in Timeline, or `k.wait(seconds)`
for a fixed pause. See [editable pauses](sequences.md#editable-pauses).

Use `k.track(value)` or `k.track {default = value, min = ..., max = ...}` for a shared
parameter without visible geometry. String tracks can declare `choices` using
snake_case values. Independent tracks also support [signals](signals.md).
