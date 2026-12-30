# Slice 01 · Publication editions · CC closing report

## Assignment and source

Initial assignment [cc-prompt.md](cc-prompt.md), matching [slice-plan.md](slice-plan.md). Opening source 86db201c8dedf670dd8c0c7b634421659ae1e2f6, clean feature/reproducible-publication. Planning opening be6bf9e. Source proposed-done at 3ffd2e50e7616b473eb94067a5bec67ca3a203a3, clean feature/reproducible-publication. Both required adjacent co-author trailers verified with git interpret-trailers --parse. Independent acceptance remains with CDC.

## Intake and readback

Read the complete issued prompt, slice plan and ledger, planning AGENTS.md and arc-plan.md, and the named project/design sections. Source Cargo.toml, lib.rs, assets.rs, main.rs, style.rs and stage-example.sh were read in full. The source protocol test, README, author guide and lifecycle document were inspected for the affected behavior. The skill entrypoints and guide README were loaded, with bounded follow-up reads after tool output truncation. The first intake output was truncated and the follow-up was not a complete verified delivery of every line of the long skill guides. This is an intake evidence limitation. Relevant AP-02/09/10/25/33 and EH-01/05/12 sections were subsequently read in full. Cached resvg/usvg/zip and mathscribe source API excerpts were inspected for the triggered implementation. The project-management closing guide was inspected for the three bubble-up questions.

