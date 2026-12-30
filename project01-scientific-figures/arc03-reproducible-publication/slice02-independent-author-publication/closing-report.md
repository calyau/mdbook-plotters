# Slice 02 · CC proposed close

## Intake and contract

Source baseline 5ddc2e52306c7134f5a8c0517b309bec5ad630ed on feature/reproducible-publication was clean. Planning opened at 01c4ebf and the preserved clarification is 8886af002cd5c037b99b55b05c0124ec78c8d358. The original cc-prompt.md and cc-prompt-iteration01.md remain preserved.

The first intake was incomplete and dependent edits began before all required text was fully loaded. Tool output truncation contributed to the gap. This timing failure remains part of the record. Source/index ownership was returned while CDC preserved the 256-byte compatibility correction. The missing extents were recovered before the subsequent metadata edits, and the current contract readback was sent to CDC before ownership resumed. Recovery does not make the initial edits timely.

The recovered intake covered both prompts, slice plan and ledger, planning AGENTS.md, the arc capability/authority/dependency and Slice 01 bubble-up, project-plan author journeys/definition of done/roadmap/style/Autonomous Mode, and design opening fixture, sibling agreement, typography and exercise matrix. Required-full skill material included collaboration-framework/SKILL.md, its project-management guide index, implementation-prompt-authoring guide and rust-guidelines/SKILL.md. Required sections included engineering methodology Notes for Codex, Roles and shared invariants, Two-Contributor Workflow and Autonomous Mode, project closing-slices, all five work-verification guides, Rust anti-pattern headings and AP-02/09/10/25/33, error handling EH-01/05/12, and software-design identity/equivalence, units/valid models and boundaries/knowledge.

Source Cargo.toml, computed.rs, assets.rs, staging script, README, author guide and lifecycle were read fully, along with the affected tests and examples, including fixture attribution and font licences. lib.rs configuration/path construction, virtual names, reader markup and asset identity were inspected. The complete test-name and renderer/identity/private-data reference query was recovered across src/*.rs and tests/**/*.rs including tests/common/mod.rs, with affected witness bodies read. The final repeat query is final-source-query.txt, 447 lines, using rg -n --glob '*.rs' with test/function/renderer/epub/identity/private/data.dirs/source/symlink patterns. Query coverage alone is not a claim of full semantic reading. The sibling README edition/build sections, data.rs and index.rs, relevant prepared.rs/main.rs/views.rs sections, chapter and sharing guides, checked book configuration and C2 definitions were read against the immutable accepted archive. The exact OTH helper was read in full.

Current readback was that public source-relative document and input names with unversioned/json metadata match the sibling. Private input IDs retain book-relative names and document-data-v1/json, preserving the kernel's 256-byte label bound. Private Document locations use book-root:// as metadata only. Physical reads still use read_source and the original allowed roots. Figure.source remains book-relative. Raw shorthand is unchanged and inline locations remain distinct. A prefix on private input IDs would break previously valid 256-byte IDs. Scientific computation, domains and display policy remain unchanged. The new native publication identities deliberately differ from the old ones.

## Source and package

Final source 008ee23e6cb9cfe08750cb40c57b090ef9afc855 is clean on feature/reproducible-publication. Source implementation commit fad8c5d5d312957af7ceccbbf3f9ad702848a09e is followed by the documentation-only commit 008ee23. The prior draft package names 8adc859 and b07c617 are superseded documentation snapshots, and the first dirty package recorded baseline 5ddc2e5. Only delivery3 is the current package. No source changes followed its packaging.

Both source commits have adjacent Codex and Billo AI Co-Authored-By trailers, checked with git interpret-trailers --parse. The exact changed paths are listed below. The Latin Modern licence retains its upstream whitespace and byte content. The staged diff whitespace check excluded that verbatim licence after git diff --check flagged its original trailing spaces and final blank line.

The final cargo package --offline --locked verified 84 files. The crate SHA256 is 946190e72a2e93ca9c2ef6c17e38b5054fe56d43eebfa5b0592b193d3b60f76b. Its extracted .cargo_vcs_info.json records exactly 008ee23e6cb9cfe08750cb40c57b090ef9afc855 without a dirty flag. Standard cargo +1.95.0 install --offline --locked --path PACKAGE --root PREFIX installed into delivery3-install outside the checkout. Every packaged file was made read-only in the owned extraction, and hashes and modes were unchanged after the three staged builds. Package-local Markdown links and all package file bytes were also checked. The guide's offline Mathscribe installation was independently run from an owned extraction of the 5536654 archive into guide-sibling-install. Tool provisioning used the prebuilt mdBook 0.5.4 and mdbook-epub 0.5.4 tools. Network installation of the host tools was not repeated.

