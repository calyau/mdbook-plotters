# C2 deviations

The supplied deviations describe the nearest twelve-tone piano key for each C2 partial. Each mark represents one observation.

````text
```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```
````

The active publication example follows.

The publication form supplies reader-facing labels and an alternative description.

```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = { field = "partial", label = "Partial number" }
y = { field = "deviation_cents", label = "Deviation (cents)" }
caption = "C2 partials and their deviations from the nearest piano key."
alt = "Scatter of C2 partial number against deviation in cents. All values follow in the table."
```


A literal include can be shown with its opener escaped in the source.

```text
\{{#include value.txt}}
```
