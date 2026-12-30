# Slice 01 implementation return

## Assignment and state

Current assignment is cc-prompt.md, initial pass, recorded active in slice-plan.md at planning f53087d. Source began clean on feature/explanatory-figures at d1d0d907200f74390d64b81d0e91014fc6ac0605. Delivered source is 2891262ad5191dc4ae04a3847cd826a84e8e2329 on the same branch. Source commits were 3e5f079b2bdf598f3da68f07398d5379f9ba11f3, 9b53da2bd66dc2fef2569ff4fc64e367a6ad5dd5, aa322b3eafccfa8b2fe15360d30c66e9d1018741 and the delivered revision. All carry adjacent Codex and Billo AI trailers in one paragraph, checked with git interpret-trailers. Source and index are clean. No planning commit, push, merge, release, sibling change or Arc 03 work was performed.

## Intake and contract readback

Read the active prompt and slice plan and ledger, parent arc plan and ledger, planning AGENTS.md, project design and ledger in full. Project plan sections Three author journeys, Definition of done, Roadmap, Book-wide styles decision and Arc 02 authority were read in the full 1–180 line file. Planning source is the clean f53087d worktree. Source intake covered Cargo.toml, request.rs, figure.rs, style.rs, lib.rs, assets.rs, markdown.rs, main.rs, protocol, integrity and tick tests and the existing stage script and guide. The pinned Mathscribe 0.1.0 docs/publishing.md and docs/documents.md were read in full. Public signatures inspected in document.rs, document/publication.rs, document/publication/math.rs and data.rs covered parsing, resolver, evaluation, projection and notation.

The collaboration-framework SKILL.md was read in ranges 1–220, 221–440 and 441–635, and its project-management guides/README.md in full. The engineering-methods guide 07 Required reading and CC intake section was read from line 305 through the next section at line 406. Rust guides 01 ID-04–07, 03 EH-01–06 and 11 AP-01–05 were read in their complete sections. The closing-slices guide was read in full and the closing-arcs bubble-up and plan-change sections were consulted for the return. Some skill reading and the formal written intake account occurred after implementation began. This is a process deviation from the prompt's preflight timing. Source contracts were inspected before dependent edits. The reviewer should assess the timing and coverage of this record independently.

Required fixture text was read from the Mathscribe checkout and pinned registry chapter65 calculation. The shipped harmonics, ideal and population TOML and population JSON preserve the upstream bytes, with SHA-256 and attribution in the example. The C2 fixture is pinned to d11eb10090bcd088b8a8013c26255ede0318c147 and has SHA-256 b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5. The required structured query sorted all 33 rows by partial and printed partial, frequency_hz, MIDI number, MIDI name, deviation_cents and the independently calculated next-frequency interval. All 33 rows and 32 intervals were inspected, with zero errors and no interval on the final row. The binary test repeats all 32 interval calculations and compares all 33 MIDI numbers. Query coverage is separate from text reading. Conditional reads of earlier Arc 01 records were unnecessary because current source and regression tests supplied the needed contract.

The design's From a fence to a series and numerical rules require one source kind, strict mode-specific fields and a real resolved input. The document's own directory controls external data resolution. Complete series validation must precede viewport clipping, because otherwise a bad hidden value can make a partial figure appear valid. Independent domains preserve the final key and exclude the final interval. The renderer shares X bounds while padding each Y independently. Raw order-by controls connectivity even when X reverses or repeats. Native MathML is obtained from the plotted derived column. The existing asset validation and ownership protocol remains the last gate before writes. This slice delivers HTML only. Reference lines, annotation selection, precision options, labelled numeric ticks, themes and measured typography retain their assigned later slices.

## Proposed row dispositions

All six rows are proposed done pending independent CDC verification.

| Row | Status | Evidence |
|---|---|---|
| C1 | done | src/request.rs enforces one input and strict combinations. src/computed.rs resolves bounded local files, evaluates external documents and calls evaluate_generated for generated domains. tests/computed.rs covers inline/shared equivalence, malformed modes, paths, hidden invalid values and escaping document/data symlinks. Existing integrity tests cover containment and no-write failure. |
| C2 | done | tests/computed.rs checks all 32 independently calculated adjacent intervals and all 33 MIDI values against the original C2 data, then checks 11 visible points per panel on 14–24. Interval 24 is 70.67242686428197 cents using 25. On 14–33 the interval has 19 points and the key has 20, including key 33. |
| C3 | done | src/figure.rs renders scatter, line and line-points with shared X bounds, independent Y bounds and explicit tick-step key points. tests/computed.rs compares the 22 SVG circles to their projections and checks connected paths. Existing tests exercise singleton, constant, close-span, large and tiny values. Reversed ranges, zero steps, excessive ticks and empty viewports fail. |
| C4 | done | tests/computed.rs checks shuffled records, repeated/fractional X, a vertical edge and a separate reversed-X example against actual SVG polyline order. Duplicate and noninteger keys and missing or nonnumeric coordinates fail before output. |
| C5 | done | Native MathML comes from publication.equation for the matched column. The HTML includes escaped headings, labels, full-precision tables, range, complete domain and provenance. JSON includes panel values, domains, source digest and run identity. Tests inspect namespace, expression, escaping, root-free JSON and invalid equation bindings. |
| C6 | done | The shipped explanatory example and author guide include inline/shared/generated and geometry lessons. Real mdBook 0.5.4 built the nested example and the original raw example. Repeat builds reused five SVGs and a data edit added two new identities. All 28 tests, fmt, clippy with -D warnings, docs and cargo package verification passed. The extracted final package was installed offline in an isolated prefix and built an independent staged book. |