## Row walk

### C1 · Shared identity and containment

The four new tests in tests/identity.rs use the public Mathscribe API as an oracle. The unchanged C2 TOML SHA256 is aeee4051d5e900c27a7d621877cb4b073186b9a533ed81f298c01731ab3da8b5 and JSON SHA256 is b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5. For study/calculations/harmonics.toml and study/data/c2.json at precision 2, threshold 100 yields ee046367506138de92bc81b4bbdb633490ec3f0ddb11ffe4ba025f865d42bab4. The old book-relative/document-data-v1 behavior fails this oracle. Threshold 90 is checked too. Tests cover distinct physical roots, changed document/data bytes, public/private equal-byte input metadata, outside-src generated document location, exact 256-byte private ID, missing authorization and symlink escape. The existing path, raw, inline and generated witnesses remain. The actual private-input book also omitted its private file from HTML and EPUB inventories.

### C2 · Packaged author route

The guide provides provisioning, offline installation, capability checks, independent configuration, complete raw/inline/shared/generated/successor/population/geometry fences, styles, limits and one-step EPUB publication. The paired book ships one external C2 document/data pair with attribution, licences, local font and theme, a root first chapter and nested study. It includes typed values, equation, worked example, compact table, provenance, and two panels at default and narrow thresholds. The original standalone teaching book remains intact.

The three stage-example routes ran from the read-only extracted package with the installed executable. The exact Python and shell edit recipes from the guide were also replayed on separate staged copies with a local Arial font. The source examples were never edited. HTML root, chapters and print links were checked. The supported root-level first chapter avoids mdBook 0.5.4's nested-only landing alias raw-path rebasing limitation.

### C3 · Real sibling composition

The immutable HTML baseline is 46a5f802d15865c6e8de622aa76b5fc75a6fb913 and EPUB-capable sibling is 553665482630ac3b11f85eb8bd4d4d7542e78176. Their tar SHA256 values are 1045c2728272f6f1644384b70296eefe860c845233c74ca366d439825752275b and 8e9add3875115a6d9a38e85ae38075c88c68fbbdda4a20470d4598f8cdfc10ea. These are local accepted capability pins, not project or release acceptance.

Actual exec wrappers recorded default Plotters then Mathscribe and reverse Mathscribe then Plotters for HTML at both pins and EPUB at 553. mdBook's logged executions had no arguments. Separate supports checks returned HTML success for both and EPUB failure for 46, success for 553. The stage script rejects the unsupported 46 paired EPUB before creating an output directory.

Complete intro and study HTML and EPUB main contents matched across orders. The native comparison book checked complete interval/key tables at precision 15 against full-domain figure values, identical MathML, and all three run identities at 100/95/90. Selected lower partials 17/18/19 have intervals 98.95459223036794/93.60301440152779/88.8006977325325. The repeated key is 22–23, MIDI 90/F♯6. Full domains contain 32 intervals and 33 keys, and the 14–24 viewport has 11 points per panel with interval 24 using partial 25. Precision 0/2/15 changes views and publication identity where applicable while preserving numeric coordinates. Both editions use one Plotters finalization of the combined raw EPUB.

### C4 · Real helper and controls

The exact OTH helper at a017dd1b2e970432c9309b746817e762814bcf3c has SHA256 38108c16bc818bbb7cfdc9a5324919ae0e57d9f3adf1d3e6f9e7ed3d9b0da100. Real invocation was logged after both plugins for paired EPUB and after Plotters for standalone EPUB. It walks sections while this host supplies items, so this is a pass-through result. Full HTML chapter/print contents and EPUB members, including PNG bytes, match with the helper on/off and in both orders. OPF comparison normalizes stock UUID, modified time, whitespace and unordered manifest entries. Literal include text and a separate active include control both survived as intended.

No-plugin source-free books were built with and without authors. EPUBCheck 5.4.0 on Java 21.0.8 reported zero errors for raw without authors and two errors with authors. Both finalized controls passed. The actual raw standalone and paired books had one and four errors respectively. Both final publications had zero errors and warnings. Re-finalizing the paired publication produced byte-identical output. No helper or sibling source was changed or vendored.

