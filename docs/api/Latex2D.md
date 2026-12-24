---
editLink: false
outline: 2
---

# Latex2D

::: v-pre

<div class="api-reference">

[API index](index.md) · [Guides](../guide/start.md) · [Examples](../examples/index.md)

Source: [shared declarations](https://github.com/cubolateral/kinematic/blob/main/src/scripting/api.lua), [tracks](https://github.com/cubolateral/kinematic/blob/main/src/scripting/track.lua) and [Rust metadata](https://github.com/cubolateral/kinematic/tree/main/src/core).

Built-in LaTeX math scene object, rendered with embedded KaTeX fonts.

Supports mathematical LaTeX accepted by RaTeX in display style.
Invalid or unsupported Lua source is reported as a runtime error.

**Inherits:** <code class="api-signature"><a class="api-type-name" href="Spatial2D.html">Spatial2D</a></code>

## Properties

<div class="api-members">

<section class="api-member">

### <code class="api-signature"><span class="api-name">signal</span><span class="api-punctuation">: </span><span class="api-keyword">fun</span><span class="api-punctuation">(</span><span class="api-parameter">self</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Latex2D.html">Latex2D</a><span class="api-punctuation">,</span> <span class="api-parameter">callback</span><span class="api-punctuation">:</span> <span class="api-keyword">fun</span><span class="api-punctuation">(</span><span class="api-parameter">object</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Latex2D.html">Latex2D</a><span class="api-punctuation">,</span> <span class="api-parameter">frame</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Frame.html">Frame</a><span class="api-punctuation">)</span><span class="api-punctuation">)</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Signal.html">Signal</a></code> {#property-signal}

<div class="api-description">

Runs a callback after scene evaluation at each frame; returns a signal that can be stopped.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">text</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">string</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-string">&quot;e^{i\\pi}+1=0&quot;</span></code> {#property-text}

<div class="api-description">

LaTeX math source, without dollar delimiters.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">size</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">64</span></code> {#property-size}

<div class="api-description">

Font size in logical canvas units. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">thickness</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-thickness}

<div class="api-description">

Extra glyph thickness in logical canvas units. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">selection</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">LatexSelection</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-punctuation">}</span></code> {#property-selection}

<div class="api-description">

Mark identifiers that retain full opacity. An empty list restores the whole formula.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">dim_opacity</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0.25</span></code> {#property-dim_opacity}

<div class="api-description">

Relative opacity outside the selection. Minimum: 0. Maximum: 1.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">fill</span><span class="api-punctuation">: </span><a class="api-type-name" href="PaintTrack.html">PaintTrack</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">}</span></code> {#property-fill}

<div class="api-description">

Paint used to fill the style.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">stroke</span><span class="api-punctuation">: </span><a class="api-type-name" href="PaintTrack.html">PaintTrack</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">}</span></code> {#property-stroke}

<div class="api-description">

Paint used to outline the style.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">stroke_width</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-stroke_width}

<div class="api-description">

Width used to outline the style. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">position</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec2Track.html">Vec2Track</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">}</span></code> {#property-position}

<div class="api-description">

Position of the entity.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">origin</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec2Track.html">Vec2Track</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">}</span></code> {#property-origin}

<div class="api-description">

Pivot relative to half the entity size. Values are not clamped.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">scale</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec2Track.html">Vec2Track</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">1</span><span class="api-punctuation">,</span> <span class="api-literal">1</span><span class="api-punctuation">}</span></code> {#property-scale}

<div class="api-description">

Scale of the entity on each axis.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">rotation</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-rotation}

<div class="api-description">

Rotation of the entity in radians.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">visibility</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">boolean</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">true</span></code> {#property-visibility}

<div class="api-description">

Whether this entity and, for containers, its subtree are drawn.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">opacity</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">1</span></code> {#property-opacity}

<div class="api-description">

Transparency applied while drawing this entity, from `0` to `1`. Minimum: 0. Maximum: 1.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">z_index</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">integer</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-z_index}

<div class="api-description">

Stacking order among sibling objects. Higher values are drawn in front.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">follows_camera</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">boolean</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">true</span></code> {#property-follows_camera}

<div class="api-description">

Whether this entity and its subtree are affected by the canvas camera.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">blur</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-blur}

<div class="api-description">

Gaussian blur sigma in local canvas units. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">shadow_offset</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec2Track.html">Vec2Track</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">}</span></code> {#property-shadow_offset}

<div class="api-description">

Shadow offset in local canvas units.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">shadow_blur</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-shadow_blur}

<div class="api-description">

Shadow blur sigma in local canvas units. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">shadow_spread</span><span class="api-punctuation">: </span><a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">number</span><span class="api-punctuation">&gt;</span><span class="api-punctuation"> = </span><span class="api-literal">0</span></code> {#property-shadow_spread}

<div class="api-description">

Distance to expand the shadow silhouette before blurring, in local canvas units. Minimum: 0.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">shadow_color</span><span class="api-punctuation">: </span><a class="api-type-name" href="ColorTrack.html">ColorTrack</a><span class="api-punctuation"> = </span><span class="api-punctuation">{</span><span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">,</span> <span class="api-literal">0</span><span class="api-punctuation">}</span></code> {#property-shadow_color}

<div class="api-description">

Shadow color.

</div>

</section>

</div>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="Latex2D.html">Latex2D</a><span class="api-punctuation">:</span><span class="api-function">morph</span><span class="api-punctuation">(</span><span class="api-parameter">text</span><span class="api-punctuation">: </span><span class="api-type-name">string</span><span class="api-punctuation">, </span><span class="api-parameter">group</span><span class="api-punctuation">: </span><span class="api-type-name">boolean</span><span class="api-punctuation">?</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#latex2d-morph-text-group}

<div class="api-description">

Moves matching glyphs and fades added or removed glyphs.
Group matches whole words and individual symbols instead. Default: false.
Returns an animation; call `:play(duration, easing)` to schedule it.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="Latex2D.html">Latex2D</a><span class="api-punctuation">:</span><span class="api-function">fade</span><span class="api-punctuation">(</span><span class="api-parameter">text</span><span class="api-punctuation">: </span><span class="api-type-name">string</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#latex2d-fade-text}

<div class="api-description">

Crossfades the current formula into the new formula.
Returns an animation; call `:play(duration, easing)` to schedule it.

</div>

</section>

<section class="api-method">

## <code class="api-signature"><a class="api-type-name" href="Latex2D.html">Latex2D</a><span class="api-punctuation">:</span><span class="api-function">select</span><span class="api-punctuation">(</span><span class="api-parameter">marks</span><span class="api-punctuation">?</span><span class="api-punctuation">: </span><span class="api-type-name">LatexSelection</span><span class="api-punctuation">)</span><span class="api-punctuation">: </span><a class="api-type-name" href="Animation.html">Animation</a></code> {#latex2d-select-marks}

<div class="api-description">

Dims parts outside the chosen `\mark{id}{body}` groups. Pass an identifier or a list of identifiers. Nil or {} restores the full formula.

</div>

</section>

</div>

:::
