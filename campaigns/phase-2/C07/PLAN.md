# C07 — Formal verification and proof infrastructure

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C01, C06 (selected exact lemmas); C03/C04 optional.

**Research character:** Foundation / high confidence.

**Proposed initial ceiling:** 90 CPU-min; 2 GiB RAM; 500 MiB generated output; toolchain download separately approved; first tranche 12 named theorem statements. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Pin Lean and mathlib (or core-only where appropriate) via an isolated Nix environment; inspect current formal/ and existing workflows before changing anything. Select a dependency graph of at most 12 statements: natural-number map conventions, absorption/zero-sink equivalence, affine composition with exact divisions, shortcut word congruences, inverse branches, dyadic stopping times, and killed-operator norm obstruction (elementary dyadic witness first; full spectrum only if library support is adequate). State all domains and map variants in theorem signatures. Avoid formalizing a false or underspecified historical claim. Do not attempt to formalize the entire conjecture or all of C05/C06 in the first tranche.

## Execution checkpoints (all pending)

- [ ] 1. Proof inventory with exact informal statements and provenance; identify library gaps and choose the 12-statement maximum.
- [ ] 2. Pin and build isolated Lean package; verify one base lemma and report dependency/setup consumption.
- [ ] 3. Formalize arithmetic prerequisites, then dyadic obstruction; use separate build-only CI and controlled proof checks.
- [ ] 4. Audit imports, theorem signatures and #print axioms; distinguish kernel-checked lemmas from unproved targets; retain failed proofs and dependencies.

## Acceptance

A reproducible pinned build and checked, assumption-audited core of at least the map/absorption, affine-composition and dyadic-witness statements, or a minimized blocking example with exact reason and partial checked results. Record which historical deductions are not formalized. No sorry, admit, custom axioms or tests masquerading as universal proofs in accepted theorem dependency chains. Classical axioms must be listed, not silently excluded.

## Stop / escalation criteria

Stop at the selected theorem inventory, budget, or genuine toolchain/proof blocker. Do not broaden into complex analysis, full spectral formalization or conjecture proofs unless separately approved. If mathlib download is not authorized, prefer core Lean where practical or stop before fetching.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
