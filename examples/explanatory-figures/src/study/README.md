# Harmonics and other studies

## Shared calculation

Cents measure musical distance. A frequency ratio of 2 means an octave, or 1200 cents, and 100 cents is one equal-tempered semitone. For neighbouring
harmonics, the interval is 1200 times the base-two logarithm of the next
frequency divided by the current frequency. The interval belongs to the
lower partial. The key series includes the final partial.

```plotters
calculation = "calculations/harmonics.toml"
theme = "oth"
precision = 2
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
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"
[panel.equation]
expression = "interval"
[[panel]]
title = "B  Nearest piano key"
type = "line-points"
[panel.y]
value = "field:midi.number"
label = "Nearest key"
tick-labels = "field:midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{first} and {next:partial} share {field:midi.name}"
```

## Changing the cutoff

The dashed line uses the effective cutoff. The outlined point identifies the
first interval below it across the complete series. The outlined pair marks
the first repeated supplied key. Crossing a cutoff and repeating a key are
separate questions. Neither establishes an auditory limit.

The narrow variant sets the cutoff to 90 cents. The view starts at partial
20, so the first global crossing remains in the result text even when its
mark lies outside the view. Interval 24 still uses frequency 25.

```plotters
calculation = "calculations/harmonics.toml"
variant = "narrow"
theme = "quiet"
precision = 2
layout = "vertical"
caption = "A closer view of partials 20–24 with a 90-cent cutoff."
alt = "Two aligned panels show intervals and supplied MIDI numbers."
[x]
range = [20, 24]
tick-step = 1
label = "Partial number"
[[panel]]
title = "A  Interval to the next partial"
type = "line-points"
[panel.y]
value = "column:interval"
label = "Cents"
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"
[panel.equation]
expression = "interval"
[[panel]]
title = "B  Nearest piano key"
type = "line-points"
[panel.y]
value = "field:midi.number"
label = "Nearest key"
tick-labels = "field:midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{first} and {next:partial} share {field:midi.name}"
```

## Rounding and selection

The cutoff is 98.953 cents. The interval at partial 17 displays as 98.95
at two decimal places, but its full value is above the cutoff. The first
selection is therefore partial 18. Display precision leaves the comparison
unchanged.

```plotters
calculation = "calculations/harmonics.toml"
variant = "rounding"
precision = 2
layout = "vertical"
caption = "The cutoff is 98.953 cents."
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
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"
[panel.equation]
expression = "interval"
[[panel]]
title = "B  Nearest piano key"
type = "line-points"
[panel.y]
value = "field:midi.number"
label = "Nearest key"
tick-labels = "field:midi.name"
[[panel.annotate]]
selection = "first-repeated-key"
highlight = "pair"
shade = "row"
label = "{first} and {next:partial} share {field:midi.name}"
```

## Local calculation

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

## Generated ideal harmonics

```plotters
calculation = "calculations/ideal.toml"
type = "line"
y = "column:interval"
caption = "Ideal adjacent harmonic intervals."
[equation]
expression = "interval"
```

## Population growth

```plotters
calculation = "calculations/population.toml"
type = "line-points"
y = "column:rate"
caption = "Population growth per day."
[equation]
expression = "rate"
[[reference]]
parameter = "threshold"
[[annotate]]
selection = "slow"
label = "First slow sample {first}"
```

The rate is measured in logarithmic units per day. The default run first
falls below 0.75 at sample 2. Doubling the scale changes the rates and
produces no slow sample.

```plotters
calculation = "calculations/population.toml"
variant = "fast"
type = "line-points"
y = "column:rate"
caption = "Doubled population growth scale."
[equation]
expression = "rate"
[[reference]]
parameter = "threshold"
[[annotate]]
selection = "slow"
label = "First slow sample {first}"
```

The generated ideal series above includes partial 128 because it uses
`(n + 1) / n`. A calculation using `next(n)` instead has a successor only
through 127.

```plotters
calculation = "calculations/ideal-next.toml"
type = "line"
y = "column:interval"
caption = "Ideal intervals using the next generated coordinate."
[equation]
expression = "interval"
```

## Explicit geometry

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

## Reading the figures

The interval belongs to the lower partial. The key panel uses the supplied
nearest-key names. A repeated key and a crossing of the cutoff answer
different questions. The EPUB values table also lists full-precision coordinates. In HTML, download the JSON for those coordinates.

## Start with supplied observations

These five lines plot the supplied deviations directly. The default
book theme also applies in the nested chapter.

```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```
