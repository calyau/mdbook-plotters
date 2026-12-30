# Author guide

## Provision and install

Use Rust 1.95.0 for this plugin. Install mdBook 0.5.4 and mdbook-epub
0.5.4 and put both on PATH. Check the versions with the commands below.
mdBook 0.4.52 uses a different preprocessor protocol.
The published mdbook-epub 0.5.4 manifest requires Rust 1.96 to build.
Provision the renderer with a compatible toolchain and cache its locked
dependencies while network access is available. For the paired book also
install mdbook-mathscribe with HTML support, or with EPUB support for both
editions. Check the actual executable with supports; locally accepted sibling
pins 46a5f80 and 5536654 provide the HTML and EPUB capabilities respectively.
Their common 0.1 version alone does not distinguish these capabilities.

To provision the host tools while network access is available, use a
compatible installed toolchain and a separate prefix. The commands below
also populate Cargo's dependency cache. Subsequent builds can run offline.

~~~sh
TOOL_WORK=$(mktemp -d)
export CARGO_TARGET_DIR="$TOOL_WORK/cargo-target"
cargo +1.96.0 install --locked --version 0.5.4 mdbook --root "$TOOL_WORK/tools"
cargo +1.96.0 install --locked --version 0.5.4 mdbook-epub --root "$TOOL_WORK/tools"
export PATH="$TOOL_WORK/tools/bin:$PATH"
~~~

For the offline route, start in the extracted Plotters package with the
required tools on PATH and locked dependencies cached. This creates a fresh
author work directory even if you skipped online provisioning. The export
replaces any inherited CARGO_TARGET_DIR with a writable directory under WORK,
so both installs can build while the original package remains read-only.

~~~sh
WORK=$(mktemp -d)
ROOT=$(pwd)
export CARGO_TARGET_DIR="$WORK/cargo-target"
cargo +1.95.0 install --offline --locked --path "$ROOT" --root "$WORK/install"
export PATH="$WORK/install/bin:$PATH"
mdbook --version
mdbook-epub --version
mdbook-plotters supports html
mdbook-plotters supports epub
~~~

The installation needs the Rust toolchain and cached dependency sources.
The packaged examples include their local font, licences and data. For
offline use, provision all tools and cache their locked dependencies first.
The install above builds the package in a separate prefix. Keep the original
package read-only if desired. Staging enables writes and owner write access
only in the new copy.

Keep WORK and CARGO_TARGET_DIR for the remaining commands. The sibling
installation uses the same writable target. For the paired route,
set MATHSCRIBE_PACKAGE to the extracted, accepted Mathscribe source directory
with its locked dependencies cached. Install into a separate prefix and check
the executable capabilities.

~~~sh
: "${MATHSCRIBE_PACKAGE:?Set this to the extracted Mathscribe source directory}"
cargo +1.95.0 install --offline --locked --path "$MATHSCRIBE_PACKAGE" --root "$WORK/mathscribe"
export PATH="$WORK/mathscribe/bin:$PATH"
mdbook-mathscribe supports html
mdbook-mathscribe supports epub
~~~

An HTML-only sibling supports paired HTML. Both editions require an
EPUB-capable sibling. The standalone route requires neither. The EPUB
capability check returns a nonzero status for the HTML-only executable.

## Build the shipped books

~~~sh
bash "$ROOT/scripts/stage-example.sh" --example raw-scatter --output "$WORK/raw"
bash "$ROOT/scripts/stage-example.sh" --example explanatory-figures --editions both --output "$WORK/standalone"
bash "$ROOT/scripts/stage-example.sh" --example paired-figures --editions both --output "$WORK/paired"
~~~

For HTML alone omit --editions both. The paired route needs the real
mdbook-mathscribe executable on PATH. Use an HTML-capable sibling for HTML
and an EPUB-capable sibling for both editions. The two processes read the
same calculation and input independently. A root-level first chapter is
included because mdBook 0.5.4 does not rebase raw image paths in its
nested-only landing alias. Check index.html, each chapter and print.html.

The script retains the raw EPUB and creates a separate publication EPUB.
The stock renderer needs its language/creator ID collision repaired and
MathML declared in the manifest. Run one Plotters finalization step on the
combined raw book. Its output must be new. A second finalization of an already
finished archive is byte-idempotent. Validate the result separately with
EPUBCheck 5.4.0 and inspect it in a reader. The finalizer accepts local,
unencrypted stored or deflated ZIP members, with 512 MiB limits on the input
and total expanded members. It rejects malformed or unrecognized metadata.

HTML links to SVG and JSON and the source tree retains ownership markers.
EPUB embeds referenced PNGs and resources and supplies static numeric and
equation alternatives. Plotters standalone was checked in EPUB.js and MuPDF
at narrow, wide and enlarged sizes, with HTML light, dark and mobile and
grayscale A4 print checks. Paired publication has composition, numerical,
identity and archive checks. Long sibling worked equations, wide tables and
provenance can clip at a 390-pixel MuPDF width. Complete structural readings
and Plotters values remain available. Native MathML display varies by reader.
Voice and physical assistive technology have not been tested.

