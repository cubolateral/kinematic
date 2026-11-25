---
editLink: false
outline: 2
---

# GradientOptions

::: v-pre

<div class="api-reference">

[API index](index.md) · [Guides](../guide/start.md) · [Examples](../examples/index.md)

Source: [shared declarations](https://github.com/cubolateral/kinematic/blob/main/src/scripting/api.lua), [properties](https://github.com/cubolateral/kinematic/blob/main/src/scripting/property.lua) and [Rust metadata](https://github.com/cubolateral/kinematic/tree/main/src/core).

Specify either colors or stops, with at least two entries.

## Properties

<div class="api-members">

<section class="api-member">

### <code class="api-signature"><span class="api-name">colors</span><span class="api-punctuation">?</span><span class="api-punctuation">: </span><a class="api-type-name" href="Color.html">Color</a><span class="api-punctuation">[</span><span class="api-punctuation">]</span></code> {#property-colors}

<div class="api-description">

Equally spaced colors.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">stops</span><span class="api-punctuation">?</span><span class="api-punctuation">: </span><a class="api-type-name" href="GradientStop.html">GradientStop</a><span class="api-punctuation">[</span><span class="api-punctuation">]</span></code> {#property-stops}

<div class="api-description">

Stops with strictly increasing positions.

</div>

</section>

<section class="api-member">

### <code class="api-signature"><span class="api-name">tile</span><span class="api-punctuation">?</span><span class="api-punctuation">: </span><span class="api-string">&quot;clamp&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;repeat&quot;</span> <span class="api-punctuation">|</span> <span class="api-string">&quot;mirror&quot;</span></code> {#property-tile}

<div class="api-description">

Behavior outside the interval. Defaults to clamp.

</div>

</section>

</div>

</div>

:::
