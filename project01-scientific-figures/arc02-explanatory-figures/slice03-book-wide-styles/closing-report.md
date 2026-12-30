# Slice 03 implementation return

## Assignment and state

The active assignment is cc-prompt.md for Book-wide styles and measured typography. Source began clean at ecb5aa51489273cc18e913624a55142c631f823e on feature/explanatory-figures. The proposed delivery is c4d9db2e0e0978811e6664b3218bf2a2ac9d3011 on the same branch. Source and index are clean. The commit contains adjacent Codex and Billo AI co-author trailers in one paragraph, verified through git's parsed trailers. No planning commit, push, merge, main, release, sibling or Arc 03 action occurred.

## Intake and readback

The full current prompt, slice plan and ledger, parent arc plan and ledger, project design and ledger, planning AGENTS.md and Slice 02 verification and retrospective were read. The project plan sections on the three author journeys, definition of done, book-wide styles and Arc 02 authority were read. The initial combined output was truncated and bounded reads recovered the required text. The predecessor's late-intake limitation and its precision-literal discrepancy remain in the historical record.

The collaboration framework, project management guide, CC engineering intake and Rust contracts were consulted, including EH-01, EH-05, EH-06, ID-05, AP-01 and AP-02. The preflight was sent to CDC before source mutation. The current configuration, request, style, rendering, computation, HTML, assets, tests, guide and staging code were inspected. The cached fontdb 0.23 query, face-data and file-loading APIs, rustybuzz 0.20.1 face, buffer, shaping and position APIs, ttf-parser 0.25.1 glyph and bounds APIs, and resvg/usvg 0.46 parsing, font database, bounds and rendering APIs were consulted.

Separate numerical queries checked the pinned C2 projection and its 33 supplied rows, 32 adjacent intervals, first crossings and supplied repeated keys. The final row has no successor interval. The population and generated fixtures were inspected separately. The bundled Latin Modern Math font has the required music symbols, Greek and accented glyphs. Real shaping and glyph metrics were checked against the C2 labels. Its bytes and both complete license texts are preserved with provenance and SHA-256. Source and example copies have font SHA-256 6075562b771f8b82f0c179e363389684f2dd09de30038269e2628e504bd7be0f. Fixture data and calculation files have no changes from the baseline.

## Proposed row dispositions

All rows are proposed done pending CDC's independent verification.

| Row | Status | Evidence |
|---|---|---|
| T1 | done | Strict book-root catalogue and request selection implement explicit figure, book default, then built-in precedence. tests/themes.rs exercises two nested inheritors, an explicit alternative, fallback, relocation and a second absolute root. Missing configured files and names, unsafe paths and escaping symlinks, invalid keys, colors, dimensions, weights and missing glyphs fail before installation. |
| T2 | done | Resolved values and the actual font fingerprint enter identity. Editing the selected style or font changes only its inheritors. Editing an unused style and moving the catalogue preserve the outputs. The alternative stays byte and identity stable. Scientific panel values and run identity remain unchanged by presentation edits. The separate host replay confirms these effects. |
| T3 | done | Shared measured left boundary and aligned X rectangles preserve independent Y bounds. Existing actual SVG mark-coordinate, paint-order, viewBox, extreme-number and exact-tick oracles pass. Outlined text uses the same shaped face as measurement. Actual glyph bounds clear X ticks and center Y labels. All ten supplied C2 key names fit. Actual resvg rendering of the final host SVG produces the review raster. |
| T4 | done | Deterministic bounded callouts reserve marks, curves, references, other labels and leaders. A keyed note preserves unplaceable labels. Tests exercise reference keys and patterns, long-label rejection and fallback, and actual final glyph descent. Footer padding uses measured ink for the selected face. A deepest-glyph test exceeds the fixed allowance. Root's actual WebKit check of the complete preview found 242 outline groups without clipping or pairwise label intersections. |
| T5 | done | Reader prose, native MathML, complete tables, result labels, literal alt and captions, direct SVG/JSON links and scoped mobile spacing are shipped. The native shared fence, explicit quiet theme, nested inheritance, raw five-line lesson, inline and generated calculations, population/no-match, ideal 128/127 and Tonnetz examples build. The guide explains local fonts, editing the base style, explicit overrides and contained catalogue relocation. |
| T6 | done | The verified package was extracted and installed offline into an independent prefix. Its stage script built 11 figures through the actual mdBook 0.5.4 host. A read-only packaged example retained all 30 byte/mode entries. Independent original/repeat and separate data, parameter, equation, precision, theme and font edits passed. Invalid theme input failed without new assets. All figure links, SVG viewBoxes, JSON and font hashes were checked. |

## Gates and review paths