## Reproduction and limits

Commands passed at the delivered revision, except the repeat/edit host test used the earlier source build with identical drawing and calculation behavior. The final package was installed and built after the reader provenance change. The test-only commit aa322b3 added boundary checks before the final commit added reader provenance. The final package was rebuilt and installed after that change.

- cargo fmt --check
- cargo clippy --offline --locked --all-targets --all-features -- -D warnings
- cargo test --offline --locked --all-features — 28 passed, zero failed
- cargo doc --offline --locked --no-deps
- cargo package --offline --locked — 43 files, verification passed
- cargo install --offline --locked --path EXTRACTED --root ISOLATED_PREFIX, followed by the packaged stage-example.sh with the installed binary on PATH
- Host /Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook reports v0.5.4. Real host build at /private/tmp/plotters-c6-BPnTYA/computed/book/study/index.html yielded five SVGs, four MathML blocks and six tables. Original raw book at /private/tmp/plotters-c6-BPnTYA/raw/book/study/index.html yielded one SVG. Repeat and edited builds yielded 5, 5 and 7 SVGs respectively. The edit changes frequency 18 and its two adjacent intervals.
- Initial real two-panel preview /private/tmp/plotters-arc02-preview/book/study/index.html and /private/tmp/plotters-arc02-preview/book/study/plotters-assets/scatter-e385f9542bf728643b041bb60797b11631397a339a878d4815281ae98b5de05f.svg were sent to CDC for root's WebKit inspection. The preview preceded exact ticks and standalone headings.
- Final installed-package HTML is /private/tmp/plotters-accepted-package-xbzbhi/book/book/study/index.html. SVGs are beside it in plotters-assets. These temporary outputs are outside the source and may be removed after review.

Initial staging accidentally selected the default raw example. A separate staged copy then exercised the actual computed example, and the script now accepts an explicit example selector. The first resolver error type failed the Rust trait bound and was replaced by a contextual error wrapper. A Plotters key-point decorator lacked the required formatter, so a small ranged coordinate supplies explicit ticks. Initial tests assumed the C2 domain ended at 34 and compared an unbounded series with a clipped one. Corrected expectations use the actual 1–33 input and equal viewports. The first SVG order test selected the zero line, then lint rejected the iterator selection until rfind was used. Existing tests expecting line to be invalid now use an unknown type. All final gates passed. Font measurement, complete visual polish and further scientific selection controls remain later work. Inline expression location mapping is exact for literal multiline documents when the decoded text occurs verbatim in the fence. Escaped inline strings may only receive the fence-level location.

## Supporting artifact inventory

None. No durable supporting files were created under artifacts/. Source examples and guides are deliverables. Temporary host and package builds are listed above.

## Bubble-up to the arc

1. The slice delivered the computed-panels increment in arc-plan.md at 2891262 on feature/explanatory-figures. Authors can build the three journeys and explicit geometry in a standalone HTML book. The source remains on its dedicated branch without integration. The binary tests, real host and installed package demonstrate the usable capability. CDC acceptance is pending.
2. No structural resequencing is needed. The first preview showed automatic tick thinning and missing titles in the standalone SVG. Explicit tick placement and headings address those issues here. Root's WebKit review identified mobile spacing and final equation/disclosure polish for Slice 03. Its font coverage concern also belongs to the assigned typography work.
3. The specified/delivered diff covers C1 strict documents and paths, C2 complete independent numerical domains, C3 aligned rendering and tick controls, C4 explicit ordered geometry, C5 native equations and accessible data/provenance, and C6 examples, guide, host and package. The later reference/annotation/precision and theme/font obligations remain in Slices 02 and 03. EPUB and sibling composition remain Arc 03. No additional scope was silently removed. CDC should independently reproduce the rows and decide whether the recorded preview findings require plan updates.

## Ownership return

CC releases source/index and this closing-report.md to CDC now. No further source or planning edits will be made under this assignment. All six rows await independent CDC review.

## Refinement 01 · 30 December 2026

Current assignment is cc-prompt-iteration01.md at planning b36e760548943e11e26f120dd3d4b270c93bc1df. Source began clean on feature/explanatory-figures at 2891262ad5191dc4ae04a3847cd826a84e8e2329. The delivered source is adc7ea3c15ea56163dc92c3c2eea46e722f6a036. The initial report and its late-intake limitation remain above as historical evidence.

### Preflight and readback

