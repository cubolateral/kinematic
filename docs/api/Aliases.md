---
editLink: false
outline: 2
---

# Aliases

::: v-pre

<div class="api-reference">

[API index](index.md) · [Guides](../guide/start.md) · [Examples](../examples/index.md)

Source: [shared declarations](https://github.com/cubolateral/kinematic/blob/main/src/scripting/api.lua), [tracks](https://github.com/cubolateral/kinematic/blob/main/src/scripting/track.lua) and [Rust metadata](https://github.com/cubolateral/kinematic/tree/main/src/core).

## Types

<div class="api-members">

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.CodeRanges</span><span class="api-punctuation">: </span><a class="api-type-name" href="CodeRange.html">CodeRange</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="CodeRangeList.html">CodeRangeList</a></code> {#property-kinematic-coderanges}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.LatexSelection</span><span class="api-punctuation">: </span><span class="api-type-name">string</span> <span class="api-punctuation">|</span> <span class="api-type-name">integer</span> <span class="api-punctuation">|</span> <span class="api-punctuation">(</span><span class="api-type-name">string</span> <span class="api-punctuation">|</span> <span class="api-type-name">integer</span><span class="api-punctuation">)</span><span class="api-punctuation">[</span><span class="api-punctuation">]</span></code> {#property-kinematic-latexselection}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.Value</span><span class="api-punctuation">: </span><a class="api-type-name" href="Vec2.html">Vec2</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="Vec3.html">Vec3</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="Color.html">Color</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="Quaternion.html">Quaternion</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="Quad.html">Quad</a></code> {#property-kinematic-value}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.TrackInput&lt;T&gt;</span><span class="api-punctuation">: </span><span class="api-type-name">T</span> <span class="api-punctuation">|</span> <a class="api-type-name" href="Track.html">Track</a><span class="api-punctuation">&lt;</span><span class="api-type-name">T</span><span class="api-punctuation">&gt;</span> <span class="api-punctuation">|</span> <span class="api-punctuation">(</span><span class="api-keyword">fun</span><span class="api-punctuation">(</span><span class="api-punctuation">)</span><span class="api-punctuation">:</span> <span class="api-type-name">T</span><span class="api-punctuation">)</span></code> {#property-kinematic-trackinput-t}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.Paint</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a> <span class="api-punctuation">|</span> <a class="api-type-name" href="Gradient.html">Gradient</a></code> {#property-kinematic-paint}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.LegacyLinearPaint</span><span class="api-punctuation">: </span><span class="api-punctuation">{</span><span class="api-parameter">from</span><span class="api-punctuation">:</span> <span class="api-type-name">number</span><span class="api-punctuation">[</span><span class="api-punctuation">]</span><span class="api-punctuation">,</span> <span class="api-parameter">to</span><span class="api-punctuation">:</span> <span class="api-type-name">number</span><span class="api-punctuation">[</span><span class="api-punctuation">]</span><span class="api-punctuation">,</span> <span class="api-parameter">colors</span><span class="api-punctuation">:</span> <a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">[</span><span class="api-punctuation">]</span><span class="api-punctuation">}</span></code> {#property-kinematic-legacylinearpaint}

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">Kinematic.Easing</span><span class="api-punctuation">: </span><span class="api-string">&quot;linear&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quad_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quad_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quad_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;cubic_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;cubic_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;cubic_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quart_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quart_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quart_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quint_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quint_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;quint_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;sine_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;sine_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;sine_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;expo_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;expo_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;expo_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;circ_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;circ_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;circ_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;back_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;back_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;back_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;elastic_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;elastic_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;elastic_in_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;bounce_in&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;bounce_out&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;bounce_in_out&quot;</span></code> {#property-kinematic-easing}

</section>

</div>

</div>

:::
