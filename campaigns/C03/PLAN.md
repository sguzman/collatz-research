# C03 — Grammar compression with exact arithmetic semantics

Status: COMPLETE at bounded scope; [result](RESULT.md). Owner explicitly authorized C03 with original proposed initial budget, 2026-12-03 local. C01+C02 complete; C04–C06 not authorized. [Original scope](../PROPOSALS.md#c03--grammar-compression-with-exact-arithmetic-semantics).

Budget: starts 1..10000, train 1..2000, held-out 2001..10000; historical seeds separately if affordable; at most 32 learned rules, window length ≤32 for new learning, historical fixed macros exempt; cumulative 5 million processed symbols, 60 CPU-minutes, 1 GiB RAM, 100 MiB output. CPU only. Stop on budget or completed comparisons; report actual coverage and omissions.

- [x] C03-01: recover exact historical ordered dictionaries, trajectory conventions and suffix-test provenance; identify unresolved Out references without guessing.
- [x] C03-02 (native and pinned Nix unit tests passed): implement reversible ordered replacements and exact affine labels, bounded work ledger, edge tests and simple baselines.
- [x] C03-03 (historical and learned experiments completed within bounded coverage): run historical dictionary/suffix checks on bounded corpus; freeze train-only learned dictionary and evaluate held-out starts if budget permits. Report actual nonoverlapping savings and dictionary storage.
- [x] C03-04: arithmetic interpretation, counterexamples, limitations and final result.

Operational rule: charge symbols examined by trajectory encoding, scans, replacement and expansion, including repeated passes; document counting precisely before execution. No free unbounded preprocessing. Prior C02 comparison cannot be rerun under its closed budget. Disable that workflow's experiment step before modifying source. Use pinned Nix/Rust and separate C03 execution gate; no automatic full research run on every push. Preserve exact source anchors, distinguish historical reproduction from new methods, and never infer universal termination from a corpus of terminating trajectories.