Before source mutation, I read the complete refinement prompt, slice-plan.md, ledger.md, cdc-verification.md and predecessor cc-prompt.md. I read design.md sections From a fence to a series and Drawing and typography, plus the prior report's Intake and contract readback, Reproduction and limits and Bubble-up sections. The initial combined output was truncated. I recovered the required report sections and complete refinement prompt in a separate bounded read. The original skill and source contract reading is recorded above, including its timing limitation. I rechecked src/lib.rs render, the panel background and tests/computed.rs extraction against the current source.

CDC received the source-cited readback before any source mutation. The independent verification showed the title painted before the opaque background and the test selected a shared fence. The design requires readable figure headings and equivalent native and shared calculations. The repair must retain the same plot rectangle, exact ticks, full-precision data, native MathML and existing safety behavior. The renderer now inserts the heading after the opaque rectangle in the top margin and declares the combined viewBox. The identity discriminator changes to panels-v2 so previous immutable assets cannot conflict. The test selects the parsed inline request, checks its input kind and compares an equivalent file with the adjusted relative data path and identical viewport.

### Fresh evidence and retained evidence

All rows remain proposed done pending CDC acceptance.

| Row | Status | Evidence |
|---|---|---|
| C1 | done | The binary regression parses the actual shipped inline request and asserts inline present and calculation absent. It writes a native file with the correctly relocated data reference. Visible points, complete domains and MathML agree. Existing invalid-mode, hidden-value, path and symlink tests pass. |
| C2 | done | The full 32 intervals and 33 MIDI values remain covered by independent arithmetic in tests/computed.rs. The 14–24 and 14–33 domain checks and frequency-edit test pass unchanged. |
| C3 | done | The public-binary SVG test checks two child viewports, each opaque background before the heading and heading before the plot, the title baseline within the top margin, escaped title text and all actual X tick labels 14–24 in each panel. The original 22 circle coordinate oracle and common X bounds remain unchanged. Outer viewBox is 0 0 960 1120. |
| C4 | done | Existing reversed-X polyline, vertical segment, shuffled key and invalid-coordinate binary tests pass without changes to geometry code. |
| C5 | done | The actual native inline and relocated file-backed requests produce identical MathML and full-precision values. Existing namespace, escaping, provenance and root-free JSON checks pass. |
| C6 | done | Final verified extracted package installed into a separate prefix and built the shipped nested example with mdBook 0.5.4. The host's inline and shared JSON projections agree on all 11 points in 14–24, identical MathML and 32 complete domain coordinates. Logical source names differ as expected. |

The final candidate chapter is /private/tmp/plotters-refine01-khYfk1/book/book/study/index.html. Its two-panel SVG is /private/tmp/plotters-refine01-khYfk1/book/book/study/plotters-assets/scatter-32b451a187f3e64dac03d6d4e0d8526c87d33153845d24943c75c97b037311f8.svg. These paths were sent to CDC for root's independent visual confirmation. The staged book has five SVGs and the native inline source identity is src/study/README-fence-37.toml.

Cargo fmt --check, clippy --offline --locked --all-targets --all-features -- -D warnings, test --offline --locked --all-features, doc --offline --locked --no-deps and package --offline --locked all passed. The suite has 28 passing tests. Package verification compiled the 43-file archive. Cargo install --offline --locked --path EXTRACTED --root ISOLATED_PREFIX passed. The packaged stage script built the actual book with the installed binary. Source and index are clean. The commit trailers were verified with git interpret-trailers.

The first affected-test run failed because the test split on plain fence markers and counted the outer SVG as a panel. The corrected test selects plotters fences and skips the outer SVG. All affected and final gates passed afterward. The renderer identity was bumped after recognizing that existing immutable assets would otherwise conflict. No visual acceptance is claimed from string checks alone. Root's real reader check and CDC review remain pending.

### Bubble-up to the arc

1. The computed-panels increment in arc-plan.md is delivered at adc7ea3c15ea56163dc92c3c2eea46e722f6a036 on feature/explanatory-figures. The standalone HTML example now has visible panel headings and verified inline equivalence. The dedicated branch remains unintegrated.
2. The refinement revealed the importance of SVG paint order and testing the actual input mode. The bounded repair preserves the planned three slices. No structural change is needed. The previously recorded final typography and mobile polish remain Slice 03.
3. The full specified/delivered diff covers C1 strict inputs and real inline equivalence, C2 independent domains, C3 aligned visible headings and exact ticks, C4 ordered geometry, C5 MathML and reader data, and C6 examples, host and package. No assigned item is omitted. References, annotations, precision and labelled ticks remain Slice 02, and themes and measured typography remain Slice 03. EPUB and sibling composition remain Arc 03.

### Artifact inventory and ownership return

No durable supporting artifacts were created. The temporary package and host outputs above are available for review. The closing report preserves the initial failure evidence and late-intake history.

CC explicitly releases source/index and closing-report.md to CDC. No further source or planning edits will be made under this assignment.

CDC independently accepted refinement01 at adc7ea3. See cdc-verification.md and cdc-retrospective.md for the complete review and learning record.
