# Author guide

Install the preprocessor and configure the book as shown in the
[README](../README.md). From the source checkout, run

```sh
cargo install --path . --locked
bash scripts/stage-example.sh --example explanatory-figures --mdbook /path/to/mdbook
```

The script stages a fresh copy and prints the HTML path. Add `--editions both`
to build HTML and EPUB and run the explicit publication finalizer. This requires
mdbook-epub 0.5.4 on PATH. The checked-in
book leaves source writes disabled. Copy the example files from
`examples/explanatory-figures/src/study/` to follow these lessons in a
new book. Paths below are relative to the chapter source.

## Supplied observations

````markdown
```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```
````

The X field is the integer ordering key by default. Use a table with
`field` and `label` for either raw axis. To connect vertices with
repeated or fractional X, provide a separate integer ordering field.

## Calculated and generated series

The inline document below computes the interval to the next frequency.
A ratio of two corresponds to 1200 cents. Each result belongs to the
lower partial. The equation is supplied by Mathscribe.

### Local calculation

````markdown
```plotters
type = "line"
y = "column:interval"
caption = "Distance to the next harmonic."
inline = '''
schema = 1
id = "adjacent"
[data]
source = "data/c2.json"
records = "series"
order-by = "partial"
step = 1
[symbols]
partial = "n"
frequency_hz = "f"
interval = "I"
[derive.interval]
expression = "1200 * log2(next(frequency_hz) / frequency_hz)"
description = "Interval to the next partial"
unit = "cents"
'''
[equation]
expression = "interval"
```
````

### Generated ideal harmonics

````markdown
```plotters
calculation = "calculations/ideal.toml"
type = "line"
y = "column:interval"
caption = "Ideal adjacent harmonic intervals."
[equation]
expression = "interval"
```
````

### Population growth

````markdown
```plotters
calculation = "calculations/population.toml"
type = "line-points"
y = "column:rate"
caption = "Population growth per day."
[equation]
expression = "rate"
```
````

### Explicit geometry

````markdown
A short Tonnetz path follows the numbered vertices in order. The middle
edge is vertical in these coordinates. The JSON records are deliberately
shuffled so the vertex number controls the path.

```plotters
source = "data/tonnetz.json"
records = ""
order-by = "vertex"
type = "line-points"
x = { field = "x", label = "Horizontal position" }
y = { field = "y", label = "Vertical position" }
caption = "A path across adjacent triangles."
alt = "A connected path with a vertical middle edge."
```
````

## Shared calculation and panels

The calculation file resolves its data relative to its own directory.
Both panels share an X scale. Their complete domains remain independent,
so the interval at 24 uses partial 25. Remove the range to show all valid
values. A derived Y uses `column:name` and a supplied numeric field uses
`field:path`. An equation must name the plotted derived column.

````markdown
```plotters
calculation = "calculations/harmonics.toml"
layout = "vertical"
caption = "Adjacent intervals and nearest piano keys for C2."
alt = "Two aligned panels show intervals and supplied MIDI numbers."
[x]
range = [14, 24]
tick-step = 1
label = "Partial number"
[[panel]]
title = "A  Interval to the next partial"
type = "line-points"
[panel.y]
value = "column:interval"
label = "Cents"
[panel.equation]
expression = "interval"
[[panel]]
title = "B  Nearest piano key"
type = "line-points"
[panel.y]
value = "field:midi.number"
label = "MIDI number"
```
````

Each figure offers a full-size SVG, a JSON projection and a labelled
coordinate table. The JSON retains the complete valid domain and the
visible full-precision coordinates. The example inputs are attributed
in the adjacent fixture directories. No calculation executes code.

## Explain a calculation

Use a computed figure's `precision` to choose 0–15 decimal places in the
coordinate table and published labels. The JSON retains full numeric values.
A reference names an effective parameter. An annotation names a selection
and defaults to a point at its first match in the complete calculation.

```toml
precision = 2
calculation = "calculations/harmonics.toml"
type = "line-points"
y = "column:interval"
[[reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"
```

Labels accept `{param:name}`, and annotations also accept `{first}`,
`{field:path}`, `{next:path}` and `{result:name}`. Use doubled braces for
literal braces. Values use the published display settings and include units
when available. Titles, captions and alt text remain literal.

For a consecutive pair set `highlight = "pair"`. Add `shade = "row"` when
both numeric Y values agree. The next row follows the actual coordinate order.
A clipped pair has no mark and its complete result remains in the chapter.
A selection with no match is reported explicitly. Unknown names and missing
required values cause the build to fail.

For supplied names on numeric Y ticks, use a table such as
`y = { value = "field:midi.number", tick-labels = "field:midi.name" }`.
Each numeric value must have the same supplied label throughout the series.

## Replay a variant

Declare overrides in the book configuration and select one in a figure.

```toml
[preprocessor.plotters.variants.narrow]
threshold = 90
```

Add `variant = "narrow"` to the figure. Each figure starts from the original
calculation. A variant changes the effective parameters and recomputes
selections, references and values. The example's 98.953-cent cutoff shows why
a displayed 98.95 can remain above the cutoff at full precision. The population
example uses the same mechanism and can produce no match.

## Share a style across the book

The example book selects its default in `book.toml` under
`[preprocessor.plotters]`.

```toml
default-theme = "oth"
```

The default catalogue is `theme/plots.toml` relative to the book root.
Copy the example catalogue and its `theme/fonts/` directory into your book.
The font and its licence and SHA-256 are supplied together. Edit the
`series` colour in `[themes.oth]` to change inherited figures. A figure can
select `theme = "quiet"` in its fence to use the alternative. Explicit
figure selection takes precedence over the book default. With neither
selection the built-in style is used.

To relocate the catalogue, set `theme-file = "styles/plots.toml"` in the
same book configuration and move the file there. A `font-file` path still
starts at the book root. Use a matching family name for the supplied font,
and keep its licence and provenance with it. A named family other than
the bundled one requires a local font file. The preprocessor rejects
missing faces and unsupported glyphs before writing figures.

The catalogue accepts `font`, `font-file`, `width`, `panel-height`,
`png-scale`, `background`, `ink`, `series`, `reference`, `grid`,
`axis-font-size`, `heading-font-size`, `tick-font-size`, `line-width`
and `point-radius`. Colours use `#RRGGBB`. Width is 480–2400 pixels and
panel height is 300–1200 pixels. Text sizes are 8–48, line width is 1–12,
point radius is 1–16, and `png-scale` is 1–4. PNG scale is validated for
EPUB output at that multiple of the measured SVG size. The default is 2.
The scaled image is limited to 64,000,000 pixels. Long labels can require a larger panel or a shorter label.
The reader retains the complete result when a callout moves below the plot.

Only the selected style and font affect the figure identity. Changing a
different style leaves the figure unchanged. Scientific values and
calculation identity remain independent of presentation.

## Try a raw figure

With the supplied `data/c2.json` beside this chapter, start with these five
lines inside a `plotters` fence.

````markdown
```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```
````

## Publish an EPUB

Enable both renderers and add the EPUB configuration shown in the README.
Copy `docs/epub.css` to the book root as `plotters-epub.css`. After building,
run `mdbook-plotters finalize-epub INPUT.epub NEW-OUTPUT.epub`. The input is
preserved and the output must not exist. Validate the output with EPUBCheck
and inspect it in a reader. The finalizer accepts local, unencrypted ZIP
members using stored or deflated compression. Its input and total expanded
members are each limited to 512 MiB. It repairs the known mdbook-epub
language/creator collision and declares MathML on XHTML items that contain it.
Other duplicate IDs or malformed inspected XML fail the operation.
