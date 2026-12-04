# B0-17 — Proposed original research campaigns

Date: 2026-12-03 (local). Status: C01 and C02 complete at bounded scope; C03 complete at bounded scope; C04 complete at bounded scope; C05 complete at bounded scope; C06 complete at bounded scope. Original budgets retained. These plans are AI-assisted editorial proposals informed by the owner's historical research, not historical claims or demonstrations of novelty. See [synthesis](../archive/B0-16-historical-synthesis.md), [registry](../registry/approaches.md), and [research protocol](../docs/RESEARCH.md).

## Portfolio and recommended sequence

| ID | Campaign | Historical IDs | Dependencies |
|---|---|---|---|
| C01 | Exact arithmetic and admissible words | H001,H003,H004,H011,H015,H017 | None |
| C02 | Reproducible trajectory substrate | H016 | Map conventions from C01 |
| C03 | Grammar compression with exact arithmetic semantics | H005,H006,H017,H018,H019 | C01,C02 |
| C04 | Dyadic phase, statistics and stochastic models | H006,H007,H008,H012,H019 | C01,C02 |
| C05 | Analytic and complex extensions | H001,H002 | C01 map conventions |
| C06 | Operators, transforms and stopping times | H009,H010,H011,H013,H014 | C01; C02 only for numerical tests |

Recommended first authorization: C01+C02 as a bounded foundation, then C03 as the richest concrete historical thread. C05 and C06 can proceed independently once their map conventions are settled. The owner may choose another order or a subset. No campaign begins merely because bootstrap is complete.

## Shared execution contract (proposed)

- Standard unaccelerated positive-integer T, first hitting time of 1; other maps separately named and bridged. Finite caps must distinguish reached, censored and computational failure. No inference of divergence from a cap.
- Source read-only; reconstruct algorithms rather than execute legacy notebooks. Keep immutable provenance, exact definitions, failed claims, seeds, environment, finite ranges and code revisions.
- New executable work proposed in Rust with a reproducible Nix environment; Lean only for selected exact statements after a separate toolchain decision. CPU-only initial budgets below are proposals, not measured timings or already approved allocations. No GPU, large downloads or publication implied. Stop at the first of the stated resource ceilings. If necessary, use smaller ranges and report actual coverage.
- Each campaign has a plan, evidence log, result memo and explicit disposition (supported at stated scope, falsified, inconclusive, or blocked). Literature audit precedes novelty claims. A proof requires a valid universal argument, not a finite run. No automatic scope expansion.

## C01 — Exact arithmetic and admissible words

Question: Can the historical parity graph and affine compositions be reconstructed into an exact language of realizable finite trajectories, distinguishing genuine arithmetic constraints from abstract walks?

Work: specify standard, absorbing-at-1, zero-sink, accelerated and odd-only maps; state equivalence conditions. Derive chronological affine word composition and admissibility congruences for each selected convention. Examine inverse edges and cycle candidates, and clarify the eventual power-of-two target. Audit historical parity axioms. Test against direct integer stepping; do not infer global termination from finite admissibility.

Deliverables: definitions and lemma notes with proofs or explicit gaps; exact composition/admissibility test specification; counterexamples to rejected historical formulations; optional formalization proposal. Acceptance: map conventions and word encoding unambiguous; each claimed identity justified or withdrawn; finite cross-checks report exact bounds. Initial cap: enumerate words of length at most 16 and starts at most 10,000 for sanity checks; 30 CPU-minutes and 512 MiB working memory. Stop after the finite audit and unresolved obligations are documented; no exhaustive cycle search.

## C02 — Reproducible trajectory substrate

Question: Can the historical trajectory, caching and first-hit experiments be reproduced without ambiguous stopping conventions?

Work: build independent simple reference stepping and optimized exact-integer implementation; use arbitrary precision or checked overflow with explicit failure. Include first-hit-at-1, standard fixed-length iteration, parity word of executed steps, and separate historical terminal-symbol option. Cache only validated completed tails or retain explicit partial status. Compare implementations on contiguous and fixed seeded samples; document environment and performance. Rust/Nix implementation authorized within C02 initial budget.

Deliverables: reference/optimized tools, tests, reproducibility instructions, capped result schema. Acceptance: cross-implementation agreement on covered starts and map variants; edge cases 1,2,3,27, powers of two, cap and overflow behavior; deterministic seed and machine-readable run manifest. Initial cap: starts 1..100,000, at most 10,000 steps/start, aggregate 10 million steps, 30 CPU-minutes, 512 MiB working memory and 100 MiB output. Stop on mismatch with minimized failing case or after passing the bounded suite. No record-scale Collatz search.

## C03 — Grammar compression with exact arithmetic semantics

Question: Do the historical dictionaries capture transferable structure beyond memorization, and can arithmetic weights be replaced by exact affine semantics without changing the original historical record?

