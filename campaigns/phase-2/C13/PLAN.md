# C13 — Statistical dynamics and dependence-controlled models

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C04, C02, C01.

**Research character:** Experimental / diagnostic.

**Proposed initial ceiling:** 60 CPU-min; 1 GiB RAM; 100 MiB output; <=100000 starts eligible, <=5M transitions, <=3 predeclared models. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Resolve the C04 sensitivity confound: novel-state filtering and visit-vs-unique weighting changed simultaneously. Design factorial comparison of shared/novel state strata and visit/unique weighting, with exact residue controls and censoring. Compare geometric valuation baseline with a fixed train-fitted distribution and one specified conditional alternative. Report per-start, per-state and per-visit estimands distinctly. Investigate whether the negative log-drift surrogate transfers to any provable finite-prefix descent bound, rather than assuming independence of deterministic trajectories.

## Execution checkpoints (all pending)

- [ ] 1. Predeclare sampling blocks, seed, first-hit cap, all four weighting/overlap cells, scoring rules and censor handling; choose at most three models.
- [ ] 2. Verify exact phase and residue fixtures without rerunning C04; implement new isolated analysis with bounded ledger.
- [ ] 3. Freeze models; one held-out evaluation, record cell denominators, unique/visit overlap, sensitivity and capped outcomes. Do not use naive iid p-values for overlapping tails.
- [ ] 4. State any rigorously supported finite arithmetic inequalities separately from empirical predictive effects; list missing universal bridge.

## Acceptance

Factorial table isolating the weighting/filtering contrasts where defined, exact denominators, uncertainty/dependence limitations and baseline comparisons. Report zero-size strata and incomplete samples. No model advantage required.

## Stop / escalation criteria

Stop after predeclared comparisons or ledger ceiling. No open-ended model zoo, repeated tuning, GPU, or probabilistic proof by heuristic negative drift.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