## Configure an independent book

Copy the desired example into a new directory and enable
allow-source-writes only in that working copy. Place the first chapter at
the source root and nested studies in study/README.md. The book configuration
is shown in the packaged examples. The default order runs Plotters after
index and before links, and Mathscribe after index, links and Plotters.
For the reverse order edit the copied configuration to put Mathscribe
after index and before plotters and links, and Plotters after index and
Mathscribe and before links. Keep both namespaces' variant overrides equal.
Configure Mathscribe directory = "calculations" to discover the same
src/calculations/harmonics.toml that the figure references. Both resolve
../data/c2.json from that file. Check actual executable capabilities before
choosing an edition.

The paired book uses this configuration for HTML. For both editions the
staging script adds EPUB to Plotters and adds the EPUB output settings.

~~~toml
[book]
title = "Paired figures"
authors = ["Scientific figures study"]
language = "en"
src = "src"

[preprocessor.plotters]
command = "mdbook-plotters"
after = ["index"]
before = ["links"]
renderers = ["html"]
assets = "plotters-assets"
default-theme = "oth"
allow-source-writes = true

[preprocessor.plotters.variants.narrow]
threshold = 90

[preprocessor.mathscribe]
command = "mdbook-mathscribe"
after = ["index", "links", "plotters"]
renderers = ["html", "epub"]
directory = "calculations"

[preprocessor.mathscribe.variants.narrow]
threshold = 90

[output.html]
~~~

For EPUB add `"epub"` to Plotters' renderers, copy the supplied
`docs/epub.css` to `plotters-epub.css` in the book root, and append

~~~toml
[output.epub]
epub-version = 3
additional-css = ["plotters-epub.css"]
~~~

An optional author-supplied image-path helper can be configured with
`renderers = ["epub"]` and `after = ["plotters", "mathscribe"]`.
Use its actual command path. The tested OTH helper walks `sections` while
mdBook 0.5.4 supplies `items`, so its observed behavior was pass-through.
Check nested image paths in the resulting EPUB before adopting any helper.

## Complete paired figure

Use the staged paired book, with this fence in
`$WORK/paired/src/study/README.md`. Its calculation and data live in
`$WORK/paired/src/calculations/` and `$WORK/paired/src/data/`. The
paired root chapter is `$WORK/paired/src/intro.md`.

The following is the shared two-panel request in the nested study. The
preceding prose and the equation, worked example, table and provenance
use the same calculation. The second figure in the paired example sets
variant = "narrow" and uses the same input.


