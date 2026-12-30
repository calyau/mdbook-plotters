# Slice 01 acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| E1 | HTML and EPUB renderer probes and real nested figure links work while other renderers/hosts fail quietly or contextually | Protocol tests and actual mdBook 0.5.4 multi-renderer book | correctness-grade | Arc 03 | open | | |
| E2 | EPUB uses bounded local PNG derived from the exact outlined SVG with declared scale and same scientific projection | Compare decoded dimensions/content, numerical JSON and variant/edit cases, reject excessive pixel budget before writes | correctness-grade | Arc 03 | open | | |
| E3 | EPUB has static readable alt/caption/units/results/full tables and portable MathML plus a structural equation text alternative | Inspect extracted XHTML, image-free reading order, no disclosure-only data, equality and fraction/successor alternatives | correctness-grade | Arc 03 | open | | |
| E4 | Asset ownership, determinism, edition separation, atomic installs and failure/no-stale contracts survive | Cross-edition repeat/root/scale tests and conflicts, symlinks, incomplete marker and invalid later figure | correctness-grade | Arc 03 | open | | |
| E5 | Explicit CLI finalizer preserves input and all unrelated archive members while fixing recognized metadata and adding actual MathML OPF properties | Valid/idempotent tests, malformed and unrelated duplicate rejection, new-output-only atomic install and mimetype checks | correctness-grade | Arc 03 | open | | |
| E6 | Shipped staged edition path works, final actual EPUB passes validator, HTML/EPUB first candidate delivered and source/package checks pass | Real build, stock raw control, raw/final EPUBCheck, reader handoff, all native gates and source docs | correctness-grade | Arc 03 | open | | |
