# Nested style inheritance

This figure inherits the book's default theme from the book root. Change
`theme/plots.toml` to update this chapter and the other inheriting figures.
The explicit quiet theme in the zoomed figure remains independent.

```plotters
source = "../data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
caption = "Supplied deviations from the nearest key."
alt = "Deviation in cents by partial number."
```
