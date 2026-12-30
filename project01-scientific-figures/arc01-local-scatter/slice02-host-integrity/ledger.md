# Slice 02 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| H1 | Host parsing and diagnostics preserve literal boundaries | Exact Markdown bytes, final real-host include/literal controls, missing paths, incompatible protocol and duplicate rendered-path failure before writes | correctness-grade | P6 | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | |
| H2 | Asset lifecycle is bounded and safe across retries | Metadata-length/bounded reads, unowned/conflicting/partial files, duplicate figures, stale variants and simultaneous subprocesses with clean retry | correctness-grade | P6 | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | |
| H3 | Staged/private source behavior preserves intended boundaries | Read-only source staging, allowed ../data and private-data output inventory, invalid/symlink/non-file paths and no-write validation failures | correctness-grade | P6 | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | |
| H4 | Real build and serve rebuild use fresh correct outputs | Real 0.5.4 build/repeat/edit/serve watch, no stale references and stable settling, exact coordinate checks retained | correctness-grade | P1/P6 | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | |
| H5 | Existing appearance has one complete internal style value | Drawing consumes resolved default, effective style changes identity/appearance without numerical changes, package/book visual checks | serious | A6/P10 preparation | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | No public themes. |
| H6 | Reader and install guide expose usable portable outputs | Explicit full-size SVG/JSON/table, inventory and file-mode caveat, concise sample prose, verified package/install in independent book | serious | Root WebKit/inventory review | done | Reproduced [CDC verification](cdc-verification.md), d1d0d90 | |
