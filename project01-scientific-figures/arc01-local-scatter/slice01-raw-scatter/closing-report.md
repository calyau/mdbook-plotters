# Slice 01 · CC closing report

## Assignment and intake

Initial assignment `cc-prompt.md` and refinement `cc-prompt-iteration01.md`
(pass 1 of 5) under Duncan's local Arc 01 authority. CC used the assigned
OpenAI gpt-6-luna high context. Source began clean on
`feature/local-scatter` at `90e6077242e031fdf0917d2964eda8cb054107c0`;
planning began at `ca8b1df3aa9ea409d945e0e882c47db21cd65995`.

Reading attestation and extents

- Planning `AGENTS.md` 1–3, initial prompt 1–54, slice plan 1–15 and ledger
  1–9, arc plan 1–18 and ledger 1–9 were loaded in full. The current
  iteration prompt, updated slice plan and ledger were also loaded in full.
- Project plan 1–156 was loaded through Roadmap and Arc 01 authority.
  Design 1–129 was loaded, including Opening fixture, Markdown/files/ownership
  and The fence contract through From a fence to a series.
- Rust skill 1–611 was loaded. Required AP-01–AP-10 and EH-01–EH-06
  sections, project structure PS-01–PS-05 and the library/binary layout,
  and implementation-prompt-authoring Required reading and CC intake
  (305–406) were loaded in full. Some initial long guide output was
  truncated or limited to headings. The required ranges were recovered
  later. This is a sequencing defect in the preflight record.
- Registry Mathscribe 0.1.0 public reexports and data API constructor,
  ordered parser and row accessors, and mdbook-preprocessor 0.5.4 protocol
  and core book/config definitions were inspected. The public Mathscribe
  types are reexported at crate root.
- Upstream Mathscribe HEAD was `d11eb10090bcd088b8a8013c26255ede0318c147`.
  The complete structured projection of 33 partial/deviation pairs was
  inspected. Endpoints were (1, 0) and (33, -46.727056769855714).
  Reduced-ratio denominators were 1, 2, 4, 8, 16 and 32. The full
  deviation range was -48.68205763524344 to 45.03557246425059.
  Copied bytes match SHA-256
  `b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5`.
- The refinement readback preserved raw scatter scope and the visual
  requirements for major guides, larger labels, concise unique X ticks
  and a distinct zero line. Generic singleton and large neighbouring
  coordinates required plotting relative to a labelled offset.

## Contract readback

The chapter's original path determines input resolution and the rendered
path determines links. An exact top-level fence consumes strict TOML and
checked Mathscribe ordered JSON. The X field is a unique integer token.
All rows are validated before Plotters draws, including values outside
any future viewport. Splicing original offsets preserves unrelated
Markdown. A longer example fence remains literal. Only HTML 0.5.4 is
supported. A successful process returns a single Book after all figures
and destination conflicts have been checked and installed. Generated
files require explicit opt-in and matching ownership proof for reuse.
Later document, explicit geometry, EPUB and sibling composition remain
outside this slice.

## Implementation choices

The binary is a thin protocol wrapper around private request, Markdown,
figure and asset modules. Mathscribe supplies ordered rows and checked
numbers. The inspectable JSON contains the full points, bounds, labels,
logical source and digest. Plotters draws the SVG. The chapter contains
an accessible image, caption, download and full-precision table.

We chose byte-range splicing over Markdown reserialization, immutable
content-addressed files over overwriting a fixed filename, and an
ownership marker with byte digests over trusting a generated-looking
filename. The staged example opts into writes. File installation is
exclusive and atomic per file. An interrupted installation can leave
an incomplete reservation requiring inspection. Symlink checks assume
other processes do not replace directories during installation.
Concurrent runs can fail on a conflicting reservation. Stronger
concurrency and lifecycle coverage remains assigned to Slice 02.

## Proposed evidence by ledger row