### C5 · Edits, inventories and reader limits

Separate installed builds changed data, equation, parameter, precision, theme and font. Frequency 18 moved only intervals 17/18 and preserved MIDI coordinates. The equation change updated MathML, values and run identity. The threshold changed selections with unchanged interval equation. Precision, theme and font preserved numeric points. Missing/invalid data, missing theme font, an unsupported glyph and an over-budget PNG each failed without a new linked chapter or EPUB. Fresh copies restored the original inputs. Raw row reversal preserved geometry and changed provenance. Generated ideal and successor plots contained 128 and 127 points, population showed match/no-match, and explicit geometry retained four vertices.

The resource crawler checked 7 standalone and 6 paired HTML pages, including index and print, with 225 and 131 local references. EPUB checks covered 17 and 7 manifest entries, 11 and 2 PNGs, internal links/fragments, image signatures/MIME, MathML properties and navigation. Root directly reran the delivery3 reader matrix. Its reported standalone and paired EPUB.js/MuPDF, HTML light/dark/mobile and A4 checks match the earlier outputs. The paired narrow MuPDF view can clip long sibling worked expressions and provenance, with full structural readings and Plotters values retained. Wider sibling tables can also clip. No voice or physical assistive technology testing is claimed. Root's QA roots are /private/tmp/mdbook-plotters-editions.HyvJejPc/d3f2mu, d3f2js, d3f2html, d3fp2mu, d3fp2js and d3fp2html, with preview-008ee23.log.

### C6 · Gates and boundaries

After source changes, cargo +1.95.0 fmt --all -- --check, strict clippy --offline --locked --all-targets --all-features -- -D warnings, test --offline --locked --all-features, test --offline --locked --no-default-features and doc --offline --locked --no-deps all passed. Each test configuration ran 62 tests. Later commits changed only guide text. Clean verified cargo package and standard offline install were repeated at the final pin. No dependency patches or sibling path dependencies were added.

The first focused identity test used incorrect logical fixture paths and failed. Correcting the test to the actual study paths produced the required exact oracle. A new root-independence test initially retained a wrong relative data path and was corrected. An initial sibling 46 EPUB trial failed as expected for its unsupported capability. An oversized local Arial Unicode font exceeded the font limit, so the independent font-edit replay used Arial. OPF comparison required normalization of nondeterministic metadata and manifest order. The verbatim font licence whitespace exception is recorded above.

The original 58 tests plus four new identity tests passed. Earlier Slice 01 reader and finalizer evidence remains relevant for unchanged rendering and finalization code. Root's final current-package observations are attributed separately. Independent CDC source and behavior acceptance and the fresh arc composition gate remain pending.

## Reproduction and inventory

Workspace for evidence is /private/tmp/mdbook-plotters-arc03/cc02-work. Source gates are in final-fmt.log, final-clippy.log, final-all.log, final-nodefault.log and final-doc.log. Final packaging/install are delivery3-package.log and delivery3-install.log. The original byte and mode comparisons are delivery3-before/after-sha.txt and delivery3-before/after-modes.txt. The three delivery3 example build logs are beside their staged books.

The scratch scripts compose.py, compare.py, native_compare.py, science.py, failures.py, other_controls.py, raw_controls.py, resources.py and archive_compare.py reproduce the independent consumer checks. Process traces are pair-46-*, pair-553-* and standalone-*.trace. Final script logs use delivery3- followed by the script name. The guide's copied edit script and shell loop ran in guide-replay with guide-replay.log. EPUBCheck logs are delivery3-epubcheck-* and the original helper archives remain at the pinned locations above. The full source package is pkg-target/package/mdbook-plotters-0.1.0.crate. Other scratch builds are supporting evidence, not publication artifacts.

Frozen delivery3 reader candidates

- delivery3-explanatory-figures/book/html/index.html
- delivery3-explanatory-figures/book/Scientific figures publication.epub
- delivery3-paired-figures/book/html/index.html
- delivery3-paired-figures/book/Paired figures publication.epub

Each book retains the raw EPUB under book/epub. The raw-scatter HTML is delivery3-raw-scatter/book/index.html.

## Bubble-up to the arc

