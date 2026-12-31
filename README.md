# mdbook-plotters

A local mdBook preprocessor for scientific figures. It targets mdBook 0.5.4
HTML and EPUB and uses Mathscribe 0.1.0 to validate and order JSON observations.
Plotters draws the SVG. Inline and shared Mathscribe documents supply calculated
series and native equations. Each figure includes a values table and
a downloadable JSON projection in HTML. EPUB includes local PNG images and static values.

## Closer than a semitone

As you climb the harmonic series of C2, which two partials first fall less
than a semitone apart? Are they also the first to share a piano key?

This is the first fence in the [example chapter](examples/explanatory-figures/src/study/README.md#shared-calculation).
Both panels share a [calculation](examples/explanatory-figures/src/study/calculations/harmonics.toml),
the [C2 data](examples/explanatory-figures/src/study/data/c2.json) and the
[book theme](examples/explanatory-figures/theme/plots.toml).

To see it in mdBook, run `bash scripts/stage-example.sh --example explanatory-figures`
after installation. Open `book/study/index.html` in the staged directory and
select the Navy theme.

````markdown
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
````

![The “Harmonics and other studies” chapter in mdBook. Two aligned plots mark the first interval below 100 cents and the first pair of harmonics that share a piano key. SVG and JSON downloads appear below.](docs/images/harmonics-and-other-studies.png)

The gap first drops below 100 cents at partials **17 and 18**. Those
frequencies still round to different keys. The first pair to share a key
is **22 and 23**, both closest to F♯6.

## Install and try

Use Rust 1.95 or newer for the plugin and mdBook 0.5.4 for the book.
To install from crates.io, run

```sh
cargo install --locked --version '=0.5.4' mdbook
cargo install --locked --version '=0.1.0' mdbook-plotters
```

For EPUB output, also install the renderer. Building mdbook-epub 0.5.4
requires Rust 1.96 or newer.

```sh
cargo install --locked --version '=0.5.4' mdbook-epub
```

### Build an example

The [source repository](https://github.com/calyau/mdbook-plotters) and
the unpacked crate include the examples, fonts and staging script.
If you prefer to build the plugin from source, run
`cargo install --locked --path .` from the package root.

With the tools on `PATH`, run one of these commands from the package root.

```sh
# A scatter plot from the supplied JSON, in HTML
bash scripts/stage-example.sh

# The two-panel figure shown above, in HTML
bash scripts/stage-example.sh --example explanatory-figures

# The same book in HTML and EPUB
bash scripts/stage-example.sh --example explanatory-figures --editions both
```

The script prints the paths to the staged book and its editions. For EPUB,
use the copy ending in `publication.epub` for distribution. The raw renderer
output is retained for inspection.

Use `--output NEW_DIRECTORY` to choose a staging directory or
`--mdbook /path/to/mdbook` to select a particular mdBook executable.
The script enables generated writes only in the staged copy.
See the [author guide](docs/author-guide.md) for offline installation
and the optional paired example with `mdbook-mathscribe`.

## Add a figure to a book

Put this configuration in `book.toml` when you intend to allow generated
files beside your chapters.

```toml
[preprocessor.plotters]
command = "mdbook-plotters"
after = ["index"]
before = ["links"]
renderers = ["html", "epub"]
assets = "plotters-assets"
allow-source-writes = true
```

For both editions, also add the following to `book.toml`:

```toml
[output.html]

[output.epub]
epub-version = 3
additional-css = ["plotters-epub.css"]
```

Copy `docs/epub.css` to the book root as `plotters-epub.css`. For HTML only,
use `renderers = ["html"]` and omit the EPUB configuration. Build with mdBook
0.5.4 and mdbook-epub 0.5.4. Publish the raw EPUB to a new path with

```sh
mdbook-plotters finalize-epub book/epub/Book.epub book/Book-publication.epub
```

The command fixes the known language/creator ID collision and adds MathML
manifest properties. It preserves the input and refuses existing outputs.
Validate the resulting publication with EPUBCheck and a reader. The finalizer
is deliberately narrow and does not replace a full EPUB validator.

For a chapter at `src/study/README.md` and data at
`src/study/data/c2.json`, write

````markdown
```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```
````

`records` identifies the array of objects using a dotted path. Use `""`
for a root array. Both axes accept a dotted field path or a table with
`field` and an optional `label`. For example,

````markdown
```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = { field = "partial", label = "Partial number" }
y = { field = "deviation_cents", label = "Deviation (cents)" }
caption = "C2 partials and their deviations from the nearest piano key."
alt = "Scatter of C2 partial number against deviation in cents."
```
````

X is the unique integer ordering coordinate, written as a JSON integer
token. For fractional or repeated X, supply a separate integer `order-by` field.
Y must be finite and numeric in every row. Mathscribe limits the input to
1 MiB and 4096 records, and checks paths, duplicate keys and numeric
conversions. Rows are sorted by X. Values in the table retain round-trip
precision. Captions, alternative text and labels are literal text.

Paths are relative to the original chapter file. A path such as
`../data/observations.json` is valid when it remains within the book source.
To keep data outside the published source tree, add book-local directories
under `data-dirs = ["private-data"]` in the preprocessor table and reference
them relative to the chapter. The generated projection contains the plotted
values and logical source name, so those remain public. Absolute paths,
remote URLs and escaping symlinks are rejected.

The asset directory is reserved for generated files. Each figure creates
an SVG, a JSON projection and an .owner marker. EPUB builds additionally
create a PNG from the outlined SVG under an edition-specific stem. mdBook copies the HTML source files
to the output book. The page links to the full-size SVG and JSON and
includes a complete values table. Builds reuse matching owned files and
retain older immutable versions. A failed build can leave an incomplete
reservation. Inspect the marker, SVG and JSON together before manually
removing an incomplete reservation. Preserve unrelated files.

Installation is atomic per file. Concurrent builds may fail on an
incomplete reservation. Retry after the other build finishes. Use an
isolated staging tree if other processes could replace directories during
a build. Use a staged copy for a read-only author tree.

Temporary files normally have mode 0600 on macOS, and mdBook may preserve
that mode in its copied output. A static server running as another user
may need an operator-chosen permissions adjustment on the staged or
published copy. The plugin does not broaden permissions in the author tree.
See [the lifecycle notes](docs/asset-lifecycle.md).

## Styles, fonts and limits

Figures use a bundled Latin Modern Math face. Text is shaped and outlined
in the SVG with the same face used for measurement. The font licence and
provenance are in [src/fonts](src/fonts). Browser font installation is
unnecessary. A book can select a named style and provision a contained local
font file. See the [author guide](docs/author-guide.md) for the book-root
configuration, overrides and examples.

Figures support up to 16 vertically aligned panels. Computed X ranges are
inclusive integer coordinates. A positive integer `tick-step` controls tick
spacing independently of the calculation. Explicit ranges permit at most
512 ticks. Plot types are `scatter`, `line` and `line-points`. Reference lines,
selections, variants, precision and supplied numeric tick labels are supported.
EPUB uses a local PNG at `png-scale` times the measured SVG dimensions.
The default scale is 2, with a supported range of 1–4. Images exceeding
64,000,000 pixels fail before allocation. The vector limits remain 18,000,000
pixels and 9000 total height.
Fences introduced by a later mdBook include are outside this profile.
To show a literal include in a code example, prefix the opening braces
with a backslash to protect it from mdBook's links pass.

Read the [author guide](docs/author-guide.md) for complete computed and
geometry examples.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo doc --no-deps
cargo package --locked
```

The example data's origin and checksum are in
[the fixture attribution](examples/raw-scatter/src/study/data/ATTRIBUTION.md).

For the complete extracted-package workflow and paired Mathscribe example, see the [author guide](docs/author-guide.md). Stage the paired book with `bash scripts/stage-example.sh --example paired-figures`. EPUB embeds referenced PNGs and resources with static alternatives.
