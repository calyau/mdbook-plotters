# Scientific figures in mdBook

**Project 01 · Vision sketch · Source baseline `90e6077`**

Let authors begin with two columns and grow into a publication-quality figure. Keep the Markdown readable, the build local and the plotted values available to readers. The following TOML fences are proposals. One Rust preprocessor uses Plotters to draw and [Mathscribe](https://github.com/calyau/mathscribe) for calculations. It works independently of mdbook-mathscribe.

## Three ways to write a figure

### Direct data

```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```

No calculation file or knowledge of mathematical syntax is required. This is a useful first increment in its own right.

### A local transformation and its equation

```plotters
type = "line"
[data]
source = "data/c2.json"
records = "series"
order-by = "partial"
step = 1
[derive]
interval = "1200 * log2(next(frequency_hz) / frequency_hz)"
[symbols]
partial = "n"
frequency_hz = "f"
interval = "I"
[x]
field = "partial"
[y]
field = "interval"
[equation]
expression = "interval"
```

Desugar inline options into the same core types as an external calculation. A bounded generated domain, e.g. integers 1 through 128 with `1200 * log2((n + 1) / n)`, also uses that path. Transformations, filters, reductions and selection semantics belong to Mathscribe. Keep this a declarative format.

### Two panels, one named calculation

Use the founding example from `mathscribe` on branch `planning` under `artifacts/chapter65/`. Plot the lower index of each adjacent pair in A and every visible partial in B.

```plotters
calculation = "calculations/harmonics.toml"
theme = "oth"
layout = "vertical"
alt = "Adjacent intervals shrink before two partials first share a piano key."

[x]
field = "partial"
range = [14, 24]
step = 1

[[panel]]
title = "A  Interval to the next partial"
type = "line-points"
[panel.y]
field = "interval"
label = "cents"
[panel.equation]
expression = "interval"
[[panel.reference]]
y = "threshold"
label = "{threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{partial} to {next(partial)} ({interval:.2f} cents)"

[[panel]]
title = "B  Nearest piano key for each partial"
type = "line-points"
[panel.y]
field = "midi.number"
tick-labels = "midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{partial} and {next(partial)}"
```

The horizontal reference, equation and annotations consume core values. Compute across all 33 rows before clipping. In A, x = 24 needs row 25. A threshold of 100 selects 17 → 18, then 90 selects 19 → 20. B keeps 22 and 23 at MIDI 90, F♯6. A viewport that hides the original match must never promote another point to “first”. Suppress the hidden mark with an explicit diagnostic. Use numeric positions for pitch and validate labels for repeated tick values.

## Roadmap and acceptance

1. **Arc 01 · A local scatter plot.** From the initial repository and a fixed JSON sample, deliver the Rust mdBook preprocessor, author guide and HTML fixture. Reuse core field access when available. Check renderer negotiation, nested chapter paths, invalid fields, structured diagnostics and escaped labels. Capture the plotted coordinates alongside an inspected SVG. No external services.
2. **Arc 02 · Explanatory figures.** Given Mathscribe's evaluated series and notation, support inline and external calculations, shared axes, annotations, equations and named styles in `theme/plots.toml`. Rebuild the example at both thresholds. Verify accessible captions, label collisions, visible points and highlights against numerical coordinates, then visually inspect both sizes. Retain explicit coordinates for geometry such as the Tonnetz. General graph layout can be its own project.
3. **Arc 03 · Reproducible publication.** Use SVG for scalable HTML and a high-resolution PNG for EPUB via local rasterisation. Pin fonts or document fallbacks. Review print contrast, dark themes and non-colour cues. Verify manifest entries and chapter-relative links in an extracted EPUB and a reader. Test both preprocessors together and separately, including the OTH image-path helper. Ship the demo chapter and author instructions.

**Done** when a reader can see the two distinctions offline in both editions, and a second author can recreate each level from the documented examples. The earlier Plotters and resvg trial is a visual reference. Its hard-coded text and layout are precisely the work the plugin should take off the author’s hands.

## Authority and current state

Duncan requested a planning sketch. All arcs remain prospective. Before implementation, agree the detailed design and the first active arc, open its ledger and prepare the first slice. The default two-contributor workflow assigns design and review to CDC, implementation and proposed closure to a separate CC, and handoff, scope decisions and integration authority to Duncan. Record independent slice checks in `cdc-verification.md`. No publication is scheduled.

## Version History

- v1.0 · 2026-12-29 · Initial roadmap from the OTH authoring experiments. See the [project ledger](ledger.md).
