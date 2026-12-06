# C11 — Stopping-time Dirichlet series and survival estimates

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C06, C04; C10 optional.

**Research character:** Primary conjecture-facing / high-risk.

**Proposed initial ceiling:** 45 CPU-min; 1 GiB RAM; 100 MiB output; n<=100000, time cap<=1024, <=5M transitions, <=3 fixed real s values. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Study D(s,z)=sum n^(-s) z^tau(n), with z^infinity=0 inside the unit disk, and zeta-weighted survival S_s(m). Use the existing unconditional holomorphy and boundary-defect equivalence. Seek explicit coefficient bounds or functional equations from even predecessors and admissible odd predecessors; avoid assuming that every orbit terminates or that a boundary derivative exists. Separate all-integer finite tau, finite weighted mean and exponential survival (the latter is equivalent to uniform logarithmic stopping time). Examine analytic continuation only with proven domains, not symbolic extrapolation.

## Execution checkpoints (all pending)

- [ ] 1. Derive exact predecessor/functional identities and coefficient positivity; select s=1.5,2,3 for finite diagnostics if needed.
- [ ] 2. Prove lower bounds from dyadic families and independently justified upper bounds where available; check any proposed interchange of sums and limits.
- [ ] 3. Optional single finite run on n<=100000, recording exact reached/censored/overflow mass and rigorous truncation error bounds. Use interval/rational bounds where claiming certification.
- [ ] 4. State sufficient tail or boundary estimates as quantified obligations; compare prior stopping-time functional-equation literature.

## Acceptance

Well-defined transform identities with domains and explicit upper/lower error bounds; at least one nontrivial justified estimate or documented failure of a proposed bound. Distinguish finite evidence from actual limit H_s(1-)=1. Any numerical estimate is reported with unresolved start mass, not as a proof.

## Stop / escalation criteria

Stop after the specified three s values, one diagnostic or analytic acceptance. No claim of analytic continuation implying termination; no open-ended numerical extrapolation or unproved exponential bound.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.

## Proposed residual-first variant — 2026-12-06

See [RESIDUAL-PROPOSAL.md](RESIDUAL-PROPOSAL.md) for N002, start-index generating functions and a focused proposed scope under the existing C11 ceiling. This is not an activation or scope expansion of any completed campaign. Explicit named approval required; original plan preserved.

## Current status — 2026-12-06
Owner activated residual-first analytical scope only. [ACTIVATION.md](ACTIVATION.md) controls the current queue and resource constraints; original Dirichlet-series checkpoints above remain deferred. No optional numerical run authorized yet.

## Final disposition — 2026-12-06
Residual-first analytical scope complete and closed; [final result](RESULT.md). No further execution authorized. Original broader Dirichlet-series scope remains deferred.