Work: recover the ordered dictionary in enough_grammars_for_now.wls (B0-05) and separately the alpha/beta/gamma and A/B variants (B0-04, B0-06). Preserve terminal-inclusive historical words and compare executed-step convention explicitly. Reproduce fixed-suffix tests, reporting short words and censored paths. Compare overlapping frequency vs disjoint savings; account for dictionary storage and expansion. Train only on designated starts and freeze before held-out starts. Use exact affine labels from C01 and check expansion and composition. Compare with simple run-length and fixed-window baselines.

Deliverables: historical dictionary registry, exact expansion tests, held-out compression and suffix report, counterexamples and candidate arithmetic lemmas. Acceptance: all included dictionaries round-trip or are marked unreconstructable with reasons; exact suffix test and baselines reproducible; report held-out performance even if no advantage. Initial cap: starts 1..10,000, train 1..2,000 and test 2,001..10,000; separately the recovered historical seeds if affordable; max 32 learned rules, window length 32 for new learning (historical fixed macros exempt); 5 million processed symbols, 60 CPU-minutes, 1 GiB RAM, 100 MiB output. Stop on exhausted budget or completed comparisons. Do not claim a grammar over terminating data proves universal termination.

## C04 — Dyadic phase, statistics and stochastic models

Question: Which historical logarithmic, motif and signal measures provide information beyond simple parity/valuation baselines, and where do stochastic surrogates fail?

Work: recover fractional log2 and displacement definitions (including unresolved historical quantities), distinguish phase from actual growth, verify precision near powers of two. Reconstruct grouped parity statistics, multiscale windows and entropy/wavelet examples. Define an explicit Markov or valuation surrogate as a new model, not as recovered historical detail. Use deterministic train/test partitions by starting integer, account for shared orbit tails and censoring, compare against baseline and report sensitivity. No probabilistic-to-universal implication without a theorem.

Deliverables: metric definitions, finite comparison tables and uncertainty limitations, negative results and candidate inequalities. Acceptance: exact or precision-audited phase comparisons, clearly specified surrogate and held-out metric, all incomplete runs reported. Initial cap: starts 1..100,000, max 10 million aggregate steps, 60 CPU-minutes, 1 GiB RAM, 100 MiB output. Stop after predefined comparisons; no open-ended model tuning.

## C05 — Analytic and complex extensions

Question: What does the historically correct interpolation preserve, and can any analytic property be connected rigorously to the integer dynamics?

Work: catalog correct, reversed and step selectors separately; verify integer agreement symbolically and with finite checks. For the correct historical cosine interpolation, study local derivatives and periodic points on specified domains, then identify a precise bridge obligation to positive integers. Preserve historical inverse calculations on reversed variants as separate objects. Numerical complex dynamics only as exploratory evidence; no global convergence asserted from plots.

Deliverables: map catalog, exact agreement proofs or counterexamples, local-dynamics notes, explicit bridge statement and known gaps. Acceptance: each included map classified, any claimed local result justified, at least one proposed bridge precisely stated and evaluated or marked open. Initial cap: symbolic iteration depth 3, numerical grid at most 128×128 and 100 iterations/point, 30 CPU-minutes, 512 MiB RAM. Stop after map audit and bounded bridge investigation; no exhaustive complex basin computation.

## C06 — Operators, transforms and stopping times

Question: Can the historical semigroup, Dirichlet/zeta, Mellin/Fourier and infinite-iteration ideas be made well-posed without assuming Collatz termination?

Work: reproduce exact one-step transform definitions and check parity-split Dirichlet identity and convergence domain; distinguish ordinary generating/Z transforms from composition. Define a candidate Koopman composition operator on bounded functions for the absorbing-at-1 map, and distinguish discrete semigroup from continuous embedding. Investigate a killed/absorbing formulation and precise pointwise versus uniform convergence claims; avoid circular assumptions. Define truncated stopping-time transforms and a nonnegative or extended-valued limit if justified. Historical zeta/topology and double-integral ideas lacking definitions remain explicit open obligations, not silently reconstructed as theorems. Classical and distributional transforms must be treated separately.

Deliverables: operator/domain and transform ledger, justified identities or counterexamples, convergence/bridge obligations, concise literature comparison before novelty assessment. Acceptance: no undefined products or unqualified exchange of limits; distinguish proved elementary facts from conjectural spectral/termination claims; at least one well-defined operator formulation and one transform diagnostic or documented obstruction. Initial cap: analytic derivations first; optional finite matrices up to dimension 256 with explicit boundary handling, 30 CPU-minutes, 512 MiB RAM. Stop at well-posedness audit and first bounded obstruction/bridge report. No claim of Hilbert-space spectral solution from a finite truncation.

## Authorization gate

Owner must name the campaign(s) or explicitly approve the recommended C01+C02 foundation. Any budget increases, new expensive experiments, GPU use, paper production or publication require additional direction where not covered by that authorization. A bare continuation before selection does not authorize original research. Once selected, persist activation and next task in STATUS and campaign plan before executing. Bootstrap acceptance is completion of the historical intake, synthesis and these proposals, not resolution of Collatz.

## Second-generation proposals

Original C01–C06 closed; see [phase-2 roadmap](phase-2/README.md) for separately proposed C07–C15. No execution authorization is implied.
