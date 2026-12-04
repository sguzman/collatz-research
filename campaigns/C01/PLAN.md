# C01 — Exact arithmetic and admissible words

Status: COMPLETE (bounded audit scope; see [result](RESULT.md)). Owner authorization: explicit approval of C01 and C02 with proposed initial budgets, 2026-12-03 local. Scope and acceptance criteria: [C01 proposal](../PROPOSALS.md#c01--exact-arithmetic-and-admissible-words).

Budget: word length ≤16; starting integers ≤10,000 for finite sanity checks; cumulative ≤30 CPU-minutes and ≤512 MiB working memory. No exhaustive cycle search. CPU only. Record actual ranges, runtime/memory measurement or limitations. No Lean toolchain or paper commissioned.

- [x] C01-01: standard/accelerated/odd-only/absorbing conventions and equivalences; exact affine word action and admissibility.
- [x] C01-02: inverse edges, cycle constraints, power-of-two target and historical parity-axiom audit.
- [x] C01-03: bounded independent integer-step checks; report failures or exact covered ranges.
- [x] C01-04: result memo, open obligations, handoff to C02.

Evidence labels: deductive notes (not machine checked), finite tests (only after execution), historical statements separately attributed. Stop after bounded audit; no proof of global termination assumed.
