# C05 — Analytic and complex extensions

Status: ACTIVE. Owner explicitly authorized original proposed initial budget, 2026-12-04 local. C01–C04 complete; C06 proposed only. [Original scope](../PROPOSALS.md#c05--analytic-and-complex-extensions).

Limits: symbolic iteration depth <=3; numerical grid at most 128x128, <=100 iterations/point; 30 CPU-minutes; 512 MiB RAM. CPU only. At most one predeclared complex grid, not exhaustive basin computation. No legacy script execution, no prior campaign reruns. Stop at acceptance or budget. Record exact numerical ranges, finite precision, classification thresholds, ambiguous cases, and resource limits; no general convergence claim based on plots.

- [ ] C05-01: complete historical map catalog, classify correct/reversed/step/piecewise and malformed selectors, exact integer agreements/counterexamples, inverse provenance. Initial eight-source recovery in [01-map-catalog.md](01-map-catalog.md); remaining bounded source checks and finite checks pending.
- [ ] C05-02: local real/complex dynamics of correct F, exact derivative and periodic multiplier, investigate invariant neighborhoods and bridge to positive integer convergence; evaluate obstruction from other basins and nonunique interpolations. Justify all local results.
- [ ] C05-03: predeclare bounded numerical diagnostic (if useful), implement isolated Rust with pinned Nix build and one-shot gate, compare against exact local/integer controls; record uncertainty and cap. Skip grid only if reason documented and agreed scope already met; numerical plots exploratory only.
- [ ] C05-04: final classification and precise bridge obligation, evaluated or marked open, limitations and closure.

High reasoning recommended for C05-01/02 and conceptual design; Medium for routine implementation, then High for genuinely difficult bridge analysis if warranted. No C06 transform work or manuscripts authorized. Novelty requires literature review outside mere source reconstruction; no novelty claim in this campaign.
