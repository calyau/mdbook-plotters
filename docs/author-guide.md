# Author guide

Install the preprocessor and configure the book as shown in the
[README](../README.md). From the source checkout, run

```sh
cargo install --path . --locked
bash scripts/stage-example.sh --example explanatory-figures --mdbook /path/to/mdbook
```

The script stages a fresh copy and prints the HTML path. The checked-in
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