Cargo fmt --check, cargo clippy --offline --locked --all-targets --all-features -- -D warnings, cargo test --offline --locked --all-features, cargo doc --offline --locked --no-deps and cargo package --offline --locked passed. The final suite has 45 passing tests and zero failures. Package verification compiled the 61-file archive. Its SHA-256 is a2437b26102ee34729182b7c76281a7606d9f8f46274e1135974508bff414c5e.

The isolated package, installation and staged host are under /private/tmp/plotters-s03-package.TPRLLB. The real host is /Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook.

Final packaged HTML chapter
/private/tmp/plotters-s03-package.TPRLLB/staged-book/book/study/index.html

Final two-panel SVG
/private/tmp/plotters-s03-package.TPRLLB/staged-book/src/study/plotters-assets/scatter-8fa00b357c2c998958c7e5b69b55a9e4a8f7f8e01df6bc53ef0e6810bc532513.svg

Exact SVG rendered by resvg to 1050 × 1154 pixels
/private/tmp/plotters-s03-final-main.png

The packaged host replay was run from /private/tmp/plotters-s03-host-replay.py. Original and repeated builds yielded identical 11 figure identities and contents. A frequency perturbation changed six figures, a threshold edit and equation edit each changed three, and a precision edit changed one. The selected theme and font edits each changed ten figures while the explicit quiet figure stayed unchanged. Numerical panels and run identity were unchanged for those presentation edits. Every edit was restored and checked against the baseline. The invalid theme build produced no new source assets.

## Failures and limits

Focused theme tests initially omitted required raw fields and compared identities across different logical source paths. The corrected test compares appearance across nested sources and identity under equivalent roots. The first layout regression selected Y ticks with an overly narrow X-coordinate tolerance. Actual SVG anchors established the proper tolerance. Clippy requested a collapsed conditional, which was corrected.

The first root WebKit review found X tick ink too close to the baseline and Y labels above their gridlines. The outline conversion now accounts for actual ink bounds and leaves clear X spacing. Reference keys were added to standalone SVGs. Root confirmed the main C2 case. A subsequent full-example review found the population fallback note clipped at the bottom. The footer now reserves measured descent plus margin, with an actual-glyph regression. Root rechecked the complete preview successfully. The final measured padding also handles deeper glyphs in provisioned fonts.

The staged edit replay initially replaced the shared palette color in both themes. Restricting that edit to the selected theme made the independence check discriminating. The resource audit initially counted mdBook's favicon as a figure. Restricting the audit to figure resources passed. Byte-exact upstream license files contain trailing whitespace, so the staged whitespace check excluded those two license copies while checking all other changes. License bytes were preserved.

The source uses portable glyph outlines with inspectable text and bounds, rather than browser font substitution. The shipped output is HTML with SVG and JSON. PNG scale is validated for later use and the raster is verification evidence only. EPUB and actual sibling composition remain later gates.

## Bubble-up to the arc

1. The final planned style increment is proposed complete at c4d9db2e0e0978811e6664b3218bf2a2ac9d3011. Authors can share a book style, override it per figure and rely on measured portable typography and accessible results.
2. No structural resequencing is needed. The separate fresh arc reviewer should verify composition across the completed increments. The actual reader review exposed and resolved two distinct layout findings.
3. The specified-versus-delivered diff covers T1 precedence and validation, T2 effective identity and isolation, T3 measured aligned geometry and real glyphs, T4 bounded labels and fallback, T5 reader prose and complete examples, and T6 offline package and real-host replay. The private layout and outline implementation follows the permitted proportional route. No numerical policy or public scientific grammar changed. EPUB, sibling both-order composition and publication remain outside this increment.

## Supporting artifact inventory

No durable supporting artifacts were added under artifacts/. Fonts, licenses, examples, guide and tests are source deliverables. Temporary package, replay, HTML, SVG and raster paths are given above.

## Ownership return

CC explicitly releases source/index and this closing-report.md to CDC now. No further source or planning edits will be made under this assignment. All six rows await independent verification.

## Refinement 01 · 30 December 2026

### Assignment and preflight

The active assignment is cc-prompt-iteration01.md at planning e95ad28. Source began clean at c4d9db2e0e0978811e6664b3218bf2a2ac9d3011 on feature/explanatory-figures. The proposed delivery is 9be218864317b70e3dbdff61b3592f59e4ae53c0 on the same branch. Source and index are clean. The local commit has adjacent Codex and Billo AI co-author trailers in one paragraph, verified with parsed trailers. No planning commit or external action took place.

The complete refinement prompt, slice plan and ledger, CDC verification, predecessor prompt and current closing report were read. The design Drawing and typography section and current layout::measure, Font::ink_bounds and outline_svg, Panel::svg_layout and lib::render were inspected. Prior contracts remain active. The preflight went to CDC before source mutation. The earlier report and independent findings remain above and in cdc-verification.md.

