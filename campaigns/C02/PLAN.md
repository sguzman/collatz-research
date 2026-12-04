# C02 — Reproducible trajectory substrate

Status: COMPLETE at bounded scope; [final result](RESULT.md). Owner authorization: explicit approval with proposed initial budgets, 2026-12-03 local. Scope and acceptance criteria: [C02 proposal](../PROPOSALS.md#c02--reproducible-trajectory-substrate).

Budget: starting integers 1..100,000, ≤10,000 steps per start, ≤10 million aggregate steps (including independent comparisons), cumulative ≤30 CPU-minutes, ≤512 MiB working memory, ≤100 MiB output. CPU only. Stop at first cap or mismatch and report actual coverage. No record-scale search, GPU, large downloads or automatic budget increase.

- [x] C02-01 (native and pinned Nix CI passed; both lockfiles persisted): Rust/Nix toolchain and precise result schema from C01 conventions; independent reference and optimized implementation design.
- [x] C02-02 (initial library/tests passed in native and Nix CI): implement exact checked stepping, first-hit/fixed-length modes, parity encoding and safe completed-tail cache; edge tests.
- [x] C02-03 (bounded comparison passed; see [evidence](03-comparison-result.md)): bounded deterministic comparison with contiguous and seeded samples; record environment, seed, ranges, caps, actual resource usage and failures.
- [x] C02-04: result memo and reproducibility instructions; stop at acceptance or documented blocker.

No paper, Lean or C03 activation implied.