````markdown
```plotters
calculation = "../calculations/harmonics.toml"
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
````

## Standalone lesson workspace

The lessons from Supplied observations through Share a style across the book
use the staged standalone book. Put each figure fence in
`$WORK/standalone/src/study/README.md`, replacing the corresponding
example fence there. Raw data and calculations live in
`$WORK/standalone/src/study/data/` and
`$WORK/standalone/src/study/calculations/`. Figure paths are relative to
that chapter. Put book configuration snippets in
`$WORK/standalone/book.toml` and edit the local theme catalogue at
`$WORK/standalone/theme/plots.toml`. The shipped chapter already contains
the complete lessons for comparison.

~~~sh
cat "$WORK/standalone/src/study/README.md"
mdbook build "$WORK/standalone"
~~~

After each edit, rebuild the standalone book with the command above. Its
HTML study is `$WORK/standalone/book/html/study/index.html` and print
view is `$WORK/standalone/book/html/print.html`. For a fresh publication
after rebuilding both editions, choose a new output filename.

~~~sh
mdbook-plotters finalize-epub "$WORK/standalone/book/epub/Scientific figures.epub" "$WORK/standalone/book/Scientific figures revised.epub"
~~~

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

The ideal formula uses (n + 1) / n and includes coordinate 128.
The successor form below ends at 127 because the generated domain ends
at 128.

~~~~markdown
```plotters
calculation = "calculations/ideal-next.toml"
type = "line"
y = "column:interval"
caption = "Ideal intervals using the next generated coordinate."
[equation]
expression = "interval"
```
~~~~

For the population example, the standalone book declares the following
variant. The default first slow sample is 2. The doubled scale has no match.

~~~toml
[preprocessor.plotters.variants.fast]
scale = 2
~~~

~~~~markdown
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
~~~~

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

HTML offers a full-size SVG, a JSON projection and a labelled coordinate
table. The JSON retains the complete valid domain and the visible
full-precision coordinates. EPUB embeds the PNG and static rounded values
with labelled full-precision lines. The example inputs are attributed
in the adjacent fixture directories. No calculation executes code.

## Explain a calculation

In the standalone study, replace the corresponding plotters fence with
the following body. Use a computed figure's `precision` to choose 0–15 decimal places in the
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

Declare overrides in the standalone book configuration and select one in
a plotters figure in its study chapter.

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


In the standalone study chapter, add the following literal include example.
Escape its opener in the Markdown source when demonstrating it to readers.
For an active include, provide the named file beside the chapter and remove
the escape.

~~~~markdown
```text
\{{#include value.txt}}
```
~~~~

## Edit and rebuild the staged book

In `$WORK/paired/src/intro.md`, the paired chapter uses
`{{#ms harmonics param:threshold}}` and
`{{#ms harmonics::first-below result:interval}}`. The equation is a
fenced view. Add this to that chapter to show it again.

````markdown
```mathscribe,equation
calculation = "harmonics"
expression = "interval"
```
````

The chapter also contains the worked, table and provenance views. Both
preprocessors share the narrow threshold.
The standalone example requires no Mathscribe preprocessor.

Use the staged paired book created above. Make one change at a time and run

~~~sh
mdbook build "$WORK/paired"
mdbook-plotters finalize-epub "$WORK/paired/book/epub/Paired figures.epub" "$WORK/paired/book/Paired figures revised.epub"
~~~

Choose a new publication filename for every finalization. In
`src/data/c2.json` change one frequency and inspect neighbouring intervals
and unchanged supplied MIDI values. Restore the data before editing
`src/calculations/harmonics.toml`. Change its interval expression and inspect
the equation and values. Restore it before changing the threshold in both
variant configurations. A threshold change changes the selection without
changing the interval equation or its numeric domain.

Change figure precision from 2 to 0 or 15 to compare labels and tables
with full-precision JSON values. Display precision participates in publication
identity. Change the selected theme colour, then restore it and select a licensed local font file with its matching
family name. Keep the font licence
and provenance. These presentation changes affect figure identity and
appearance. Calculation values remain the same. Use a fresh staged copy to
restore all original files.

For repeatable individual edits, save this script as `$WORK/edit.py` and
run it against a fresh staged paired book. The font case requires an
appropriately licensed local font and its actual family name in
`FONT_FILE` and `FONT_FAMILY`.

~~~python
import json
import os
from pathlib import Path
import shutil
import sys

root, case = Path(sys.argv[1]), sys.argv[2]
def replace(path, old, new):
    text = path.read_text()
    assert old in text
    path.write_text(text.replace(old, new, 1))

if case == "data":
    path = root / "src/data/c2.json"
    data = json.loads(path.read_text())
    data["series"][17]["frequency_hz"] *= 1.001
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
elif case == "equation":
    replace(root / "src/calculations/harmonics.toml", "1200 * log2", "1201 * log2")
elif case == "parameter":
    path = root / "book.toml"
    text = path.read_text()
    assert text.count("threshold = 90") == 2
    path.write_text(text.replace("threshold = 90", "threshold = 95"))
    replace(root / "src/study/README.md", "90-cent cutoff", "95-cent cutoff")
elif case == "precision":
    replace(root / "src/study/README.md", "precision = 2", "precision = 15")
elif case == "theme":
    replace(root / "theme/plots.toml", "#00696f", "#1050a0")
elif case == "font":
    source = Path(os.environ["FONT_FILE"])
    family = os.environ["FONT_FAMILY"]
    destination = root / "theme/fonts" / source.name
    shutil.copy(source, destination)
    path = root / "theme/plots.toml"
    replace(path, 'font = "Latin Modern Math"', 'font = ' + json.dumps(family))
    replace(path, "theme/fonts/LatinModernMath-Regular.otf",
            "theme/fonts/" + source.name)
else:
    raise ValueError(case)
~~~

~~~sh
for case in data equation parameter precision theme font; do
  bash "$ROOT/scripts/stage-example.sh" --example paired-figures --editions both --output "$WORK/edit-$case"
  python3 "$WORK/edit.py" "$WORK/edit-$case" "$case"
  mdbook build "$WORK/edit-$case"
  mdbook-plotters finalize-epub "$WORK/edit-$case/book/epub/Paired figures.epub" "$WORK/edit-$case/book/Revised.epub"
done
~~~

Inspect each revised chapter, projection and EPUB. The data change moves
intervals 17 and 18 while the supplied keys stay fixed. The equation change
updates the formula and values. The threshold changes selections. Update the literal figure caption to match
the new cutoff, as the parameter example does. Precision,
theme and font preserve numeric coordinates. Restore by using the original
packaged example to create a new staged book.

Public native document locations and input IDs are relative to the book's
source directory. Their input version is `unversioned` and schema is
`json`, matching the sibling convention. Explicitly allowed inputs outside
that directory retain a book-relative ID with version
`document-data-v1`. An outside-source document uses a `book-root://`
publication location. These labels never open files. The figure source label
remains book-relative. Native run and figure identities change with this
metadata revision. Private inputs require an explicit `data-dirs` entry
and are not copied into the book output. Raw shorthand retains its existing
identity convention.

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