CDC's supported heading-size 48 witness had a baseline at 21 and actual ink from -33.312 to +0.528 relative to baseline, placing its top at -12.312. Its Value {first} √ witness placed 15.36 pixels of descender below a fixed baseline, extending 9.36 pixels beyond the callout box. These are distinct from the successful default and compact examples.

### Fresh and retained row evidence

All rows are proposed done pending independent CDC review.

| Row | Status | Evidence |
|---|---|---|
| T1 | done | Retained strict theme precedence, root/relocation, path, font and failure tests pass unchanged. No public grammar or resolution changes. |
| T2 | done | Retained selected/unused style and font identity tests pass. The fresh installed host replay confirms the quiet override and unchanged scientific values and run identities for presentation edits. |
| T3 | done | Actual heading ink determines a shared title band and per-title origin. Plotters draws from the measured common top. The public-binary regression uses size 48 and two titles with different descenders, checks actual usvg glyph bounds against canvas and plot, and independently maps every SVG point to the measured rectangle. Oversized titles fail before writes. Existing numerical, reference, tick, alignment and paint-order oracles pass. |
| T4 | done | Callout boxes use actual ink bearings, ascent and descent, with padded text origins passed to drawing. Public-binary tests inspect actual usvg outlines for the radical and a negative-bearing glyph, with positive margins on every side. Existing collision, keyed fallback and deepest-footer tests pass. |
| T5 | done | Retained reader prose, MathML, tables, accessible links and scoped mobile layout pass. Root confirmed the repaired complete example in actual WebKit across 11 SVGs and 258 label groups, with a readable raster. A separate default pair-text issue was reported for the next bounded packet and remains outside this refinement. |
| T6 | done | All shipped examples build through the actual mdBook 0.5.4 host from a distinct offline package installation. Read-only source bytes and modes remain unchanged. Original/repeat and separate data, parameter, equation, precision, theme and font edits pass. Invalid theme input fails without new assets. |

### Gates and review paths

Cargo fmt --check, strict offline locked all-target/all-feature clippy, cargo test --offline --locked --all-features, cargo doc --offline --locked --no-deps and cargo package --offline --locked passed. All 47 tests pass. The verified 61-file package SHA-256 is 034fae7a6e791fdb94b2c02589885ed27abe9ab336ecc1dea161e11e64942a31. It was extracted and installed into /private/tmp/plotters-s03-refine01.RwA288/install. The fresh host replay under that directory built 11 figures, reproduced stable repeat identities and restored every independent edit. Data changed six figures, parameter and equation three each, precision one, and theme and font ten each. The explicit quiet figure remained stable.

The early complete reader preview is /var/folders/_j/0spgkqmj781_drg31_1tzgtr0000gn/T/plotters-study.lX1Wxl/book/study/index.html.

Its representative SVG is /var/folders/_j/0spgkqmj781_drg31_1tzgtr0000gn/T/plotters-study.lX1Wxl/src/study/plotters-assets/scatter-d95f53f6b3f8aa77aa3c66e89872b304c68e70828fca3acf9fad8fbae1a8f4a0.svg.

The exact resvg raster is /private/tmp/plotters-s03-refine01-main.png. The packaged book is /private/tmp/plotters-s03-refine01.RwA288/staged-book/book/study/index.html.

### Failures and limits

The two independent vertical-ink counterexamples remain recorded above and in CDC's verification. The original implementation's fixed heading baseline and fixed callout height were insufficient. The repair keeps the original preferred baseline and minimum box dimensions where they fit, growing the shared band or box only when ink requires it. Focused regressions and all gates passed. The current root reader confirmation covers the complete shipped preview. No calculation, selection, theme precedence or public grammar changed. EPUB and sibling composition remain later work.

### Bubble-up to the arc

1. The style increment is proposed complete at 9be218864317b70e3dbdff61b3592f59e4ae53c0. The repair gives supported larger headings and deep or overhanging callout glyphs sufficient measured space.
2. No structural resequencing is needed. The new default pair-text finding belongs to the next bounded reader refinement. The separate composition review remains pending.
3. The specified-versus-delivered diff retains T1 precedence and validation, T2 effective identity and isolation, T3 measured aligned geometry and actual glyphs, T4 bounded collision-aware labels and fallback, T5 complete accessible reader examples, and T6 offline package and host replay. This refinement completes vertical ink ownership for headings and callouts. No numerical policy, scientific grammar or scope changed.

### Artifact inventory and ownership return

No durable supporting artifacts were added under artifacts/. Source tests are deliverables. Temporary package, host, preview and raster paths are recorded above.

CC explicitly releases source/index and this closing-report.md to CDC now. No further source or planning edits will be made under this assignment.

## Refinement 02 · 30 December 2026