The test-population query enumerated names and renderer/asset reference counts across every tests/*.rs and tests/common/*.rs. It found the original 45 integration tests and retained four unit tests, plus the new edition/finalizer tests. Relevant protocol and integrity cases were inspected and exercised by the full suites. Query coverage does not imply a full semantic read of every test body. The query and selected guideline section follow-up occurred after initial implementation.

Contract readback before source edits was recorded here in abbreviated form. The projection and layout in lib.rs must remain scientific owners, with edition-specific output from one outlined SVG. Raster dimensions and the 64 million pixel bound must be checked before allocation, and all assets validated before installation. EPUB must expose complete values and native MathML plus structural text, and its archive needs explicit publication. Only the known creator/language collision is repairable. The creator and refines remain intact. The output must be new and atomic. The source and this report are the only owned writes. E1–E6 require actual host, failure, reader and package checks. The reader's enlarged layout exposed a precision/width issue, corrected with stacked EPUB values, full-precision lines and scoped CSS.

## Row walk

All six rows are proposed done pending independent review.

| Row | Disposition | Evidence |
|---|---|---|
| E1 | proposed done | Quiet html/epub/pdf probes and old host rejection in protocol/editions tests. Actual mdBook 0.5.4 multi-renderer build in ccstage.Xg3RtB includes nested chapters. |
| E2 | proposed done | editions_reuse_and_rasterize_the_same_projection decodes 1x/2x/4x PNGs and compares all pixels to independently rendered SVG, compares edition JSON and distinct-root bytes. Later over-budget figure fails before installs. Original numeric suite retains the C2 11/11, 32/33, successor, threshold and pair checks. |
| E3 | proposed done | static_epub_preserves_math_and_full_precision parses XHTML-compatible markup, checks exact MathML, grouped C2 equation text, 98.95459223036794 and domain counts. Structural visitor tests reject unsupported nodes and arity. Root independently checked Xg3RtB with EPUB.js 0.3.93, Chromium accessibility tree and MuPDF 1.28.7/PyMuPDF 2.3. Reader evidence reports 11 images, 8 equations, 17 tables and exact full precision at 768/16, 390/16 and 390/22. |
| E4 | proposed done | Repeated editions in both orders, owned marker and missing PNG failure, original symlink/conflict/concurrency/partial-install tests. SVG/JSON/PNG digests are covered by the edition marker. Validation precedes installation and no stale book is emitted. |
| E5 | proposed done | tests/finalize.rs uses real CLI on deterministic fixtures, compares exact OPF edits and other bytes/order/compression, checks stored mimetype and byte idempotence, rejects malformed/escaping/duplicate cases and existing/aliased outputs. Source-free controls with and without author are attributed to CDC below. Committed CLI also finalized the real raw EPUB with clean EPUBCheck. |
| E6 | proposed done | scripts/stage-example.sh --example explanatory-figures --editions both produced Xg3RtB; raw EPUBCheck exits 1 with OPF-014, finalized exits 0 with zero errors/warnings. Root independently checked HTML light/dark/mobile and A4 print and the actual EPUB reader matrix. Clean locked package verifies and includes source font/license, scripts, docs and examples. Slice 02 retains independent install/composition replay. |

## Commands and results

From the source checkout, with CARGO_NET_OFFLINE=true for Cargo gates

- cargo fmt --check, exit 0.
- cargo clippy --all-targets --all-features -- -D warnings, exit 0.
- cargo test --all-features, exit 0.
- cargo test --no-default-features, exit 0.
- cargo doc --no-deps, exit 0.
- cargo package --locked, initial exit 101 because the source tree was dirty. Preliminary cargo package --locked --allow-dirty passed. After source commit, clean cargo package --locked exited 0, packaging and verifying 67 files.
- cargo test --test finalize --offline, exit 0 after preserving the OPF ZIP attributes with file.options(). The complete suites ran before that small change, and strict Clippy and finalizer tests were rerun afterward.
- Actual tool paths /Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook and mdbook-epub, both 0.5.4. Staging command was bash scripts/stage-example.sh --example explanatory-figures --editions both --mdbook /Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin/mdbook --output /private/tmp/mdbook-plotters-arc03/ccstage.Xg3RtB, exit 0.
- java -jar /private/tmp/mdbook-plotters-editions.HyvJejPc/epubcheck-5.4.0/epubcheck.jar on the Xg3RtB raw EPUB, exit 1, one OPF-014. Same command on its publication EPUB, exit 0, zero warnings. The committed CLI finalized the same raw input to Scientific figures committed publication.epub, exit 0, and EPUBCheck on that output exited 0 with zero warnings.
- CDC independently built source-free controls under /private/tmp/mdbook-plotters-arc03/cdc-controls. No author passes EPUBCheck; author Study yields two duplicate-ID diagnostics for epub-creator-0. These are CDC observations. No external publication was performed.

## Artifacts

First actual HTML and raw EPUB at /private/tmp/mdbook-plotters-arc03/cc.TIJQ7f/book/html/index.html and book/epub/Scientific figures.epub respectively. Intermediate finalization and grouped equation candidate at /private/tmp/mdbook-plotters-arc03/cc.bpPymD. Final staged HTML at /private/tmp/mdbook-plotters-arc03/ccstage.Xg3RtB/book/html/index.html, raw EPUB at book/epub/Scientific figures.epub and publication at book/Scientific figures publication.epub. The committed finalizer output is in the same book directory as Scientific figures committed publication.epub. Root's reader evidence is under /private/tmp/mdbook-plotters-editions.HyvJejPc/creader, cjs and chtml. Gate logs are /private/tmp/mdbook-plotters-arc03/cc-gate-*.log and cc-package-precommit.log. No durable slice supporting artifacts were added. Deliverable docs and examples are in the source package.

## Bubble-up to the arc

1. The assigned first increment is implemented on 3ffd2e5. Actual staged HTML and EPUB, explicit finalization, static alternatives and bounded raster assets are usable. Independent acceptance remains pending.
2. The reader checks surfaced width and accessibility concerns resolved within this slice. The remaining Slice 02 package/install, author replay and sibling/helper composition scope is unchanged.
3. The delivered source covers the edition, lifecycle, finalizer, immediate documentation and staging obligations. Full expanded guide, independent installed-package replay and real sibling/helper matrix remain assigned to Slice 02. No push, merge, release, or sibling changes were made. The intake evidence limitation above remains visible for CDC review.

## Refinement 01 · Current intake and contract readback

Assignment cc-prompt-iteration01.md and updated slice-plan, ledger, CDC verification and this entire prior report read against planning 81b79f364222963cf942428ddcb98f9b034d3070. Source is clean 3ffd2e50e7616b473eb94067a5bec67ca3a203a3 on feature/reproducible-publication. Original prompt ownership, reading manifest, design spine and return requirements remain binding. The original intake timing and incomplete delivery disclosed above remain historical limitations.

Current intake includes the full collaboration-framework entrypoint, project-management guide index, implementation-prompt authoring guide and rust-guidelines entrypoint, with bounded reads of previously truncated content. Loaded the manifest's required project and design sections, applicable normative planning and engineering sections, and the five work-verification guides. Read source Cargo.toml, assets.rs, main.rs, style.rs, stage-example.sh, lib.rs, relevant computed.rs projection/layout, and complete publication.rs and tests/finalize.rs. Repeated the complete tests source-population query over tests/**/*.rs and inspected the entire names and renderer/asset-reference output. This query establishes population and reference coverage, not full semantic reading of every test body. Prior selected Rust anti-pattern and error-handling sections and cached dependency API readings remain relevant.

Present contract readback from the refinement prompt and E5/E6 ledger is that the finalizer accepts only the governing namespaced container/rootfiles/rootfile hierarchy with exactly one applicable OPF, retains contained local paths, and preserves original input and unrelated member bytes. The OPF edit must insert a MathML property using the source element name boundary, including prefixed and explicit-end elements and quoted > attributes. Only the recognized creator/language collision may be repaired. Validation precedes creation of a new output. CLI tests must expose both old defects and preserve rejected input without output. Fresh focused tests, fmt, strict clippy, clean locked package and actual EPUB validator and idempotence/member comparisons are required. Prior E1–E4 reader evidence remains applicable only because this correction leaves scientific projection, renderer, styles and reader markup unchanged. CDC independently decides retention and acceptance. This intake is recorded before the refinement edits and cannot repair the original intake timing.

