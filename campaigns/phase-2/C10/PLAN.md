# C10 — Weighted operators and Lyapunov inequalities

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C06, C04; C08 useful.

**Research character:** Primary conjecture-facing / high-risk.

**Proposed initial ceiling:** 60 CPU-min; 1 GiB RAM; 50 MiB output; <=3 weight families, <=256-dimensional optional diagnostic, <=2M transitions. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Start from the full-disk obstruction for Q on unweighted ell-infinity(E) and the strong ell-one bridge. Define weighted sup norm ||f||_w=sup |f(n)|/w(n) with finite strictly positive w, and examine boundedness via sup_{T(n)>1} w(T(n))/w(n). Analyze w=n^alpha, log-type and one explicitly defined residue-dependent family (at most three). Before numerical fitting, use dyadic chains and arbitrarily long growing shortcut prefixes to test spectral-radius and contraction obstructions. Separate weighted forward mass spaces from weighted observable spaces and specify whether constants/point masses belong. An orbit-defined weight using unknown tau is circular unless independently bounded. Aim for an independently proved inequality on all states or a sharp no-go result.

## Execution checkpoints (all pending)

- [ ] 1. Define spaces, domains, embeddings, duals and exact norm/power expressions; audit necessary weight-ratio constraints.
- [ ] 2. Derive analytic obstruction or sufficient inequality for each family; distinguish one-step, block and state-dependent drift.
- [ ] 3. If useful, predeclare a small matrix or finite inequality diagnostic with separate hit/exit/censor states. Do not infer infinite spectra from it.
- [ ] 4. Translate any surviving bound to an explicit arithmetic claim; compare literature on weighted transfer and analytic-function operators.

## Acceptance

A precise operator/domain ledger for <=3 families, proof of each rejection or a verifiable sufficient condition with quantified missing premise. If a contraction is claimed, demonstrate independent global estimates and connection to individual termination; otherwise record obstruction. Optional finite diagnostic must label boundaries.

## Stop / escalation criteria

Stop after three families or budget. No weight hyperparameter sweep, no hidden assumption of Collatz, no inferential transfer from finite matrices. A negative result completes this phase.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
