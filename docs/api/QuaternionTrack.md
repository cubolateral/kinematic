---
editLink: false
outline: 2
---

# QuaternionTrack

::: v-pre

<div class="api-reference">

[API index](index.md) · [Guides](../guide/start.md) · [Examples](../examples/index.md)

Source: [shared declarations](https://github.com/cubolateral/kinematic/blob/main/src/scripting/api.lua), [tracks](https://github.com/cubolateral/kinematic/blob/main/src/scripting/track.lua) and [Rust metadata](https://github.com/cubolateral/kinematic/tree/main/src/core).

Animatable Quaternion track.

**Inherits:** <code class="api-signature"><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">&gt;</span></code>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">get</span><span class="api-punctuation">(</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Quaternion.html">Quaternion</a></code> {#quaterniontrack-get}

<div class="api-description">

Reads the current value of this track or scalar channel.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">set</span><span class="api-punctuation">(</span><span class="api-parameter">value</span><span class="api-punctuation">: </span><span class="api-type-name">TrackInput</span><span class="api-punctuation">&lt;</span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">&gt;</span><span class="api-punctuation">)</span></code> {#quaterniontrack-set-value}

<div class="api-description">

Schedules a value or binding at the current timeline time.
A track or function supplies values in one direction until a later write or tween takes over.
Inside a signal, the input is sampled immediately and the write applies to that frame.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">to</span><span class="api-punctuation">(</span><span class="api-parameter">value</span><span class="api-punctuation">: </span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#quaterniontrack-to-value}

<div class="api-description">

Creates an animation toward a concrete absolute value.
Preparing the animation does not schedule it; call :play(duration, easing).

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">by</span><span class="api-punctuation">(</span><span class="api-parameter">delta</span><span class="api-punctuation">: </span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#quaterniontrack-by-delta}

<div class="api-description">

Creates an animation adding a relative increment.
Repeated :play calls apply the increment at each scheduled start.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">from</span><span class="api-punctuation">(</span><span class="api-parameter">from</span><span class="api-punctuation">: </span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">, </span><span class="api-parameter">to</span><span class="api-punctuation">: </span><a class="api-type-name" href="Quaternion.html">Quaternion</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#quaterniontrack-from-from-to}

<div class="api-description">

Creates an animation with explicit start and finish values.
Both values must match the track type. Call :play to schedule it.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">signal</span><span class="api-punctuation">(</span><span class="api-parameter">callback</span><span class="api-punctuation">: </span><span class="api-keyword">fun</span><span class="api-punctuation">(</span><span class="api-parameter">track</span><span class="api-punctuation">:</span> <a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">,</span> <span class="api-parameter">frame</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Frame.html">Frame</a><span class="api-punctuation">)</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Signal.html">Signal</a></code> {#quaterniontrack-signal-callback}

<div class="api-description">

Schedules a callback receiving this track and the frame after scene evaluation.
Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="QuaternionTrack.html">QuaternionTrack</a><span class="api-punctuation">:</span><span class="api-function">rotate</span><span class="api-punctuation">(</span><span class="api-parameter">axis</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec3.html">Vec3</a><span class="api-punctuation">, </span><span class="api-parameter">radians</span><span class="api-punctuation">: </span><span class="api-type-name">number</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#quaterniontrack-rotate-axis-radians}

<div class="api-description">

Creates a quaternion rotation preserving full turns. Call :play to schedule it.

</div>

</section>

</div>

:::