| Row | Evidence | Qualification |
|---|---|---|
| S1 | Rust 1.95.0, mdbook 0.5.4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, `cargo doc --no-deps`, `cargo package --locked` all passed after commit. Package verified and installed with `cargo install --path target/package/mdbook-plotters-0.1.0 --locked --root /private/tmp/plotters-cc-install-final`. Quiet supports and malformed protocol subprocess tests passed. | 13 tests passed. Cargo warned about missing homepage/documentation/repository metadata. No publish invoked. |
| S2 | `tests/protocol.rs` compares all 33 source pairs, sorted projection, SVG circle coordinates against independent affine arithmetic and table values. Reversal preserves SVG bytes with a distinct identity. Single edit checks the changed pair and unchanged remainder. `tests/ticks.rs` checks singleton, irregular and large neighboring X labels. | Final packaged host output independently checked for 33 points, 33 circles and 33 table rows, with under 2 px quantization tolerance. |
| S3 | Markdown unit test covers top-level exact info, tildes, CRLF, longer wrapper, inline/indented and container/unclosed cases. Real nested README becomes study/index.html. Literal include appears as `{{#include value.txt}}` in final HTML. Escaping test covers HTML and directive text. | Full adversarial host cases remain Slice 02. |
| S4 | Tests cover opt-in, allowed book-local private data, absolute/URL/traversal and symlink rejection, oversized reads, unowned output, later invalid figure with no writes, repeat builds, and root-independent bytes. Real host repeat build succeeded. | Atomic per file, with documented interruption and directory-race assumptions. |
| S5 | Packaged install staged and built a nested book using the specified 0.5.4 host. Reader HTML has linked SVG/JSON, alt, caption, table and literal example. README documents installation, author syntax, font provisioning and limits. Fixture attribution and license are included. | Root reviewed the v2 visual refinement. Final v5 additionally formats extreme numeric ticks and preserves labelled offsets. |

Final source `209274dad006e6e9aad5b9613cb24bbe5c5016c3` on
`feature/local-scatter`, clean status. Git parsed both adjacent trailers
as Codex and Billo AI. The final installed-package output is

- SVG `/private/tmp/plotters-cc-verified-final/book/study/plotters-assets/scatter-ba47660eda14dcd17c640b61e707f538ce3faa96d0d81854fb8f8293298c8943.svg`
- HTML `/private/tmp/plotters-cc-verified-final/book/study/index.html`
- Matching JSON in the same asset directory with the SVG stem.

The final build and repeat used the installed binary on PATH. A separate
XML/JSON check verified coordinates, table values, links and literal text.
The initial compile found private-module imports and the first real host
build exposed a nested traversal order mismatch. Both were corrected.
An intermediate large-X tick test exposed duplicate labels, fixed by
plotting with a labelled offset. The first package attempt required
`--allow-dirty` before commit, and the first repeat build lacked PATH.
Both succeeded in the final clean run.

## Retrospective and bubble-up

1. Changed assumptions. mdBook's immutable chapter traversal and mutable
   traversal use different orders. Match rendered paths when splicing.
   Large nearby coordinates need relative plotting offsets to avoid
   duplicate ticks. Registry Mathscribe exposes its data types at the
   crate root.
2. Roadmap changes. No new arc or scope change is proposed. Slice 02
   retains concurrent and interrupted installation, adversarial host
   handling and broader source lifecycle verification.
3. Newly found obligations. Independently inspect the final SVG and
   numeric projection after packaging, and exercise pathless chapters,
   symlink replacement races and interrupted reservations in the
   existing integrity work. The current implementation assumes an
   isolated source tree during writes.

Source and planning ownership are explicitly returned to CDC. This
report is proposed-done pending independent acceptance. No planning
commit, push, merge, publication, main or sibling change was made.


## Iteration 02 · Preflight and readback

