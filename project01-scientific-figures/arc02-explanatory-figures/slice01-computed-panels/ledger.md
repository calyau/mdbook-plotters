# Slice 01 ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| C1 | Strict input modes and full computation | Exactly one source/inline/calculation, native schema, safe relative data, generated documents, contextual failures | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
| C2 | Independent domains and full precision | 32 interval and 33 key full domains, 11 each on 14–24, interval 24 uses 25, key 33 retained without interval 33, hidden invalid values rejected | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
| C3 | Single and aligned multi-panel rendering | scatter/line/line-points, same X rectangle, meaningful axis defaults, inclusive integer range/tick-step and correct bounds | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
| C4 | Explicit geometry | Separate unique integer order-by supports fractional/repeated X, shuffled input and vertical segment, finite coordinates | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
| C5 | Automatic MathML and reader data | Core equation linked to plotted column, native MathML adjacent to panel, complete precision JSON and labelled tables with range/domain/provenance | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
| C6 | Usable real HTML author journeys | Ship inline/shared/generated/geometry examples, actual nested mdBook 0.5.4 build, early two-panel candidate, raw regression and package gates | correctness-grade | P7/P8 | done | Reproduced [CDC verification](cdc-verification.md), adc7ea3 | |
