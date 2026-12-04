# C08 — Arithmetic descent and residue certificates

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C01, C02, C03, C04; C07 helpful not required.

**Research character:** Primary conjecture-facing.

**Proposed initial ceiling:** 60 CPU-min; 1 GiB RAM; 100 MiB output; <=2^16 shortcut residue classes, depth <=16, <=5M checked transitions. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Investigate exact affine descent certificates for the shortcut S and odd-only U, with transfer to T. For a word with slope a/d and offset b/d, use (d-a)n>b and every prefix congruence, not slope alone. Use a complete prefix tree of parity residues (including branches that do not descend), compress covered classes into a disjoint certificate and state thresholds/exceptions. Test an obstruction before attempting universal coverage: arbitrarily long all-odd shortcut words are admissible and grow, so a finite uniform horizon cannot cover all n by strict descent. A future universal proof would need a parameterized family or another unbounded argument. Separate verified finite coverage/density from all-integer coverage.

## Execution checkpoints (all pending)

- [ ] 1. Derive and check finite-horizon obstruction and exact residue-tree invariants; define certificate schema.
- [ ] 2. Predeclare depth schedule 4,8,12,16 and arithmetic threshold handling; count coverage by residue and retain uncovered leaves.
- [ ] 3. Independently check each certificate, finite exceptions and first-hit conventions using checked arithmetic. No repeated searches after one planned run.
- [ ] 4. Classify uncovered families algebraically; propose at most two parameterized candidates and either prove a bounded lemma or give explicit obstruction/counterexample.

## Acceptance

A machine-readable disjoint prefix certificate, independent checker, exact coverage fractions and unresolved classes, plus a proof of why a bounded horizon cannot be treated as a universal certificate. Candidate parameterized family is either rigorously justified at stated scope, falsified, or left as an explicit quantified obligation.

## Stop / escalation criteria

Stop at depth16/ledger/resource ceiling or completion. Do not increase modulus or depth to chase coverage. No universal descent claim from density, finite residue coverage at selected magnitudes or observed trajectories.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