Source clean at 209274dad006e6e9aad5b9613cb24bbe5c5016c3 on
feature/local-scatter. Loaded iteration02, current slice plan, ledger,
CDC verification and prior closing report in full. Reloaded the original
binding behavior, concrete checks and ownership sections, and current
figure.rs, ticks.rs and protocol.rs. Prior domain reading remains recorded
above. CDC reproduced six different Y positions all labelled 1 for
1.00000001 and 1.00000002. The fixed decimal formatter loses scale.
Use magnitude relative to span for offsets, then precision based on the
displayed range. Keep original data and bounds unchanged. Inspect actual
SVG labels and positions for nearby positive, negative and tiny values,
constant/singleton, large X and C2. Correct the independent pixel oracle
to 798 by 443. The renderer identity is currently hard-coded in lib.rs;
a one-line version bump there is required to prevent reuse conflicts
when SVG bytes change. No other scope or ownership changes.

## Iteration 02 · Proposed correction and return

Source 34b7edc61889814a9e3655a9073e9401ba00858e on
feature/local-scatter, clean. Git parsed adjacent Codex and Billo AI
co-author trailers. The prior candidate 209274dad006e6e9aad5b9613cb24bbe5c5016c3
and its failed nearby-Y witness remain recorded above and in CDC verification.

The repair selects a Y offset by relative span at any magnitude, normalizes
extreme drawing ranges and formats residual ticks according to span.
Original points and bounds remain unchanged. The layout identity in lib.rs
was bumped to v6 because the renderer bytes changed. The first tiny-value
test produced only one tick. Normalizing the drawing range corrected it.
A test-edit command also failed before writing its changes; the corrected
command and all subsequent checks passed.

At the final revision, cargo fmt --check, clippy --all-targets --all-features
with -D warnings, cargo test --all-features (14 tests), cargo doc --no-deps
and cargo package --locked all passed offline. Package verification and
cargo install --path target/package/mdbook-plotters-0.1.0 --locked
--root /private/tmp/plotters-cc-iter02-install succeeded. The package
retains the nonblocking missing homepage/documentation/repository warning.
The installed binary built and rebuilt the sample with mdBook 0.5.4.

S1 retains the independently reproduced protocol and installation evidence
at 209274d. The current full gates and installed build also passed.
S2 retains the source/projection contract. The corrected test uses actual
x=123..921 and y=28..471 boundaries, with less than one pixel error for
all 33 C2 circles. The final installed output also passed an independent
XML/JSON check. S3 and S4 source behavior is unchanged from 209274d and
the prior independent CDC checks remain applicable. S5 now checks actual
SVG tick positions and distinct, finite, compact numeric labels for the
positive and negative witness, tiny values near a nonzero baseline,
ordinary values, constant/singleton values and large neighboring X.
The tests also compare tick labels with independently mapped positions.
The exact installed witness produced five labels 0, 2.32e-9, 4.64e-9,
6.96e-9 and 9.28e-9 with a labelled offset.

### Supporting-artifact inventory

No additional tracked supporting artifacts. Disposable evidence remains at

- C2 SVG /private/tmp/plotters-cc-iter02-book/book/study/plotters-assets/scatter-6ef112c12e512e02a9fde5faca5546f122cbd73ef5dee0be5052793e93b46a70.svg
- C2 HTML /private/tmp/plotters-cc-iter02-book/book/study/index.html
- Matching JSON alongside the C2 SVG.
- Witness SVG /private/tmp/plotters-cc-iter02-witness/book/study/plotters-assets/scatter-09959c0298a9f16bef4f7f5055340a67c1236e6b7a026c9a861d5059974e3d4a.svg
- Source fixture SHA-256 b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5.

### Canonical bubble-up

1. Did the slice deliver the arc's assigned capability at the stated
   revision? Proposed yes at 34b7edc61889814a9e3655a9073e9401ba00858e,
   pending independent CDC acceptance. The installed nested scatter,
   full precision table and readable numeric axes are demonstrated.
2. What unanticipated implementation facts matter for the arc? Fixed
   decimals erased narrow spans. Relative offsets and drawing-only
   scaling preserve the original values while allowing Plotters to
   select useful ticks. Renderer changes require an identity version bump.
3. Does any specified scope remain undelivered? No known Slice 01 scope
   remains after this correction. Slice 02 host integrity and later
   authorized composition checks remain open.

Source/index and closing-report ownership are explicitly returned to CDC.
No planning commit, push, merge, publication or sibling change was made.