1. The assigned source and packaged author workflow are implemented at 008ee23. Local proposed closure is supported by source, package and actual consumer checks. CDC acceptance remains pending.
2. The private-ID length boundary required the preserved clarification. The reader matrix supports standalone legibility and paired structural/numerical composition with the narrow sibling limitations above. No additional source architecture is proposed.
3. All six slice obligations have evidence for independent review. The fresh arc gate and project P3/P4/P8/P9 bubble-up remain with CDC and root. Project P5 and the operator decision remain separate. No push, merge, release, sibling mutation or external publication occurred.

Source/index ownership is returned to CDC after this report. Planning writes were limited to this assigned closing-report.md. No planning commit was made.

## Exact changed source paths

```text
README.md
docs/asset-lifecycle.md
docs/author-guide.md
examples/paired-figures/book.toml
examples/paired-figures/src/SUMMARY.md
examples/paired-figures/src/calculations/ATTRIBUTION.md
examples/paired-figures/src/calculations/LICENSE
examples/paired-figures/src/calculations/harmonics.toml
examples/paired-figures/src/data/ATTRIBUTION.md
examples/paired-figures/src/data/LICENSE
examples/paired-figures/src/data/c2.json
examples/paired-figures/src/intro.md
examples/paired-figures/src/study/README.md
examples/paired-figures/theme/fonts/LICENSE-LATIN-MODERN-MATH.txt
examples/paired-figures/theme/fonts/LICENSE-LPPL-1.3c.txt
examples/paired-figures/theme/fonts/LatinModernMath-Regular.otf
examples/paired-figures/theme/fonts/PROVENANCE.md
examples/paired-figures/theme/plots.toml
examples/paired-figures/theme/relocated.toml
scripts/stage-example.sh
src/computed.rs
src/lib.rs
tests/identity.rs
```

## Refinement 02 · Current proposed close

Current source is 4d97aca7b901029a36f9f04520ef45ac97da50c1 on feature/reproducible-publication. Source and index are clean. The only changes since 008ee23 are docs/author-guide.md and examples/paired-figures/src/calculations/ATTRIBUTION.md. The commit has adjacent Codex and Billo AI co-author trailers, verified with git interpret-trailers --parse. No planning commit was made. The earlier close and candidate pins above remain historical.

### Current intake and readback

Read cc-prompt-iteration02.md, the current slice plan, ledger, CDC verification, complete prior close report, iteration01 and the original prompt including its authority, implementation, checks and return spine. Read the entire current author guide and paired calculation attribution. The two production failure specimens and exact upstream commit/path were inspected. The planning pin was 19821aeac25a47a3a2a98fabc97b5c0d6fa0fbba. The source began clean at 008ee23. The source-cited D1–D5 readback was sent to CDC before these edits.

D1 creates a fresh author WORK independently of optional TOOL_WORK. D2 explicitly replaces any inherited CARGO_TARGET_DIR with a writable location under WORK for both offline installs. D3 anchors the paired fence in paired/src/study and the subsequent lessons in standalone/src/study, with book configuration and local resource locations. HTML and EPUB output descriptions are separate. D4 uses the real mathscribe,equation fence and typed result selector. D5 lists only the delivered harmonics.toml with the original source, digest, MIT licence and a runnable local git-show/checksum route.

The initial late/incomplete intake and the author-side private metadata tuple correction remain recorded above. This refinement required no Rust or scientific changes. CDC independently passed all 62 tests in both feature matrices, fmt, strict clippy and docs at 008ee23. Those results remain applicable because the current delta is limited to the two Markdown files.

### Focused evidence

The final clean cargo +1.95.0 package --offline --locked verified 84 files. The package .cargo_vcs_info.json records 4d97aca7b901029a36f9f04520ef45ac97da50c1 without a dirty flag. Package SHA256 is aca392ef8b2df886c6e2b95f75f478859e3d42422348088c75dc34e7a11d0f7d. The final package and all focused evidence are in /private/tmp/mdbook-plotters-arc03/cc02-ref02-final.2ScNOj.

The prior 486673a documentation candidate was superseded before ownership return when CDC noticed the parameter edit left the literal 90-cent caption unchanged. The final recipe changes both threshold overrides and that caption to 95 cents. The old specimen is retained under /private/tmp/mdbook-plotters-arc03/cc02-ref02.hVJm0r. No runtime or fixture changed.

