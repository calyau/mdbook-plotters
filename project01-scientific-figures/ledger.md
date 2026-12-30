# mdbook-plotters · Project 01

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| P1 | First usable book | Build the raw scatter example and compare all coordinates with JSON. | correctness-grade | Arc 01 | done | Reproduced [fresh Arc 01 verification](arc01-local-scatter/cdc-verification.md), source d1d0d90 | Closed locally. Project acceptance and integration remain separate. |
| P2 | Shared computed meanings | Run both threshold cases. Inspect pair at 24 and unchanged MIDI annotation. | serious | Arc 02 | open |  |  |
| P3 | Edition fidelity | Render offline HTML and EPUB, inspect artefacts, reader output, alternative text and local references. | correctness-grade | Arc 03 | open |  |  |
| P4 | Downstream composition | Build from packaged plugin alone and with its sibling. Replay the chapter from the guide and reconcile values. | correctness-grade | Project goal | open |  |  |
| P5 | Independent acceptance | Walk each arc closure and outstanding finding. Record independent reproduction and Duncan’s decision. | correctness-grade | Project close | open |  |  |
| P6 | Host and asset integrity | Build a nested chapter twice. Exercise literal fences, escaping, invalid paths, stale output, conflicting files and failure diagnostics. | correctness-grade | Arc 01 | done | Reproduced [fresh Arc 01 verification](arc01-local-scatter/cdc-verification.md), source d1d0d90 | Closed locally. Project acceptance and integration remain separate. |
| P7 | General coordinates and calculations | Reproduce inline, shared, generated and population examples. Check irregular pairs, explicit geometry, rounding, empty selections and one changed row. | correctness-grade | Arc 02 | open |  | [Exercise matrix](design.md#exercise-matrix) |
| P8 | Legibility and fidelity | Compare projected values, actual SVG marks and annotations. Check label placement, glyphs, non-colour cues, accessible text and equation against each run. | serious | Arc 02 | open |  | [Drawing and typography](design.md#drawing-and-typography) |
| P9 | Offline reproducibility | Install from package with registry dependencies, stage a clean independent book and verify edition inventories, local fonts, validator, reader and helper controls. | correctness-grade | Arc 03 | open |  | Record versions and compare an unmodified control. |
| P10 | Book-wide styles and precedence | Nested inheriting charts use book default-theme from a contained book-root theme file. Explicit figure theme wins, built-in fallback applies only when unset, missing explicit selections fail. Global style edits update inheritors without changing data or unchanged explicit alternatives. | serious | Duncan steering during Arc 01 | open | | Internal default boundary is Arc 01 A6. Public resolution and full matrix are Arc 02. No Arc 02 execution yet. |

P1–P5 retain the founding criteria. P6–P9 make the [v1.1 plan](project-plan.md) testable. P1 and P6 are independently reproduced and accepted locally. P2–P5 and P7–P10 retain their later or project gates. The [rehearsal](design.md#what-was-rehearsed) informs design only. P4 requires the real companion in both orders. P5 requires independent project reproduction and Duncan’s explicit acceptance.

