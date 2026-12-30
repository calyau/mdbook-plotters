# mdbook-plotters

A local mdBook preprocessor for scientific figures. It targets mdBook 0.5.4
HTML and uses Mathscribe 0.1.0 to validate and order JSON observations.
Plotters draws the SVG. Inline and shared Mathscribe documents supply calculated
series and native equations. Each figure includes a values table and
a downloadable JSON projection.

## Install and try

Install Rust 1.95 or newer and mdBook 0.5.4. From this checkout run

```sh
cargo install --path . --locked
bash scripts/stage-example.sh --mdbook /path/to/mdbook
```

For the computed examples, add `--example explanatory-figures` to the script command.
The script prints the staged book and HTML paths. Its optional
`--output NEW_DIRECTORY` selects a new directory. Supply an mdBook 0.5.4
executable with `--mdbook` or put it on PATH. The staged copy enables
generated writes. The checked-in example leaves them disabled.

## Add a figure to a book

Put this configuration in `book.toml` when you intend to allow generated
files beside your chapters.

```toml
[preprocessor.plotters]
command = "mdbook-plotters"
after = ["index"]
before = ["links"]
renderers = ["html"]
assets = "plotters-assets"
allow-source-writes = true
```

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
an SVG, a JSON projection and an .owner marker. mdBook copies all three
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
The validated `png-scale` setting is reserved for later output. EPUB output
remains outside the current HTML profile.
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
