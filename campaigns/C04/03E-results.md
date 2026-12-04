# C04-03E — Verified statistical experiment results

Completed successfully at source commit e9ab4072cb35a44499c28ef605bd7a72d10520e0, [run 47378918206](https://github.com/sguzman/collatz-research/actions/runs/47378918206), job 145201399472. Pinned rustc 1.95.0. All 34 result sections and C04_COMPLETE recovered; exit 0. [Complete aggregate output](results.json), including all strata, start-parity groups, full stopping histograms, model scores and ledger. Independent retrieval checks: unique expected sections, completion and exit, ledger sum, split sizes, histogram totals and step-weighted sums, grouping totals, parity edge and valuation counts, even phase invariance, observed-state bigrams and shared-state/context denominators. These checks are postprocessing of the existing results, not another orbit experiment.

## Primary and control results

| Metric | Train | Held-out |
|---|---:|---:|
| Requested/reached | 4000/4000 | 4000/4000 |
| Standard T executed steps | 425675 | 433448 |
| Mean first-hit steps | 106.41875 | 108.362 |
| Median | 92 | 102 |
| P90 | 179 | 176 |
| P99 | 239 | 239 |
| Odd executed edges | 141010 | 143860 |
| Mean odd valuation | 1.990391 | 1.985131 |
| Mean odd-only log2 increment | -0.399650 | -0.394053 |

No censored, overflow, invalid, budget-exhausted or other incomplete primary paths. This is a selected finite sample, not exhaustive verification of starts through 100000.

Exact shortcut control: all 4096 length-12 parity words occur once, all shorter prefix counts uniform. Odd residue valuation bins [64,32,16,8,4,2,1,1] match theory. Boundary audit: 382 fixtures, 80 naive floating bucket errors, 74 phases rounded to one, zero lost positive endpoint distances, 127 exact even-invariance checks. All 574253 primary even edges preserve exact phase; primary odd log identity maximum numerical error 3.33e-16.

## Model comparisons (lower log loss is better)

| Held-out scope | Baseline | Fitted | Denominator |
|---|---:|---:|---:|
| First-order even edges | 1 | 0.999965786 | 289588 |
| First-order novel even states | 1 | 1.000025309 | 16085 |
| Second-order even contexts (first-order fitted vs second-order fitted) | 0.999965435 | 0.999973785 | 287588 |
| Valuation, visit-weighted | 1.976317253 | 1.964028002 | 143860 |
| Valuation, novel odd states | 1.983421751 | 1.997242558 | 9048 |

394313/433448 held-out edge visits had a source state already present in training (90.9712%). Test unique states 50110, of which 24977 seen in training and 25133 novel. Novel second-order contexts 23897. Novel mean K=1.999115827; mean odd-only log2 drift -0.414128991. Models trained on original visits, not refitted for sensitivity. Brier scores show the same direction for these valuation comparisons. Per-start weighting also reverses the small first-order parity improvement. No inference of independent sampling or statistical significance.

## Signal diagnostic

Historical G97 convention: 119 fixed transitions, 120 distinct states, first zero at index119, one zero. State-value entropy ln(120)=4.787491743 nats (6.906890596 bits); parity entropy 0.948078244 bits. New zero-padded Haar diagnostic, 8 additional zeros, all integer-to-f64 casts exact; relative energy residual 7.03e-16. Historical Mathematica basis and coefficients remain unresolved. Full window counts and entropy, both parity conventions, stored in JSON; widths16/32 restricted in advance to first 40 starts per split, not directly comparable as estimates of asymptotic entropy rate.

## Budget

910329/10000000 transitions (9.10329%): fixtures 494, residue 49280, signal119, train425812, held-out434624. Primary sum 859123; remaining charged checks and controls 51206. Process user 0.14s, system 0.00s, wall 0.15s, peak RSS 7136 KiB. Full retrieved job log 111948 characters; ASCII numeric result records well below output ceiling. Setup/build CPU/RSS not separately metered; stdout pipe not subject to regular-file limit, actual output verified small. No reruns needed or authorized under the stop-at-predefined-comparisons rule. Next C04-04: interpret and close. No universal theorem, historical coefficient reproduction or independent statistical replication claimed.
