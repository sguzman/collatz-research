# C04 — Dyadic phase, statistics and stochastic models

Status: COMPLETE at bounded scope; [result](RESULT.md). Owner explicitly authorized original initial budget, 2026-12-04 local. C01–C03 complete; C05–C06 not authorized. [Scope](../PROPOSALS.md#c04--dyadic-phase-statistics-and-stochastic-models).

Limits: positive starts 1..100000, at most 10 million aggregate executed transitions including any surrogate draws/steps and repeated trajectories, 60 CPU-minutes, 1 GiB RAM, 100 MiB output. CPU only. Historical seeds outside allowed range recorded but not executed absent additional approval. No open-ended tuning.

- [x] C04-01: recover source metric definitions and map conventions, pin source anchors, resolve or document ambiguous displacement, entropy, wavelet and Markov definitions.
- [x] C04-02: derive exact dyadic bucket/phase checks, define precision-safe numerical metrics, new explicit parity/valuation surrogates, fixed train/test design with shared-tail and censoring diagnostics.
- [x] C04-03: implement bounded Rust runner with explicit transition ledger and tests, pinned Nix, gate expensive execution to one authorized run; inspect evidence and persist results.
- [x] C04-04: interpret statistical and arithmetic findings, sensitivity and negative results, candidate inequalities and closure.

Use Medium for routine intake/implementation; recommend High before difficult modeling, proof or architecture decisions if needed. Distinguish source statements from new definitions. No new experiment until protocol and accounting fixed; no C02/C03 comparison reruns. Prior C03 grammar-test CI consumes its budget if broad source tests rerun: prefer isolated campaign source and pinned standalone build or explicitly separate old test budget. Stop at acceptance or limits; report actual coverage and all incomplete runs. No universal termination inference from a finite distribution.