### Assignment and preflight

The active assignment is cc-prompt-iteration02.md at planning 67d19cc. Source began clean at 9be218864317b70e3dbdff61b3592f59e4ae53c0 on feature/explanatory-figures. The proposed delivery is 86db201c8dedf670dd8c0c7b634421659ae1e2f6 on the same branch. Source and index are clean. The local commit contains adjacent Codex and Billo AI co-author trailers in one paragraph, verified through parsed trailers. No planning commit or external action occurred.

The complete refinement prompt, slice plan and ledger, CDC verification and current closing report were read. The predecessor prompts, design Numerical meaning and labels rules 3–5, computed annotation projection and HTML rendering were inspected. The preflight went to CDC before mutation. Earlier reports and findings remain intact.

CDC's installed witness drew a valid 22–23 pair while its primary text contained only 22. A literal custom label could omit both coordinates. The original structured endpoints were correct. The repair generates the default label after validating both ordered endpoints, and provides a collapsed semantic table for every matched pair. The table is identified as full precision. Authored labels remain resolved and escaped once in the primary reading path. A clipped pair retains both endpoints in the disclosure while its whole mark remains suppressed. No-match produces no endpoint table.

### Fresh and retained row evidence

All rows are proposed done pending independent CDC verification.

| Row | Status | Evidence |
|---|---|---|
| T1 | done | Retained strict theme precedence, local paths, validation and no-write failures pass. No theme resolution changed. |
| T2 | done | Retained selected and unused theme/font identity and scientific invariance tests pass. The fresh installed replay confirms explicit alternative stability. |
| T3 | done | Retained measured headings, actual glyph and callout bounds, aligned plot geometry, exact ticks and independently mapped SVG marks pass. No layout algorithm changed. |
| T4 | done | Retained global selection, ordered pairs, clipping, reference, collision and fallback checks pass. The irregular default test proves the successor of 2 is 5. |
| T5 | done | New public-binary HTML tests cover the default pair, literal Same key, a token label naming both coordinates, a clipped pair and a no-match. Tables contain the actual endpoints and explicitly identify full precision. The primary label appears once. Root checked the expanded reader witnesses in WebKit at 390px. |
| T6 | done | The verified extracted package was installed into a distinct prefix. All shipped examples and the additional reader witnesses build through actual mdBook 0.5.4. The separate host replay confirms stable repeats, independent edits, read-only source preservation and failure without new assets. |

### Gates and review paths

Cargo fmt --check, strict offline locked all-target/all-feature clippy, cargo test --offline --locked --all-features, cargo doc --offline --locked --no-deps and cargo package --offline --locked passed. All 49 tests pass. The verified 61-file package SHA-256 is b3ef7d2f4c3211e10d77e42d4d8a2f78e982b6083a8474c2e70fc8e20fe68676.

The package was extracted and installed into /private/tmp/plotters-s03-refine02.kcA0rg/install. The packaged host witness chapter is /private/tmp/plotters-s03-refine02.kcA0rg/staged-book/book/study/index.html. The initial complete reader preview checked by root is /private/tmp/plotters-s03-reader02.DVlQig/book/book/study/index.html.

The packaged replay retained all 30 read-only source byte/mode entries and 11 stable repeated figure identities. Separate data, parameter, equation, precision, theme and font edits changed six, three, three, one, ten and ten figures respectively. Every edit was restored. The invalid theme failed without new assets. The additional packaged witness build checked the default, literal, named, clipped, irregular and no-match cases.

### Failures and limits

The first owned witness rebuild lacked the preprocessor on PATH. Rebuilding with the freshly compiled binary on PATH passed. The independent package build used its own installed binary. All previous typography findings and successful reader checks remain recorded above. The earlier default pair witness is resolved without changing scientific values, public grammar, theme precedence or layout algorithms. EPUB and actual sibling composition remain later gates.

### Bubble-up to the arc

1. The style increment is proposed complete at 86db201c8dedf670dd8c0c7b634421659ae1e2f6. Both ordered endpoints are available to readers for every matched pair, including custom labels and clipped results.
2. No structural resequencing is needed. The separate fresh composition review can proceed after independent acceptance of this repair.
3. The specified-versus-delivered diff retains T1 precedence and validation, T2 effective identity and isolation, T3 measured aligned geometry and actual glyphs, T4 bounded labels and fallback, T5 complete accessible reader examples and pair results, and T6 offline package and host replay. The repair changes only default pair wording and the semantic endpoint disclosure. No scientific policy or scope changed.

### Artifact inventory and ownership return

No durable supporting artifacts were added under artifacts/. Tests are source deliverables. Temporary package, host and reader paths are recorded above.

CC explicitly releases source/index and this closing-report.md to CDC now. No further source or planning edits will be made under this assignment.
