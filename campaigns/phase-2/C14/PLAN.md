# C14 — Complex dynamics and lattice-specific obstructions

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C05, C01; C07 optional.

**Research character:** Speculative / high-risk.

**Proposed initial ceiling:** 60 CPU-min; 1 GiB RAM; 100 MiB output; <=2 grids of at most128x128, <=200 images/point, <=7M map evaluations. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Investigate F, not an unspecified interpolation. C05 already proves attraction of every hypothetical integer cycle and infinitely many noninteger fixed points, so universal positive-real convergence is false and attraction cannot exclude integer countercycles. Begin with critical point/critical value identities and real fixed-point localization/uniqueness in explicitly bounded intervals. Explore at most one analytic route connecting lattice points to a certified trapping domain; preserve nonuniqueness of interpolation as a control. Compare compressed and uncompressed literature only with explicit conversion. Numerical Julia-like images are exploratory; no claim of escaping from threshold crossing.

## Execution checkpoints (all pending)

- [ ] 1. Audit existing C05 proofs, prior literature and derivative bounds. Select one precise local or lattice-facing conjecture plus one negative control.
- [ ] 2. Derive certified local bounds or interval/complex enclosure tests; document failure if no uniform domain is obtained.
- [ ] 3. Optional predeclared two-grid maximum or bounded critical-root diagnostic, with conjugation, exact integer fixtures, error/censor labels and resource ledger. No reusing the old C05 one-shot gate.
- [ ] 4. Identify which conclusions hold for F only, which for alternative extensions and which genuinely transfer to integer trajectories.

## Acceptance

A justified local theorem or explicit obstruction, a precise lattice bridge statement and a reasoned assessment of its gap. Optional plots must distinguish numerical disk entry from certified orbit enclosure, threshold crossing from escape and unresolved points from counterexamples.

## Stop / escalation criteria

Stop at one chosen bridge route and declared diagnostic limits. No adaptive fractal exploration, exhaustive basin classification or integer convergence claims based on pictures.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
