# C09 — Cycle exclusion and exact Diophantine constraints

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C01, C08 certificate conventions; C07 optional.

**Research character:** Primary conjecture-facing.

**Proposed initial ceiling:** 45 CPU-min; 1 GiB RAM; 50 MiB output; shortcut period <=20, <=2^20 canonical-orientation word candidates, <=5M branch/word checks. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Separate exclusion of nontrivial cycles from boundedness. For a shortcut word w of length k with h odd steps derive n=b/(2^k-3^h) in a consistent affine normalization, requiring positivity, integrality and full parity admissibility. Canonicalize cyclic rotations and distinguish primitive cycles from repetitions. Derive divisibility and valuation restrictions; assess exact inequalities linking cycle minimum and odd count. A finite-period search cannot exclude arbitrary cycles. Compare with existing cycle bounds at activation rather than claim a record.

## Execution checkpoints (all pending)

- [ ] 1. Audit the cycle formula, primitive-period test and map-transfer weights.
- [ ] 2. Predeclare candidate enumeration by k, pruning and rotation rules; prove each pruning is sound.
- [ ] 3. One bounded exact scan with independent endpoint/admissibility verifier, known cycle fixture and intentionally invalid words.
- [ ] 4. Investigate up to two symbolic restrictions valid for arbitrary periods, reporting exact assumptions and what remains.

## Acceptance

Exact coverage ledger by length, sound-pruning proof, known cycle recovered, invalid candidates rejected and verified list of any remaining candidates. A bounded exclusion statement or explicit failure to complete coverage is acceptable; at least one general restriction or documented obstruction.

## Stop / escalation criteria

Stop at period20, candidate/operation cap or completed scan. No record search, arbitrary precision expansion beyond approved limits, or universal cycle exclusion. Literature comparison required before any novelty claim.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
