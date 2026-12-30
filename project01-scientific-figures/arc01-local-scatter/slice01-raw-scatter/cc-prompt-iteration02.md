# Slice 01 · Iteration 02 · Distinct nearby Y ticks

Execute this focused refinement and return to CDC /root/cdc01. Predecessor is cc-prompt-iteration01.md. Source candidate is 209274dad006e6e9aad5b9613cb24bbe5c5016c3 on feature/local-scatter. This is refinement pass 2 of 5. Original scope, explicit models, local-only authority, commit trailers and source ownership remain binding. No push, merge, publication, main/sibling/later-arc change.

## Required reading

Required-full this prompt, current slice-plan.md, ledger.md, closing-report.md and cdc-verification.md. Required-section original prompt Binding behavior, Concrete checks and oracles and Ownership and return. Retain the already completed domain reading, but reload the numerical rendering code and applicable original constraints before editing. Record this intake and readback before the change, not afterwards. Source targets are src/figure.rs and tests/ticks.rs plus the slice's closing-report.md. No other source file needs mutation unless a concrete dependency requires it and is explained.

## Reproduced finding and repair

S1–S4 passed CDC's independent source gates and extracted-package nested-host checks. All 33 source, full-precision projection/table and SVG circles passed. A single row-18 edit changed exactly that projection and mark. CRLF/unicode byte preservation and literal controls passed. S5 remains open because generic Y tick labels are not reliably distinct.

The installed package processes a root array [{"x":1,"y":1.00000001},{"x":2,"y":1.00000002}] with the minimal scatter request. Final SVG /private/tmp/plotters-cdc-ticks-cs2j19er/src/plotters-assets/scatter-37830de6d5bf137f5b390f9518373281ab177f815a59547278dd886eb0117fad.svg has six different Y positions, all text '1'. src/figure.rs uses five fixed decimals for ordinary-magnitude Y, and only applies a Y offset above absolute magnitude one million. The rounding erases the scale of this valid small span.

Binding requirement is distinct adjacent numeric tick labels, a readable axis and unchanged full-precision data/geometry. Recommended repair is to choose a labelled plotting offset from the magnitude-to-span ratio regardless of absolute magnitude, with an axis formatter whose precision follows the displayed span. Apply the same numerical rule wherever relevant rather than adding a single-value special case. Plot the residual and label its offset, or use an equivalent compact scaling strategy. Fixed precision alone cannot meet the general contract. Keep finite/usable-domain validation and constant/singleton handling. Update the layout identity for a changed renderer.

Tests must inspect actual SVG tick text and position for this exact witness, the negative analogue, tiny values near a nonzero baseline, ordinary C2, constant/singleton values and existing large neighbouring X. Require each distinct labelled position to retain a distinct numeric label and no clipped/unreadably long labels. Verify source values and points are unchanged and recheck the C2 SVG coordinates against actual plot boundaries. The current test's expected 799x444 extent differs by one pixel from Plotters' numeric mapping. Use actual x=123..921 and y=28..471, giving 798x443, and require less than one pixel quantization error.

Run affected tests plus fmt, clippy, full test/doc and verified package gates. Reinstall extracted package and rebuild the sample. Retain prior CDC evidence only where the change demonstrably cannot affect it, keeping the prior source pin. Source commits require the same two adjacent co-author trailers. Commit only src/figure.rs, tests/ticks.rs and tests/protocol.rs if needed for the corrected projection oracle. Do not commit planning.

Append iteration-labelled evidence to closing-report.md preserving the original attempt and failures. Include explicit supporting-artifact inventory and the canonical bubble-up answers. Did the slice deliver the arc's assigned capability at the stated revision, what unanticipated implementation facts matter for the arc, and does any specified scope remain undelivered? Report actual final hash, check results, fresh SVG path and ownership return. No new approval gate is needed.
