# Harmonics and other studies

## Shared calculation

A frequency ratio of 2 means an octave, or 1200 cents. For neighbouring
harmonics, the interval is 1200 times the base-two logarithm of the next
frequency divided by the current frequency. The interval belongs to the
lower partial. The key series includes the final partial.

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
