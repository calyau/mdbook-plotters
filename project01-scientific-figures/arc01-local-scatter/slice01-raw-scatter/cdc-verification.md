# Slice 01 CDC verification

CDC /root/cdc01, OpenAI gpt-6.1-sol high, independently reviewed CC source 209274dad006e6e9aad5b9613cb24bbe5c5016c3 from baseline 90e6077 under the Two-Contributor Workflow. The exact assignments are cc-prompt.md and iteration01. Both trailers parse correctly and source is clean. Initial verdict is return for refinement02, with S5 open.

## Reproduced evidence at 209274d

All changed source modules, tests, package manifest/lock source, script, guide and fixture provenance were inspected. cargo test --locked --offline --all-features passed 13 tests. fmt, clippy --all-targets --all-features -- -D warnings, doc --no-deps and cargo package --locked --offline passed. Package emitted a nonblocking missing repository/homepage/documentation metadata warning. Registry mathscribe 0.1.0 is pinned with the planned checksum. The verified extracted package was installed into /private/tmp/plotters-cdc-install with a separate prefix.

The packaged script built /private/tmp/plotters-cdc-slice01 through actual mdBook 0.5.4. Structured comparison of all 33 input pairs with JSON projection and final HTML table passed. Independently deriving 8 percent padded bounds passed. Every actual SVG circle agrees with affine arithmetic from actual Plotters bounds x=123..921 and y=28..471 with maximum errors 0.996 and 0.930 pixels. An actual edit of row 18 by +0.125 produced a new identity and changed exactly that projected pair and circle, preserving the old SVG bytes. SHA-256 of the unmodified pinned input is b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5.

Independent subprocess controls passed exact CRLF/unicode preservation outside replacements, raw HTML, longer literal fences, indented and inline code, unrelated info strings and explicit active missing-rendered-path failure. The earlier missing-path concern was fixed in the final 209274d source before review. The source suite independently reproduced bounded reads, opt-in, allowed book-local data, rejected traversal/absolute/symlink paths, invalid and duplicate fields/keys, empty input, later-figure failure without writes, ownership conflicts and root-independent identity. Root visually inspected the v2 rendered PNG and accepted the major-grid, tick and zero-baseline corrections. These establish S1–S4 and the C2 portion of S5 at the stated source.

## Finding F1 · S5 remains open

A real installed subprocess with Y values 1.00000001 and 1.00000002 produces six distinct Y tick positions each labelled '1'. The fixed five-decimal formatter loses the valid small span and the offset condition ignores ordinary-magnitude data. This is a confirmed readability defect within the existing contract. See iteration02 for exact witness path, repair and affected checks. No acceptance criterion is weakened. Source implementation and changed numerical rendering require fresh review after correction.

## Process observations

CC disclosed required-reading truncation recovered after some implementation. That preflight sequencing lapse cannot be retroactively repaired, but it is retained openly for the retrospective. CDC's original return wording used noncanonical bubble-up question labels. The correction requests the explicit assigned-capability, unanticipated-facts and silent-drop answers plus an artifact inventory. Required source/independent evidence is not replaced by intake attestation.

## Refinement02 acceptance at 34b7edc

Source 34b7edc61889814a9e3655a9073e9401ba00858e is clean and both co-author trailers parse. CDC read the full changed numerical code, identity bump and regression tests. Fresh cargo test --locked --offline --all-features passed 14 tests. Fresh fmt, clippy, doc and verified package gates passed. The extracted package was independently reinstalled into /private/tmp/plotters-cdc-install and its script built /private/tmp/plotters-cdc-slice01-final with mdBook 0.5.4. All 33 C2 projected pairs and final table rows agree with JSON. Every final SVG mark agrees within one pixel, maximum 0.996 pixels. The exact F1 witness now has distinct labels 0, 2.32e-9, 4.64e-9, 6.96e-9 and 9.28e-9, with the original offset explicitly labelled. Full-precision values remain unchanged. F1 is closed.

S1–S5 are done with reproduced evidence. Prior 209274d source/path/Markdown controls remain applicable because only rendering, rendering identity and affected tests changed. Source suite reran those controls as well. Root's independent WebKit dark-mode check at the earlier candidate confirmed no overflow at 1120 and 390 pixels, visible reader alternatives and 33 rows. The phone image becomes small, so Slice 02 will add an explicit full-size SVG link. That usability improvement is not a data-correctness waiver.

The CC addendum supplies the canonical three bubble-up answers and inventory. The assigned raw-scatter increment is delivered locally, not merged or published. Unanticipated traversal order and close-span formatting are reconciled. No raw-scatter obligation is silently dropped. Concurrent/interrupted asset handling and broader host composition remain the explicitly assigned Slice 02 work. No roadmap restructuring is needed. No durable supporting artifacts were created under this slice. Temporary verification books are identified above. Verdict is accepted locally.
