# C12 — Grammar learning and symbolic arithmetic

**Status: PROPOSED / PARKED.** Prepared 2026-12-04 from the completed first-generation reports. This is a planning document, not authorization to execute, and none of the new results are asserted as proved.

**Dependencies:** C03, C01, C02, C08.

**Research character:** Experimental / structural.

**Proposed initial ceiling:** 60 CPU-min; 1 GiB RAM; 100 MiB output; <=32 rules/model, <=5M symbols, <=3 learner variants. These are independent proposed ceilings, not allocations; build/setup and retries count, and no GPU is authorized.

## Question and approach

Repair C03's fixed-width greedy first-rule barrier without changing its historical results. Compare a variable-length prefix-code objective (including dictionary/framing cost), larger first motifs, and an arithmetic-aware macro learner. Exact affine labels and domain constraints accompany each macro. Freeze vocabulary and code before held-out evaluation. Evaluate compression and descent separately. Shared tails create leakage; include novel unique states or explicitly disjoint prefixes alongside disjoint starts.

## Execution checkpoints (all pending)

- [ ] 1. Predeclare corpus, caps, split, code framing, baseline and metric; use small new corpus or authorized existing aggregate data, not unapproved historical reruns.
- [ ] 2. Implement <=3 bounded learners and independent round-trip/affine/admissibility checks; verify costs on hand fixtures.
- [ ] 3. Single frozen train/test comparison against raw bits, run-length, fixed-window and C03 A/B where conventions match. Report shared-tail sensitivity, overhead and failure cases.
- [ ] 4. Extract at most two arithmetic candidates; verify on exact residues or leave quantified open obligations.

## Acceptance

Reproducible code format, trained dictionaries, independent round-trip and arithmetic checks, held-out bit counts including overhead, baseline comparisons and negative results. An improvement is not required. No arithmetic conclusion from compression alone.

## Stop / escalation criteria

Stop at rule/symbol cap or fixed comparison completion. No tuning against held-out data; no universal grammar of terminating words inferred from finite samples.

## Evidence and handoff

Use [phase-2 guidelines](../GUIDELINES.md) and the [base research protocol](../../../docs/RESEARCH.md). At activation record the exact source/result commits, chosen scope, budget, literature gate and initial task in STATUS and this plan. Maintain evidence ledger, proof notes, code and run manifest only as applicable; write RESULT.md with supported/falsified/inconclusive/blocked status and remaining obligations. No automatic follow-on work. High reasoning for conceptual design and proofs; Medium for routine implementation and verification.