From a fresh bash --noprofile --norc with WORK, ROOT and CARGO_TARGET_DIR removed, offline-guide.sh executed the exact offline install, sibling install and three stage-example commands extracted from the final guide. Preprovisioned mdBook and mdbook-epub 0.5.4 were on PATH. Both the Plotters package and an owned extraction of the accepted 5536654 Mathscribe archive had all files and directories made read-only. The guide created a new WORK and set its writable target before either install. Before/after byte and mode snapshots matched after installs, staging and later tests. Logs and snapshots are offline-guide.log, before.json, after.json and post-edit.json. The recorded author work root is in author-work.txt.

The prior WORK-unset expansion failed with exit 127. The prior actual cargo install --offline --locked --debug --path READONLY --root NEWPREFIX with CARGO_TARGET_DIR removed failed with exit 101 and permission denied creating a target entry. These logs are old-work.log and old-target.log in the superseded specimen. The actual prior equation:interval directive also failed through the real sibling with an unknown selector. The final independent unsupported-old build reproduced that failure in unsupported-old.log.

The exact nine displayed Plotters fences built through the installed executable in their paired or standalone chapter contexts. The explanatory body and corrected equation fence/typed value built through the real plugins. The exact guide edit script and shell loop passed all six edits. A separate assertion confirmed the new 95-cent caption and 95.00-cent reference, with no old caption. See lessons.log and edit-guide.log. The attribution shell recipe ran against the local Mathscribe source at d11eb10090bcd088b8a8013c26255ede0318c147 and verified SHA256 aeee4051d5e900c27a7d621877cb4b073186b9a533ed81f298c01731ab3da8b5. Its directory contains only harmonics.toml, LICENSE and ATTRIBUTION.md. All 13 package-local Markdown links passed. See attribution.log.

The frozen standalone and paired outputs were copied from the successful fresh guide run. Comparison against the previously reader-checked delivery3 candidates found all 129 standalone and 60 paired HTML files byte-identical. All EPUB members matched except OPF UUID, modified time and manifest order, which matched after normalization. The attribution change is in the packaged source and does not change rendered content. Both frozen EPUBs passed EPUBCheck 5.4.0 with zero errors and warnings. The existing root reader matrix at 008ee23 remains applicable to unchanged runtime and rendered content. No new GUI or physical assistive technology observations are claimed.

Frozen current candidates

- frozen-standalone/book/html/index.html
- frozen-standalone/book/Scientific figures publication.epub
- frozen-paired/book/html/index.html
- frozen-paired/book/Paired figures publication.epub

The raw EPUBs remain under each book/epub directory. The package is package-target/package/mdbook-plotters-0.1.0.crate. Focused scripts and logs are in the evidence directory above. Original package and sibling bytes and modes remained unchanged.

### C1–C6 disposition

- C1 retains the independently reproduced public/private identity, physical containment and 256-byte witness at 008ee23. The current diff cannot affect these results.
- C2 now passes the fresh offline entry, fully read-only installation, complete contextual lesson builds and correct edition descriptions. D1–D5 are addressed as detailed above.
- C3 retains real sibling orders and edition comparisons. The valid equation and typed result were freshly built, and the edited literal caption now agrees with the effective threshold.
- C4 retains real helper pass-through and source-free controls. The current guide does not change the helper or renderer.
- C5 retains the actual edit and inventory evidence, and the final executable edit loop and caption check passed. The narrow sibling equation/provenance limits remain as previously attributed.
- C6 has a fresh clean verified package, standard offline install and immutable original snapshots. Native gates were independently passed at 008ee23 and remain applicable to this documentation-only delta.

### Bubble-up

1. The complete author workflow and shared identity contract are implemented at 4d97aca. Proposed local closure awaits CDC acceptance.
2. The five guide/attribution defects and literal-caption witness were resolved within the existing scope. Reader qualifications and the preserved private tuple boundary remain unchanged.
3. All C1–C6 have current or explicitly retained evidence. CDC and root still own independent acceptance and fresh arc composition. Project P5 and the operator decision remain separate. No push, merge, release, external publication or sibling mutation occurred.

Source/index ownership is returned to CDC after this report. Planning mutation was limited to this closing-report.md.


## CDC closure follow-through

CDC independently accepted C1–C6 at4d97aca. The complete current package/guide/composition replay, retained pin-scoped gates and bubble-up are in [cdc-verification.md](cdc-verification.md). The [CDC retrospective](cdc-retrospective.md) records both doer and prompt-author mistakes and their resolution. No durable supporting artifacts were needed. Slice02 is closed locally, with separate fresh arc composition and project P5 still pending.
