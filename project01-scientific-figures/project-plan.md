# Scientific figures in mdBook

**Project 01 · v1.11 · Accepted and closed · 30 December 2026**

| Field | Value |
|---|---|
| project | `project01-scientific-figures` |
| status | Duncan formally accepted Project 01 on 30 December 2026. All ten criteria are complete. See the [decision](closing-report.md#formal-acceptance) and [ledger](ledger.md). |
| depends-on | Mathscribe 0.1.0, Plotters, mdBook and mdbook-epub 0.5.4 and local rendering resources. Real sibling capability pins support paired HTML or both editions as documented in Arc03. |
| blocks | The illustrated Chapter 65 authoring workflow in Open Tone Harmony |
| related | calyau/mathscribe Project 01, calyau/mdbook-mathscribe Project 01, music-comp/mdbook-fermata, cnbb/open-tone-harmony |
| baseline | `calyau/mdbook-plotters` main `90e6077242e031fdf0917d2964eda8cb054107c0`. [Original sketch](https://github.com/calyau/mdbook-plotters/blob/275938967bae59df8ab0b7b6d86cdff56e4577cc/project01-scientific-figures/project-plan.md). |

## The figure that should sell the plugin

When do neighbouring harmonics of C2 first lie less than a semitone apart? When do two neighbours first round to the same piano key? An author should be able to ask both questions in one figure, move the cutoff, then zoom in without changing the answer.

Panel A plots the interval to the next harmonic at the **lower** partial number. Panel B plots the supplied MIDI number at **each** partial. At 100 cents the first pair in A is 17–18, measuring 98.95 cents. Edit one value to 90 and it becomes 19–20, measuring 88.80 cents. B still highlights 22–23 at F♯6, MIDI 90. Crossing an interval threshold and rounding to a key are different operations. Neither measures an auditory limit.

**Opening rehearsal.** A temporary Rust consumer compiled with the [published Mathscribe 0.1.0](https://crates.io/crates/mathscribe/0.1.0), Plotters, resvg and mdbook-preprocessor. It produced the two-panel study and ran again offline. A disposable book exercised SVG and PNG placement. [Design and rehearsal](design.md) separates what ran from what the plugin must still do. The independently accepted three arcs deliver the renderer, Markdown parser, host/asset lifecycle, explanatory figures and publication workflow. Actual installed HTML/EPUB and real sibling composition are accepted locally at the Arc03 boundary. Project P5 remains separate.

## Three author journeys

All three forms below are supported by the independently accepted implementation through Arc03. Each is a complete figure request for its example layout and has been replayed verbatim through an independent installed package. No Rust, shell command or arbitrary expression in a label. [Design](design.md#the-fence-contract) defines the options, defaults and errors.

### 1. Plot two supplied columns

```plotters
source = "data/c2.json"
records = "series"
type = "scatter"
x = "partial"
y = "deviation_cents"
```

This remains the five-line first lesson. The plugin places the 33 supplied observations at their actual coordinates. Authors need no formula, calculation file or sibling plugin. Add `caption`, `alt` and axis labels for the publication example.

### 2. Explain a local transformation

```plotters
type = "line"
y = "column:interval"
caption = "Distance to the next harmonic, in cents."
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

The inner text is a complete Mathscribe document. Moving those bytes into a file leaves the formula unchanged. Adjust the JSON reference if the file moves to another directory. A generated `[domain]` works through the same document route. The symbolic equation comes directly from the calculation. It can appear beside an ordinary figure without installing mdbook-mathscribe.

### 3. Share a calculation across panels and prose

Start with [the actual C2 calculation and data](https://github.com/calyau/mathscribe/tree/0.1.0/tests/fixtures/chapter65). Beside the chapter put `calculations/harmonics.toml` and `data/c2.json`. The TOML already contains `../data/c2.json`. The companion prose plugin can use the same file. The book supplies the `oth` theme shown in the [design](design.md#drawing-and-typography).

```plotters
calculation = "calculations/harmonics.toml"
theme = "oth"
layout = "vertical"
caption = "Adjacent intervals and nearest piano keys for the harmonics of C2."
alt = "Two aligned panels compare shrinking intervals with the first pair that shares a key."
precision = 2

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
[[panel.reference]]
parameter = "threshold"
label = "{param:threshold} cents"
[[panel.annotate]]
selection = "first-below"
label = "{first} to {next:partial} ({result:interval})"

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

The two panels share a horizontal scale. They have different valid domains. Authoring the same figure with `range = [20, 24]` keeps the first answer offscreen and the second visible. The interval at 24 still uses 25. Keep the full answer in the text alternative. The base example uses a single threshold. The rehearsal superimposed two runs to compare them. An overlay is a possible extension, outside the required grammar.

## Definition of done

A second author installs the packaged preprocessor, follows the shipped examples from an independent book and builds local HTML and EPUB after dependencies, tools and fonts are provisioned. All three author journeys work. Readers can find the plotted values, understand a selected result without colour or vision, and follow the same calculation in a sentence and a figure. A real edit changes exactly the dependent outputs. An unrelated dataset also works. No input is silently reinterpreted and a failed rebuild cannot masquerade as a fresh figure. Prove the standalone plugin and real sibling pairing separately.

## Roadmap

| Arc | Usable outcome | Entry and exit |
|---|---|---|
| **01 · A local scatter plot** | Installable Rust binary, nested HTML book, initial author guide and complete raw coordinate table. | Begin on a new source branch from checked main. Use Mathscribe’s ordered JSON API, Plotters SVG and the real mdBook subprocess. Demonstrate the minimal fence, reusable labelled axes, source containment, diagnostics, literal controls and an inspected offline page. Test the asset policy before adding more layouts. |
| **02 · Explanatory figures** | Inline and file-backed documents, finite generated series, aligned panels, automatic equations, threshold lines, named styles, point and pair annotations, explicit geometry and the HTML exercise book. | Build on Arc 01’s parser, host paths and asset handling. Reproduce the C2 edit, precision and clipping tests, the unrelated example and the numerical/visual checks in the [exercise matrix](design.md#exercise-matrix). Publish working examples as each option lands. |
| **03 · Reproducible publication** | Scalable HTML, local high-resolution EPUB PNG, reader alternatives, packaged demo, edition matrix and complete author guide. | Exercise independent installation, named fonts, light/dark and print, actual EPUB packaging and reader, OTH helper compatibility and both sibling orders. Resolve the edition issues in [the rehearsal](design.md#what-was-rehearsed). Keep any unverified pairing open. |

**First usable increment.** A nested `study/README.md` contains the raw scatter fence, a literal four-backtick teaching copy and prose. Build one SVG and a data view through `mdbook build`. Compare all 33 points with the original JSON. A second run after a one-field edit must change the corresponding point. The [opening fixture](design.md#opening-fixture) specifies the shell contract and failure controls.

## Decisions to confirm at opening

1. Target the tested mdBook 0.5.4 protocol first. The default 0.4.52 binary on this machine uses a different book structure. Keep dual-version support a separate choice.
2. Prefer native Mathscribe TOML inside `inline` and typed field/column references over the sketch’s abbreviated formula tables and free-form interpolation. Retain raw shorthand for ordinary scatter plots.
3. Use a reserved, explicitly configured generated directory in the sample’s staged source tree, with chapter-relative links. Decide whether direct author-tree builds may opt into those writes. Keep the real OTH tree untouched during development.
4. Keep real mdbook-mathscribe composition in P4. It is a dependency for final acceptance only. The two plugins can develop independently and test against the same fixtures without either requiring the other at runtime.

## Authority and history

The [ledger](ledger.md) preserves P1–P5 and adds concrete checks for the boundaries identified in this review. Duncan owns scope, integration, release and project acceptance. The default two-contributor workflow has Sofie as CDC preparing plans and independently reviewing CC’s proposed implementation, with Duncan relaying assignments. Once the design and first arc are agreed, open the arc plan, ledger and first slice under this planning worktree. Keep code, deliverable fixtures and user guides in source. Preserve issued prompts and record independent slice checks in `cdc-verification.md`. Require fresh arc composition and independent project reproduction plus Duncan’s decision. No implementation, release or change to a sibling is authorised by this plan.

## Version History

- v1.0 · 2026-12-29 · Initial vision from the OTH experiments, preserved at `2759389`.
- v1.1 · 2026-12-30 · Reconciled the three proposed fences with Mathscribe 0.1.0, the sibling plan and a real two-renderer trial. Replaced speculative core shorthand, distinguished coordinates from display ticks, defined the first increment and retained every founding acceptance obligation. The three arcs remain prospective.

## Arc 01 Autonomous Mode authority

Duncan requested “Fantastic!! :-D Okay, let's commit and push the planning branch, and then dive into Arc 01 in Autonomous Mode, same models and settings as mathscribe, all the way through without pausing unless we hit issues :-)”. The relay committed and pushed planning f26ce4a92897d7cfa360e89043982bc5102178f3. CDC verified clean source main 90e6077242e031fdf0917d2964eda8cb054107c0 and created feature/local-scatter. The authorized endpoint is LOCAL Arc 01 closure with source and planning commits, independent slice and fresh arc review, retrospectives and project bubble-up. No further push, merge, publication, main change, Arc 02 work or sibling changes are authorized.

The Two-Contributor Workflow uses direct Autonomous handoffs and Expedited Mode. CDC /root/cdc01 is OpenAI gpt-6.1-sol high. CC is a separate no-history OpenAI gpt-6-luna high context. A separate fresh no-history OpenAI gpt-6.1-sol high context owns arc composition review. These are the explicitly selected Mathscribe models and settings carried forward by Duncan. CDC owns planning/index. During each issued assignment CC exclusively owns source/index plus its named closing-report.md, and CDC suspends planning writes. Ownership returns explicitly. Fresh review owns only its arc verification record and temporary build outputs while CDC suspends planning writes.

Independent slice records use cdc-verification.md. Arc composition uses an attributed fresh cdc-verification.md. Preserve prompts and findings and the five-pass iteration limit. Every local commit has adjacent Codex <noreply@openai.com> and Billo AI <ai-engineering@billo.systems> co-author trailers in one paragraph, checked with Git's trailer parser. Local commands trigger no external pipeline. The existing source checkout has no pipeline configuration.

Opening decisions 1–4 are adopted within Arc 01. Target mdBook 0.5.4 only, reserve chapter-local assets, build the sample in disposable staging and require allow-source-writes = true for direct builds. Source reads are restricted to configured book source plus explicit book-local data-dirs. Arc 01 implements only raw scatter. Native documents, explicit geometry and sibling composition retain their later arc obligations. The supplied session AGENTS.md and planning/AGENTS.md apply.

- v1.2 · 2026-12-30 · Duncan authorized Arc 01 in Autonomous Mode. Recorded exact models, local endpoint, two slices, stable ownership and unchanged external gates.

## Book-wide styles decision

During Arc 01 Duncan said “one of the things we're going to want to do is style plots book-wide, so there should be some way of pulling in colour choices, themes, etc., from a base location”. Arc 01 preserves its existing default appearance but centralizes all resolved drawing defaults, including palette, typography, dimensions and stroke weights, in one internal style value and includes that value in asset identity. It exposes no public theme parsing yet.

Arc 02 will use book.toml [preprocessor.plotters] default-theme = "oth" to select a named style from book-root theme/plots.toml. A contained book-local theme-file override may relocate that file. A figure's explicit theme overrides the book selection. With neither selection, use the built-in fallback. Missing explicitly selected themes or files fail rather than silently falling back. Resolution never depends on the chapter directory. Global style edits must change all inheriting charts, leave an explicitly selected alternative unaffected when its resolved style is unchanged, and leave numerical data untouched. Record the exact precedence and exercise it across nested chapters before acceptance. This public work remains Arc 02 and is not started here.

- v1.3 · 2026-12-30 · Duncan's Arc 01 style steering adds a bounded internal default-style boundary now and explicit book-wide selection/precedence acceptance for Arc 02. Slice 01 independently delivered P1 at 34b7edc. No later-arc execution or external action is authorized.

## Arc 01 local outcome

The raw scatter binary, nested book, precise reader values, safe host/asset lifecycle and single internal default-style owner are accepted at d1d0d907200f74390d64b81d0e91014fc6ac0605 on feature/local-scatter. The [fresh independent composition record](arc01-local-scatter/cdc-verification.md) passes all six arc rows. P1 and P6 are done locally. Source/package gates pass with 22 tests, actual extracted-package installation and real mdBook 0.5.4 build/edit/serve. Root's actual offline WebKit checks cover desktop and phone reader layout. Both slices and the arc have complete retrospectives.

The three-arc roadmap remains intact. P10 records Duncan's book-wide public-theme intent for Arc 02, while only the internal style boundary was implemented here. Arc 02 is not opened. Main remains 90e6077242e031fdf0917d2964eda8cb054107c0. Integration, pushes, publication and Duncan's explicit project acceptance retain their own authority gates.

- v1.4 · 2026-12-30 · Arc 01 bubbled up complete local acceptance at d1d0d90 after fresh independent composition. P1/P6 closed, all findings and retrospectives reconciled. No new arc or resequencing is needed, and public themes/calculations/publication remain future work.

## Arc 02 Autonomous Mode authority

Duncan requested “Fantastic!! :-D Okay, let's merge to main and then push main and planning branches, and then let's dive into Arc 02 in Autonomous Mode, same models and settings as Arc 01, all the way through without pausing unless we hit issues :-)”. Root completed the authorized fast-forward and pushes, verifying source main d1d0d907200f74390d64b81d0e91014fc6ac0605 and clean planning 89405572068580e3d667711e9505da164b9992a8. This supersedes the earlier historical main/Arc 02 status only. CDC /root/cdc02 created feature/explanatory-figures from that main. The local Arc 02 endpoint includes source/planning commits, independent slice review, a fresh independent arc composition gate and retrospectives. No further push, merge, release, sibling edit or Arc 03 execution is authorized.

The exact Arc 01 assignments continue, CDC OpenAI gpt-6.1-sol high, CC OpenAI gpt-6-luna high fork_turns none, fresh arc reviewer OpenAI gpt-6.1-sol high fork_turns none. The [Arc 02 plan](arc02-explanatory-figures/arc-plan.md) records stable ownership, complete scope and three usable increments. P2/P7/P10 and the HTML share of P8 are retained without silent scope loss. P3/P4/P5/P9 and the publication/EPUB share of P8 remain later gates.

- v1.5 · 2026-12-30 · Opened Arc 02 after completed authorized Arc 01 integration and push. Retained original roadmap and exact selected models/settings, with local-only endpoint.


## Arc 02 local outcome

Native inline/shared calculations, generated series, aligned independent panels, automatic MathML, references, global named selections and complete pair results, explicit geometry and public book-root themes are accepted at 86db201c8dedf670dd8c0c7b634421659ae1e2f6 on feature/explanatory-figures. The [fresh independent composition record](arc02-explanatory-figures/cdc-verification.md) accepts all six arc rows after its own package/install and complete author/edit/style replay. All 49 tests, strict clippy, formatting, docs and verified packaging pass. All three exact author fences above work. The shipped scientific-figures book includes unrelated population and explicit geometry examples, named style inheritance and locally provisioned measured glyphs.

P2/P7/P10 are done locally. The HTML share of P8 is accepted with attributed actual WebKit desktop/phone checks, while P8 remains open for publication/edition work. P1/P6 retain Arc 01 acceptance. P3/P4/P5/P9, actual EPUB packaging/reader, light/dark/print, OTH helper compatibility, real sibling composition in both orders and Duncan's project acceptance retain their original later gates. The three-arc roadmap remains intact, no new arc or resequencing is needed and Arc 03 is not opened.

The authorized endpoint is clean local source/planning commits with complete independent verification and retrospectives. Protected main remains d1d0d907200f74390d64b81d0e91014fc6ac0605. No new push, merge, release, publication or sibling mutation followed the Arc 02 assignment.

- v1.6 · 2026-12-30 · Arc 02 closed locally after fresh independent composition. P2/P7/P10 and the assigned HTML share of P8 are reconciled, with all publication and project gates preserved.


## Arc 03 Autonomous Mode authority

Duncan requested “Fantastic!! :-D Okay, let's merge Arc 02 to main, push main and planning, and then dive into Arc 03 in Autonomous Mode, same models and settings as Arc 02, all the way through without pausing unless we hit issues :-)”. Root completed the authorized merge and pushes, with clean main 86db201c8dedf670dd8c0c7b634421659ae1e2f6 and planning 10c10e41b16512f3ef481e2416083318ae3407ea. This supersedes earlier historical main and unopened-Arc-03 status. CDC /root/cdc03 created feature/reproducible-publication. The [Arc 03 plan](arc03-reproducible-publication/arc-plan.md) records two usable increments, exact carried-forward OpenAI model/settings, direct ownership handoffs, independent slice and fresh composition gates and all publication obligations. Endpoint is LOCAL Arc 03 closure with commits, retrospectives and project bubble-up. No further push, merge, release, sibling mutation, main edit or project acceptance is authorized. P5 remains independent project reproduction and Duncan's explicit acceptance.

- v1.7 · 2026-12-30 · Opened Arc 03 after authorized Arc 02 integration and push. Retained all publication/edition, real sibling and helper obligations and the separate project gate.


## Arc03 local outcome and project readiness

The final publication increment is independently accepted at 4d97aca7b901029a36f9f04520ef45ac97da50c1 on feature/reproducible-publication. The [fresh Arc03 composition record](arc03-reproducible-publication/cdc-verification.md) passes A1–A5 and substantive A6 after current source gates, verified packaging and an actual independently installed composed consumer. CDC completed the recorded final A6 retrospective, ledger/bubble-up and clean planning close after that verdict. The shipped guide and local standalone/paired books cover all three author journeys, bounded high-resolution PNG, scalable outlined HTML, exact numeric/static alternatives, structural equations, complete local resources and one explicit narrow EPUB publication step. Native coverage is 62 tests in both feature matrices. The real pinned OTH helper and both supported sibling orders are checked. Root's actual EPUB.js/MuPDF/Chromium light/dark/mobile/grayscale-print observations are retained with exact provenance and reader-specific limits.

P3/P4/P8/P9 are done locally. P1/P2/P6/P7/P10 retain their earlier independent acceptance. All three roadmap arcs are locally complete and no additional arc or resequencing is required. The original project definition of done is not silently reduced. P5 still requires independent project-scale reproduction and Duncan's explicit decision. No project-closing verdict is inferred from the fresh arc gate. See the [project readiness retrospective](cdc-retrospective.md) and [Arc03 closing report](arc03-reproducible-publication/closing-report.md).

The private version+ID metadata contract preserves prior outside-src support, while public source-relative identities agree with the accepted sibling. Stable HTML pin 46a5f80 and separately accepted EPUB pin 5536654 are capability-specific, not interchangeable by their shared version. Combined validation/composition does not promise universal narrow-reader layout for the sibling's long native expressions, tables or provenance. Complete structural alternatives and Plotters full-value views remain available. mdBook's root-first chapter convention is documented for the nested raw-path alias boundary.

Source/main/planning boundaries remain explicit. Protected main is 86db201 after the earlier authorized integration. The Arc03 branch and planning records are clean local commits with required coauthors. No further push, merge, release, external publication or sibling mutation followed this assignment. The authorized Autonomous endpoint is complete and no next arc or project acceptance work is opened automatically.

- v1.8 · 2026-12-30 · Arc03 closed locally after separate fresh composition. Publication, composition, legibility and offline rows P3/P4/P8/P9 are reconciled, with full scope and P5/operator gates preserved. All required retrospectives are complete, including explicitly non-closing project readiness analysis.


## Final project acceptance review authority and preflight

Duncan requested “Fantastic!! :-D Okay, let's merge Arc 03 to main, push main and planning, and then tackle the final independent project acceptance review in Autonomous Mode, same models and settings as Arc 03 :-)”. Root completed the fast-forward and atomic push and confirmed clean source main `4d97aca7b901029a36f9f04520ef45ac97da50c1` and canonical orphan planning `8395532f79574ec6bd0670024d5e3ab99e69e494`. This supersedes the historical integration status above. All three arcs are integrated. The authorized endpoint is LOCAL project technical review, independent project verdict, records reconciliation, project closing/decision preparation, retrospective and clean local planning commits. Duncan's explicit project acceptance is outstanding: P5 remains open for that decision even if technical review passes. No further push, merge, release, external action, source repair or sibling mutation is authorized.

The Two-Contributor Workflow continues with Autonomous Mode and Expedited Mode. The exact carried-forward OpenAI role settings are CDC `/root/project_cdc` gpt-6.1-sol high; evidence-only CC clean-room author gpt-6-luna high, fresh no-history context; and a distinct fresh project reviewer gpt-6.1-sol high, no-history context. Selected models are available. The extra fresh review context supplies separation from the assembler and author replay at the project DoD boundary; it is not a third permanent CRC role. No delegation beyond these roles. The governing project plan, design, P1–P10 ledger, all three arc closure sets and outstanding findings remain binding. No criterion or reader limitation is weakened.

Source main and siblings remain read-only. No task source branch is created because no implementation is authorized. Any source finding must be reproduced and reported to root before an implementation decision. CDC owns planning and its index exclusively. CC owns only newly created `/private/tmp` scratch. The fresh reviewer owns its new scratch and later the sole project `cdc-verification.md` file under an explicit CDC handoff; CDC suspends all planning mutations for that handoff. Both contributors return exact commands, source/package pins, evidence paths, full row coverage, findings and retained limits. They never mutate source/index, sibling/index, remote or release state. Root separately owns reader/print QA in scratch and supplies attributed evidence; it does not mutate planning.

The durable evidence-only CC assignment is `cc-prompt.md`; fresh independent project assignment is `project-review-prompt.md`, both in the project root because this is the existing project acceptance gate, not a new implementation slice. Prompts are preserved after issue. The review artifact convention is the attributed project `cdc-verification.md`, assembled `closing-report.md` and existing `cdc-retrospective.md`. Local commits retain adjacent Codex and Billo AI coauthor trailers as prior arcs, checked with Git's parser.

Required live gates include fresh integrated-main format, strict clippy, all/no-default test matrices, docs, verified package, independent extracted-package offline installation and actual raw/standalone/paired books. Review must reconcile all three author journeys, unrelated data/geometry/generated cases, 100/90 cutoff and 24→25 semantics, host/assets/styles/failure controls, static alternatives and SVG/PNG/local reference inventories, current EPUBCheck, both supported actual sibling process orders, and OTH helper on/off. Use immutable accepted sibling pins `46a5f80` for HTML and `5536654` for both editions. Existing source tests/harnesses may be reused where suitable; original reader limits remain explicit. Root may supplement capability coverage with a newer immutable sibling but no new pin substitutes for the accepted pair. Tools are provisioned at `/Users/oubiwann/lab/music-comp/mdbook-fermata/.tools/bin`; EPUBCheck 5.4.0 is available at `/private/tmp/mdbook-plotters-editions.HyvJejPc/epubcheck-5.4.0/epubcheck.jar`. All fresh outputs and Cargo targets/install prefixes go in newly owned scratch. No shared target or cache mutation is claimed as isolation. Offline builds use the provisioned registry cache.

Author readiness: inspected the shipped guide, stage script, CLI, host reader markup/configuration, manifest and test boundaries. Actual installed binaries and book outputs are the acceptance substrate; Python numerical/archive/reference checks supplement them. The independent reviewer owns its own verdict and final evidence applicability judgments. Existing accepted child records are retained with exact revisions; project acceptance requires the integrated replay and does not follow from their count.

- v1.9 · 2026-12-30 · Duncan authorized final independent project acceptance after completed integration and push. Recorded read-only integrated main, exact model choices, non-overlapping evidence roles and local endpoint. P5 stays open for Duncan's explicit decision.


### Project review assignment follow-through

The initial evidence-only CC replay returned all three journeys, all six edits and clean baseline/revised EPUB validation. Its reading report disclosed combined truncation without complete recovery extents, so `cc-prompt-iteration01.md` requests bounded current required-reading reconciliation and truthful timing qualification only. Actual output evidence is retained; no source repair or routine rerun is inferred. The same role/model and scratch ownership continue. Fresh reviewer retains independent judgment and root's separate docs/screenshot worktree does not change the reviewed main `4d97aca` candidate.


## Final independent technical outcome and Duncan’s decision

Fresh reviewer `/root/project_cdc/project_review`, selected OpenAI gpt-6.1-sol high, passes the independent project technical gate at integrated main `4d97aca7b901029a36f9f04520ef45ac97da50c1`. The [attributed verification](cdc-verification.md) records fresh source gates, independent extracted-package installs, actual standalone/paired consumers, all 69 ledger rows, numerical/host/style/private/finalizer controls, both supported real companion orders, actual helper controls and precisely attributed current reader evidence. No source finding, waiver, dropped criterion or new arc is required. All nine implementation rows are reproduced and reconciled at project scale.

The [closing and decision report](closing-report.md) and [project retrospective follow-through](cdc-retrospective.md) are complete. P5’s technical reproduction is done, but **P5 remains open for Duncan’s explicit acceptance**. Duncan owns the next decision; no further technical or external action is inferred. Main remained read-only and unchanged; source/sibling/index and release mutations were not performed by the review roles. The independent verdict and issued prompts are preserved verbatim. The local endpoint is clean committed planning with the decision pending, not a declaration that Duncan has accepted the project.

- v1.10 · 2026-12-30 · Final independent review of the integrated three-arc result passes at 4d97aca. Reconciled all project technical rows, findings and required retrospectives; retained reader/lifecycle/capability limits and the open P5 Operator decision.


Post-review external authority: Duncan subsequently asked root to push the README for Marjorie. Root separately owns the documentation-only main fast-forward/push to `7d45486`. The technical gate remains at `4d97aca`, the independent record remains verbatim and planning stays local. This is not project acceptance or permission for any additional release action.

## Formal acceptance

Duncan accepted mdbook-plotters Project 01 on 30 December 2026. This supersedes the pending decision at v1.10. The independent review passed at `4d97aca`. The subsequent changes through `7d45486` added the README example and its screenshot. The [verification](cdc-verification.md) remains the original review record.

- v1.11 · 2026-12-30 · Recorded Duncan’s decision and closed P5. All three arcs, seven slices and ten project criteria are complete. First-release preparation follows as a separate activity.
