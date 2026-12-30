# Arc 01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A1 | Raw scatter slice independently closed | Walk slice01 ledger, report and CDC review | correctness-grade | P1 | done | Reproduced [Slice 01 verification](slice01-raw-scatter/cdc-verification.md), 34b7edc | |
| A2 | Host integrity slice independently closed | Walk slice02 ledger, report and CDC review | correctness-grade | P6 | done | Reproduced [Slice 02 verification](slice02-host-integrity/cdc-verification.md), d1d0d90 | |
| A3 | Independent installed raw book composes correctly | Fresh package/install, nested host build, all 33 SVG marks and table versus JSON, single edit | correctness-grade | P1 | done | Reproduced [fresh composition verification](cdc-verification.md), d1d0d90 |  |
| A4 | Host/asset contract composes without source corruption | Repeat, malformed, literal, conflict, symlink, staged read-only and concurrent controls | correctness-grade | P6 | done | Reproduced [fresh composition verification](cdc-verification.md), d1d0d90 |  |
| A5 | Findings and next-arc obligations reconciled | Three bubble-up answers, retrospectives, project plan and ledger update, fresh arc verdict | serious | methodology | done | Reproduced [fresh composition verification](cdc-verification.md), d1d0d90 |  |
| A6 | Existing appearance has one internal style owner and complete style identity | Inspect drawing and asset identity, mutate internal style in focused tests without changing data | serious | Duncan style steering | done | Reproduced Slice 02 H5, d1d0d90 | Public theme resolution remains Arc 02 P10. |
