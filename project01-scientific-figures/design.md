# Figure design and implementation notes

**Project 01 · v1.3 · Arc 01 closed locally · 30 December 2026**
[Project plan and examples](project-plan.md) · [Acceptance ledger](ledger.md)

## What was rehearsed

These were disposable feasibility tests. None closes a ledger row. The [Mathscribe source at d11eb10](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147) and its [fixtures](https://github.com/calyau/mathscribe/tree/d11eb10090bcd088b8a8013c26255ede0318c147/tests/fixtures) define the reference inputs. Pin copies with attribution, digests and regeneration instructions in the eventual demo so a reader needs neither a sibling checkout nor the `mt` CLI.

| Rehearsal | Observation | Consequence |
|---|---|---|
| Rust 1.95, Mathscribe 0.1.0 from tag and then registry, Plotters 0.3.7 (`svg_backend` and `line_series`, default features off), resvg 0.46.0, mdbook-preprocessor 0.5.4 | A standalone consumer compiled, ran offline, read all 33 deviations and produced a 1050 × 740 SVG and two PNGs at 1× and 2×. Registry checksum `075ce81876eef1899997086b460fe9a8ea70663589701726a547a6e1caa04e44`. | The published library suffices for the core example. Start with versioned dependencies and a committed lockfile. Check the resolved source in clean builds. |
| Projection and drawing | A real TOML edit and an in-memory replay agreed. The first drawing placed the 90-cent annotation across the curve. Moving it below and to the left cleared the line. The test used manual anchors and system fonts. | Make collision avoidance and font selection explicit work. The overlay compares two runs. The proposed production example draws one run at a time. |
| mdBook and mdbook-epub 0.5.4 with a substitute preprocessor after `index` and `links` | The substitute copied existing images during each pass and inserted Markdown. A nested `study/README.md` became `study/index.md`. HTML found the SVG. The extracted EPUB chapter resolved `plots/t.png` to `OEBPS/study/plots/t.png` with its alt text. `../assets/t.png` also worked. Writing `assets/t.png` for a file under the source root failed from that nested chapter and left an invalid archive. | Choose chapter-relative URLs. Check the archive itself. This trial bypassed parsing, layout automation and the plugin's own asset writer. |
| Preprocessor order with a real local include | After `links`, mdBook replaced an include directive with the file's contents in both an active fence and a longer literal example. With `after = ["index"]` and `before = ["links"]` the substitute saw the untouched bytes and both editions still found the images. | Start before `links`. Include a literal teaching example in the host tests and check final reader text as well as preprocessor input. |
| Separate check against the published crate | Extracting the proposed inline document and evaluating it produced the same eleven visible points and MathML as the shared file. The pair lookup, both generated domains and population selection controls also ran. | Turn these comparisons into executable consumer tests. |
| Same nested book with and without the [OTH helper](https://github.com/cnbb/open-tone-harmony/blob/a017dd1b2e970432c9309b746817e762814bcf3c/scripts/mdbook-epub-image-paths.py) | The script ran but walks `sections`. The captured host supplied `items`. The working chapter-relative paths needed no rewriting. | Test both configurations and detect any future double rewrite. No OTH change required for the experiment. |
| Package inspection | The trial EPUB contained a duplicate `epub-creator-0` ID. The sibling's [design rehearsal](https://github.com/calyau/mdbook-mathscribe/blob/498a166eca3d2ad43310f68c0c0794d9a5b1bf27/project01-mathematical-publishing/design.md) also flags MathML manifest metadata. | Run an image-free control, a validator and a real reader. Separate upstream defects from plugin regressions. Keep edition acceptance open until the supported route is verified. |

## Opening fixture

Use a disposable nested book with a real `mdbook-plotters` process on PATH. Record resolved versions. The tested host pair was available together in the Fermata tool installation. The shell's default mdBook 0.4.52 is a different protocol. Verify the prebuilt renderer separately from the Rust toolchain needed to install it.

```toml
[book]
title = "Figure studies"
src = "src"

[preprocessor.plotters]
command = "mdbook-plotters"
after = ["index"]
before = ["links"]
renderers = ["html"]
assets = "plotters-assets"
# Explicit opt-in in this disposable staged copy only.
allow-source-writes = true

[output.html]
```

1. Create `src/SUMMARY.md` with a parent `intro.md` and a child `study/README.md`. Place the pinned fixture at `src/study/data/c2.json`. Use the [first fence](project-plan.md#1-plot-two-supplied-columns) surrounded by prose and a literal copy inside a longer fence.
2. Follow the [mdBook preprocessor protocol](https://rust-lang.github.io/mdBook/for_developers/preprocessors.html). `mdbook-plotters supports html` succeeds, unsupported renderers fail quietly. Enable `epub` only when implemented. For an actual invocation read one context/book pair, walk nested chapters, emit one transformed book on stdout. Send diagnostics to stderr and fail on malformed protocol or unsupported host structure.
3. Run `mdbook build`. Require exactly one plot, a locally resolved SVG under `book/study/plotters-assets/`, escaped alt and a legible values table, leaving the literal example and surrounding source unchanged. Compare projected points and final SVG positions with independent arithmetic from the JSON. Test a fresh build, a repeat build and a single edited deviation.
4. Break a field, a path and a TOML key separately. Each build must fail with location and actionable context. Verify unrelated assets survive. For Arc 03 add `"epub"` to `renderers` and `[output.epub]` with `epub-version = 3`. Recheck both output directories under the multi-renderer layout.

### Markdown, files and ownership

- Use an offset-aware Markdown parser compatible with the host (test pulldown-cmark 0.13). Recognise only complete fenced blocks whose trimmed info is exactly `plotters`. Handle backticks, tildes, CRLF and multiple figures. Leave inline code, indented examples, longer wrapping fences, unrelated info strings and raw HTML alone. Initially reject active blocks in unsupported containers with a location. Capture original byte ranges in one pass and splice replacements without reserialising unrelated Markdown. Never rescan generated output.
- Run before `links` so the active TOML survives unchanged. Escape literal directive openers in emitted Markdown for downstream passes. Authors demonstrating an include inside a literal code example can prefix the opening braces with one backslash in the chapter. The expected reader text is `\{{#include value.txt}}`. Test the final page for the intended unexpanded text. Fences introduced later by a file include are outside this first profile. Document that limit and test the included chapter separately.
- Start with `ctx.root`, configured book source and `Chapter::source_path`. Use the original chapter directory for raw JSON, calculation references and inline data. External data is relative to the calculation file. Compute output URLs from the rendered chapter `path`. Fail explicitly if paths needed to resolve an active block are absent. Normalise logical source labels identically across plugins, without absolute machine paths. Map TOML offsets in inline documents back to the chapter and fence.
- Resolve local reads inside the book root, with explicit allowed subtrees. Reject absolute paths, schemes, escaping symlinks, non-files and traversal outside the allowed root. Allow legitimate `../data` within it. Bound reads before allocation. Book sources can be copied to published HTML. Keep private inputs outside `src` in a permitted book-local data directory and verify the output inventory. Never execute fence content or fetch remote resources.
- The sample builds in a staged copy. Reserve a single safe asset directory name beside the chapter via `assets`. A build on an author's own source tree must explicitly opt into generated writes. Check containment and ownership before writing, including existing files and symlink components. Validate all figures first, stage outputs and install atomically per file. Reuse matching owned bytes, never overwrite unrelated content, never use previous assets on errors. Return the transformed book only after all referenced assets exist. Test partial failure, duplicate figures, simultaneous runs, `serve` rebuilds and cross-edition leftovers. Clean only owned files in disposable staging. Document what remains in direct builds.
- Start without a persistent evaluation cache. Give immutable assets deterministic IDs covering input and document digests, effective parameters, figure options, display settings, theme, resolved fonts, output kind and tool versions. Test equal builds in distinct roots. Preserve different paths or variants when they change published provenance. Keep an inspectable intermediate record of full-precision points, domain, marks, label bounds and identity for tests. No private paths in published output.

## The fence contract

The [three examples](project-plan.md#three-author-journeys) are the first compatibility fixtures. A fence is one strict TOML table. Require exactly one of `source`, `inline` and `calculation`. Fail on unknown keys, duplicate definitions, invalid combinations or unresolved names. Report chapter, fence line, panel and key, plus the actual calculation, field or row context where available. Keep typed causes until formatting diagnostics.

### From a fence to a series

| Form | Author contract | Implementation |
|---|---|---|
| Raw | `source`, `records`, `type`, `x` and `y`. Each axis is a dotted path string or a table with `field` and optional `label`. An empty records string denotes a root array. | Supply actual bytes to `InputSource::new`. Use `OrderedData::from_json(source, records, order_by, None)`. The default order key is X. Read coordinates and `row.number(y)`. |
| Explicit geometry | Add `order-by = "vertex"` for fractional or repeated X. The order field must be a separate unique integer key. | Use `row.number(x)` and `row.number(y)`. For lines connect in key order, including vertical segments. Exercise a supplied Tonnetz path. Network layout and automated graph embedding are separate work. |
| Inline | `inline` is a TOML multiline literal containing a complete [schema 1 document](https://github.com/calyau/mathscribe/blob/0.1.0/docs/documents.md). | Pass the decoded string to `Document::parse` with a stable chapter-relative virtual name. Preserve inner source locations, including the stripped first newline. A finite `[domain]` needs no data file. |
| Shared | `calculation` references a book-local TOML document. | Parse the exact file, supply `DataResolver` and evaluate once per input and parameter set. Share an immutable run across the panels. Never depend on another preprocessor having run. |

Universal JSON constraints include a 1 MiB input, 4096 records, dotted paths of at most 16 segments and 255 bytes, and unique ordering keys written as integer tokens in ±9007199254740991. A key of `2.0` fails even if its numeric value is integral. Preserve the core's checked numeric conversions and errors. Explain the explicit `order-by` option when X cannot serve as an order key. Require finite numeric X and Y. Surface duplicate, missing, ambiguous, overflow and underflow errors even outside the viewport.

For a single plot put `type` and `y` at the top level. For computed panels use `layout = "vertical"` and a nonempty `[[panel]]` array instead. A panel accepts a title, type, Y and optional equation, references and annotations. Plot types are `scatter`, `line` and `line-points`. Raw scatter comes first. Defer mixed documents and arbitrary overlays. Optional caption, alt and theme belong to the figure. Computed figures also accept precision. Supply defaults from field names or descriptions and units. Require meaningful author text for the publication examples.

For calculations, X is the actual ordered coordinate. Optional `[x]` supplies a label, inclusive integer `range` and positive integer `tick-step`. Tick spacing only controls presentation. Mathscribe's `step` validates input or generates a domain. Do not infer X from array indices, request a redundant field or rely on a private document accessor. A computed Y is a `field:path` or `column:name` string, or a table with `value`, optional `label` and optional `tick-labels = "field:path"`.

### Numerical meaning and labels

Use the [structured publication API](https://github.com/calyau/mathscribe/blob/0.1.0/docs/publishing.md). Capture the complete evaluation before any viewport or style changes.

1. Resolve `NumericColumn::Field` or `NumericColumn::Column` with `publication.series`. Use `ChartPoint::coordinate()` and `y()` at full precision. Retain each series' complete domain and project the inclusive `CoordinateRange` independently. Never truncate every panel to the shortest column. If the requested range contains no points, identify the panel and valid domain in a build error.
2. Get a horizontal line's height from the named effective parameter in `DocumentEvaluation::parameters()`. Format its label using `ValueRef::Parameter`. Resolve `equation.expression` as a derived column name via `publication.equation`. Keep the name linked to the plotted column in this version. Fail on unrelated or unknown equations.
3. Use `publication.annotation(selection, y, viewport)` for the first global match. A valid selection with no match produces an explicit “no match” in the text and no mark. Unknown names or unavailable selected values fail. If a match is outside the viewport, preserve the answer in text, omit the mark and report the clipping. Never search again in the window.
4. Default to a point. For `highlight = "pair"` use `matched().ordered_index()` and the next ordered row in `publication.table(&[TableColumn::Coordinate], None)`. Look up both full series values by coordinate. A missing successor or undefined Y is an invalid pair request. If only one endpoint is visible, suppress the complete pair and issue a diagnostic. Restrict `shade = "row"` to equal Y values, between those endpoints. Include both coordinates in the text.
5. Use a closed label vocabulary. `{param:name}` works in references and annotations. Annotations also accept `{first}`, `{field:path}`, `{next:path}` and `{result:name}` via `SelectedCoordinate`, `SelectedField` at current or next offset and `SelectedColumn`. Use plain cell `text()` and append its unit once when present. Double braces escape literal braces. Reject unknown tokens, nesting, format strings and free expressions. Leave titles, captions and alt as literal text. Escape each output context separately.
6. Use numeric positions for labelled Y ticks. Resolve each supplied string by coordinate and reject conflicting labels for the same value across the full series. Never infer enharmonic spelling. Use `with_display_settings` for precision 0–15 on computed views. Keep the core default if omitted. Use shortest round-trip decimal values for the raw data view. Shorten tick labels only when adjacent ticks stay distinguishable. Changing precision must not change any comparison, coordinate or selected row.

The selection rows already support a future visual subset. Use `DocumentSelection::rows()` and preserve gaps if such a layer is added. `DocumentSelection::mean()` summarises the matching comparison's left operands. The document grammar has no general `mean(other_column)` operator. Avoid a parallel expression language or ad hoc reductions. Track wider statistical charts separately.

### Agreement with mdbook-mathscribe

Adopt the [sibling proposal](https://github.com/calyau/mdbook-mathscribe/blob/498a166eca3d2ad43310f68c0c0794d9a5b1bf27/project01-mathematical-publishing/project-plan.md) for relative file names, typed references and precision. Add optional `variant = "narrow"` on a calculation figure with `[preprocessor.plotters.variants.narrow]` and `threshold = 90` in the book. Keep the sibling's overrides in its own namespace. Reject nonexistent variants and unknown or nonfinite overrides. Derive each run by replay from the immutable base, including after another variant. Check a real file edit separately.

The plugins are separate processes. Share document and data bytes, logical names, effective parameter values and display policy. Compare identities where the inputs coincide, plus the actual values, selection, equation and caption. A disagreement must be visible in the composition test. Check a sentence, a worked equation, a table and the figure in both orders. The sibling sketch runs after `links`. For the reverse order, place both before `links` in the test book and check literal directives and generated output again. Record the actual process order and any required configuration change. A substitute sibling can exercise pass-through only. P4 requires the real tools.

## Drawing and typography

Resolve the built-in default or a named theme from `theme/plots.toml` at the book root. Keep the theme independent of the scientific inputs. For example, provision a licensed local font in the sample and declare its family.

```toml
[themes.oth]
font = "Noto Sans"
width = 1050
panel-height = 370
png-scale = 2
background = "#ffffff"
ink = "#1d2a3d"
series = ["#00696f", "#71389c"]
reference = "#a7480e"
```

- Separate projections, measured layout and drawing. Use Plotters for the axes and primitives. Align the panels to the same plot rectangle in X using the widest Y labels. Start with linear scales. Derive Y bounds from visible points and references with padding. Handle a singleton and constant data explicitly. Reject reversed ranges, unusable spans, unsafe dimensions and excessive tick counts before allocation. Do not invent missing values or connect across invalid rows.
- Measure text with the chosen font. Check for ♯, ♭, mathematical symbols and non-ASCII labels. Verify missing glyph and fallback behaviour on a clean machine. Supply local font files with licence and digests or document the exact provisioning step. Test actual SVG text in a browser as well as resvg raster output. An external SVG may not inherit the book's fonts. Use portable embedded fonts or paths if required to match metrics.
- Try bounded label positions in a deterministic order. Reserve ticks, plot boundaries, other labels, points and leader lines. Prefer moving a callout to obscuring the curve. If it will not fit, use a keyed marker and a readable note below the plot. Keep the selected value in the text. Check cramped widths and long translations. Use shape, line pattern and explicit wording alongside colour.
- Put alt text, caption, units, selected results and a labelled table of plotted coordinates in the chapter. Expose full precision through a local data view and identify the plotted range. Avoid flattening numbers into the image alone. Place `equation(...).mathml()` adjacent to the panel in HTML, preserving author symbols and including a readable explanation. For EPUB verify MathML and OPF properties or ship a clearly identified accessible fallback from the same published equation with explanatory text. Raw LaTeX alone is insufficient. Never parse generated mathematics back into data.
- Produce scalable local SVG for HTML and rasterise that drawing locally for EPUB. Compare PNG dimensions and content with the vector version at the intended display size. Inspect narrow and wide screens, light and dark backgrounds, greyscale print, magnification, reading order and the edition without images. Keep all resources local. Validate HTML links, extracted EPUB chapter paths, MIME types, OPF entries, image bytes and navigation. Include EPUBCheck and a named reader with version in the acceptance record.

## Exercise matrix

Expected outcomes for implementation and independent review follow. The earlier rehearsal covered only the cases stated above.

| Case | Required observation |
|---|---|
| Raw C2 | Compare all 33 deviations against original rows, including signs, order, endpoints and a single changed value. Shuffle input and check equal geometry. Different bytes still change provenance. |
| Shared C2 | On 14–24 both panels show 11 points. Complete domains contain 32 intervals and 33 keys. Interval 24 uses 25. Extending to 33 keeps key 33 without inventing interval 33. |
| Edit and replay | At 100, 95 and 90 cents the respective first lower partials are 17, 18 and 19. Verify the moved line, marker, result and text. Key pairs start at 22, 25, 28 and 30. The first stays 22–23 at F♯6. The symbolic equation stays fixed. |
| Rounding | A cutoff of 98.953 first selects 18 even though the interval at 17 displays as 98.95. Exercise 0, 2 and 15 places. Reject 16. |
| Zoom | On 20–24 retain 24→25 and the 22–23 pair. Suppress the earlier interval mark. At 14–22 suppress the incomplete key pair. Confirm the global answers in text and diagnostics. |
| Data dependence | Perturb only the frequency at 18 by a small amount. Only intervals 17 and 18 may move. Supplied MIDI values remain unchanged. A label disagreement at a repeated MIDI number must fail. |
| Other domains | `ideal.toml` has 128 results from `(n + 1) / n`. A successor-based version using `next(n)` ends at 127. `population.toml` gives rates 1 and 2/3, selecting sample 2. Doubling `scale` yields no slow sample. |
| Ordering | With keys 2, 5, 9 and no fixed step, a pair starting at 2 ends at 5. A declared step of 1 fails. Reject a final-row pair. Test repeated and fractional X with an independent order field and a vertical segment. |
| Error boundaries | Exercise empty and invalid inputs, duplicate keys, nonnumeric fields, a hidden invalid value, missing successor, bad theme, unsafe path, escaped labels and oversized image. Distinguish no match from empty viewport and invalid data. |
| Rebuild | Change data, equation, parameter, precision, theme and font separately. Check exact dependencies, identity, no stale links and no writes on a failed validation. Exercise a read-only source via staging and a pre-existing unowned asset. |
| Distribution | Package and install into a clean environment. Provision locked dependencies and fonts, then disconnect. Recreate all examples from the guide in a different directory. Verify standalone builds, the actual sibling in both orders and the helper on and off. Compare a no-plugin control. |

## Book-wide style resolution decision · 30 December 2026

Duncan's Arc 01 steering makes book-wide style ownership explicit. Arc 01 supplies a single immutable internal default style value to Plotters and hashes its resolved values with figure identity. It preserves the demonstrated default appearance and does not parse public theme configuration.

In Arc 02 the preprocessor table accepts default-theme = "oth" and optional theme-file = "theme/plots.toml". Resolve the theme file from ctx.root, with the existing bounded contained local-file policy, independently of source/rendered chapter paths. The precedence is explicit per-figure theme, then book default-theme, then the built-in default. The theme file's own unused styles must not perturb figures. A missing explicit theme or explicitly configured missing theme file is an actionable error. The default file is only needed when resolving a named selection. Unknown style keys and invalid dimensions/weights remain errors. Resolve the selected style before identity/drawing and include all effective style values, not an unrelated whole-file digest, in identity.

Tests compare nested chapters inheriting the book default, a chart with an explicit alternative and an unset built-in fallback. Editing one selected style changes every inheriting chart and its identity, preserves an explicit unchanged alternative, and changes no full-precision data. Editing an unused style has no chart effect. Changing theme-file or root while keeping the same resolved style preserves appearance and numerical meaning, with logical provenance recorded where applicable. Missing names/files and escape paths fail contextually. This extends the earlier named-theme design without introducing another scientific-input or expression language.