## Refinement 01 · Proposed close

Source 5ddc2e52306c7134f5a8c0517b309bec5ad630ed on feature/reproducible-publication, clean after commit and package verification. Exact source paths src/publication.rs and tests/finalize.rs. Both adjacent Co-Authored-By trailers parsed successfully. Planning write is this closing-report.md only, awaiting CDC planning commit. No external action or sibling changes.

F1 now checks the namespaced container root, its single direct rootfiles child and the single applicable direct OPF rootfile. F2 inserts the property after the source-qualified item name, preserving quoted attribute values and explicit-end syntax. New CLI tests cover wrong/missing hierarchy, nested rootfile, duplicate rootfiles, and self-closing, explicit-end and prefixed items with a quoted > in the local href. Both new tests failed on the original behavior before the source correction. Rejected cases retain the input and create no output. F3 current intake and contract readback were recorded above before edits. The initial incomplete and late intake remains a historical limitation for independent assessment.

### Row walk

| Row | Disposition | Evidence and applicability |
|---|---|---|
| E1 | proposed done, retained | Previous independent host and nested-book evidence remains applicable. This delta changes only finalizer XML processing and its tests. |
| E2 | proposed done, retained | Previous independent SVG/PNG/projection evidence remains applicable. No renderer, science or asset changes. |
| E3 | proposed done, retained | Previous Xg3RtB EPUB.js, accessibility and MuPDF reader evidence remains applicable. No reader markup, styles, equations or values changed. |
| E4 | proposed done, retained | Previous independent ownership, determinism and failure evidence remains applicable. Asset installation code is unchanged. |
| E5 | proposed done, corrected | Fresh focused CLI tests pass all 5. CDC wrong-root and wrong-parent specimens now reject with no output, and quoted-tag-delimiter succeeds. Tests compare precise OPF changes and unrelated member content/order/compression, plus input and output safety. |
| E6 | proposed done, corrected | Corrected CLI finalized Xg3RtB raw and both stock controls. EPUBCheck 5.4.0 exits 0 with zero errors/warnings for each. Repeat finalization is byte-identical for all three. Archive comparison confirms unchanged input, member names/order/compression and all non-OPF data. Real OPF receives MathML declarations, author control changes language ID, no-author control is unchanged. Prior actual staged and reader evidence remains applicable to unchanged source paths. Clean locked package verifies. CDC package install/build and acceptance remain pending. |

### Commands and evidence

- CARGO_NET_OFFLINE=true cargo test --test finalize initially failed 2 of 5 on preserved source behavior with the new tests, then passed 5 of 5 after correction.
- cargo fmt --check, cargo clippy --all-targets --all-features -- -D warnings, and cargo build --offline exited 0.
- Corrected production CLI replay of bad-container-root and bad-rootfiles-parent exits nonzero without output. quoted-tag-delimiter exits 0.
- CARGO_NET_OFFLINE=true cargo package --locked on the clean source commit exited 0, packaged 67 files and verified the extracted package.
- Evidence under /private/tmp/mdbook-plotters-arc03/cc-ref01.2bvyzF includes real, author and no-author EPUBs, repeat outputs, and EPUBCheck logs. Red test and clean-package logs are cc-ref01-red.log and cc-ref01-package.log in the parent scratch directory. No durable supporting artifacts were added. Source/package deliverables remain as in the initial close.

### Bubble-up to the arc

1. The first increment remains implemented, with the finalizer boundary corrections at 5ddc2e5. Actual staged HTML and EPUB, explicit finalization, static alternatives and bounded raster assets remain available. Independent acceptance is pending.
2. The reader checks surfaced width and accessibility concerns resolved in the initial implementation. This refinement corrects container hierarchy and quoted attribute handling. Slice 02 package/install, author replay and sibling/helper composition scope remains unchanged.
3. The delivered source covers edition, lifecycle, finalizer, immediate documentation and staging obligations. Full expanded guide, independent installed-package replay and real sibling/helper matrix remain assigned to Slice 02. No push, merge, release or sibling changes were made. The initial intake evidence limitation remains visible above.


## CDC closure follow-through

CDC accepted all six rows locally at 5ddc2e5 after the independent final review, repaired finalizer witnesses and extracted-package installation. Initial failures and intake timing limitations remain preserved above. [CDC verification](cdc-verification.md) carries the separate current verdict and retained evidence rationale. [CDC retrospective](cdc-retrospective.md) records learning and next-slice follow-through. No external action or project acceptance follows.
