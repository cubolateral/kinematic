---
editLink: false
outline: 2
---

# ColorTrack

::: v-pre

<div class="api-reference">

[API index](index.md) · [Guides](../guide/start.md) · [Examples](../examples/index.md)

Source: [shared declarations](https://github.com/cubolateral/kinematic/blob/main/src/scripting/api.lua), [tracks](https://github.com/cubolateral/kinematic/blob/main/src/scripting/track.lua) and [Rust metadata](https://github.com/cubolateral/kinematic/tree/main/src/core).

Animatable Color track.

**Inherits:** <code class="api-signature"><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">&gt;</span></code>

## Properties

<div class="api-members">

<section class="api-member">

### <code class="api-signature"><span class="api-name">r</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span></code> {#property-r}

<div class="api-description">

Animatable r component.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">g</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span></code> {#property-g}

<div class="api-description">

Animatable g component.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">b</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span></code> {#property-b}

<div class="api-description">

Animatable b component.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">a</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span></code> {#property-a}

<div class="api-description">

Animatable a component.

</div>

</section>

</div>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">get</span><span class="api-punctuation">(</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a></code> {#colortrack-get}

<div class="api-description">

Reads the current value of this track or scalar channel.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">set</span><span class="api-punctuation">(</span><span class="api-parameter">value</span><span class="api-punctuation">: </span><span class="api-type-name">TrackInput</span><span class="api-punctuation">&lt;</span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">&gt;</span><span class="api-punctuation">)</span></code> {#colortrack-set-value}

<div class="api-description">

Schedules a value or binding at the current timeline time.
A track or function supplies values in one direction until a later write or tween takes over.
Inside a signal, the input is sampled immediately and the write applies to that frame.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">to</span><span class="api-punctuation">(</span><span class="api-parameter">value</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#colortrack-to-value}

<div class="api-description">

Creates an animation toward a concrete absolute value.
Preparing the animation does not schedule it; call :play(duration, easing).

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">by</span><span class="api-punctuation">(</span><span class="api-parameter">delta</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#colortrack-by-delta}

<div class="api-description">

Creates an animation adding a relative increment.
Repeated :play calls apply the increment at each scheduled start.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">from</span><span class="api-punctuation">(</span><span class="api-parameter">from</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">, </span><span class="api-parameter">to</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#colortrack-from-from-to}

<div class="api-description">

Creates an animation with explicit start and finish values.
Both values must match the track type. Call :play to schedule it.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">:</span><span class="api-function">signal</span><span class="api-punctuation">(</span><span class="api-parameter">callback</span><span class="api-punctuation">: </span><span class="api-keyword">fun</span><span class="api-punctuation">(</span><span class="api-parameter">track</span><span class="api-punctuation">:</span> <a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation">,</span> <span class="api-parameter">frame</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Frame.html">Frame</a><span class="api-punctuation">)</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Signal.html">Signal</a></code> {#colortrack-signal-callback}

<div class="api-description">

Schedules a callback receiving this track and the frame after scene evaluation.
Writes are temporary for that frame. Signals cannot construct objects or schedule animations; call :stop on the returned handle to end it.

</div>

</section>

</div>

:::
