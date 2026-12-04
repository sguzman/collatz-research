# B0-16 — Consolidated historical provenance and synthesis

Date: 2026-12-03. Editorial synthesis of B0-01 through B0-15 and the historical registry; not fresh experimental verification. The original source anchors remain in the batch reports and pinned manifest. No original research activated.

## Coverage

| Source | Pinned paths | Initial disposition |
|---|---:|---|
| collatz-junk | 27 | 25 research paths (21 scripts, 4 notebooks), README and LICENSE |
| MathematicaMathFun | 133 | 37 substantive/related, 6 duplicate pointers, 4 adjacent, 86 other/excluded/administrative |
| math-research | 6 | README screened; 2 administrative, 3 PDF artifacts uninspected |
| math-portfolio | 17 | 14 Markdown screened, 3 administrative |
| articles | 103 | 25 texts screened, 2 exact duplicates, 51 derivative/alternate artifacts uninspected, 25 administrative/empty |
| Total | 286 | Initial path dispositions, not 286 independent research ideas or full content audits |

Manifest: [sources.json](sources.json). All five pinned trees were nontruncated. Historical revisions, compressed notebook content, independent binary document review and private sources remain outside verified coverage. Some textual reviews are keyword-negative only; provenance dates and pre-AI attribution remain unverified per item. Preserve original source licenses; no legacy code imported or executed. Reports are the evidence trail, not proof certificates.

## Approach crosswalk

All 19 historical IDs retained; thematic clusters below are editorial and overlapping, not newly discovered methods. Evidence descriptions are based on the intake, not mathematical validation. B0-14 is cross-source context for H007; its actual historical source is the [collatz-junk README](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/README.md), as registered; no specific Markov experiment was recovered.

| ID | Topic | Recovered evidence | Report trail | Cluster | Unresolved discriminator |
|---|---|---|---|---|---|
| H001 | Composition and iteration | analytic and symbolic scripts; affine branch formulas | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-03](B0-03-collatz-junk-notebooks.md), [B0-04](B0-04-mathematica-collatz.md), [B0-06](B0-06-mathematica-transforms.md), [B0-08](B0-08-mathematica-iteration-scan.md), [B0-09](B0-09-mathematica-analysis-scan.md), [B0-10](B0-10-mathematica-general-scan.md), [B0-11](B0-11-mathematica-step-selector.md) | A,B | Recover map and chronological composition; distinguish C[f]=f∘f from ordinary powers. |
| H002 | Analytic parity selectors | correct, reversed, Heaviside and other trial selectors | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-03](B0-03-collatz-junk-notebooks.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-08](B0-08-mathematica-iteration-scan.md), [B0-09](B0-09-mathematica-analysis-scan.md), [B0-10](B0-10-mathematica-general-scan.md), [B0-11](B0-11-mathematica-step-selector.md), [B0-12](B0-12-mathematica-small-files.md) | B | Separate integer agreement from off-integer dynamics; no convergence transfer. |
| H003 | Graphs and inverse trees | parity graphs, congruence trials, inverse of reversed selector | [B0-03](B0-03-collatz-junk-notebooks.md), [B0-05](B0-05-mathematica-grammar.md), [B0-06](B0-06-mathematica-transforms.md), [B0-12](B0-12-mathematica-small-files.md) | A | Require arithmetic admissibility; graph walks alone are insufficient. |
| H004 | Number theory | local parity algebra and congruence trials | [B0-05](B0-05-mathematica-grammar.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md) | A | Reject false trial axioms; specify exact congruence claims. |
| H005 | Parity grammars | multiple dictionaries, motif rankings and fixed suffix searches | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-04](B0-04-mathematica-collatz.md), [B0-05](B0-05-mathematica-grammar.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-10](B0-10-mathematica-general-scan.md) | C | Distinguish expanded words, affine action, disjoint substitutions and dictionary cost. |
| H006 | Parity statistics | tallies, multiscale windows and grouped starts | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-05](B0-05-mathematica-grammar.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-12](B0-12-mathematica-small-files.md) | C,D | Fix sample and terminal conventions; avoid treating correlated windows as independent. |
| H007 | Markov hypotheses | idea-list evidence; no specific transition model recovered | [B0-14](B0-14-article-portfolio.md) | D | Define state, transition rule and test against deterministic trajectories. |
| H008 | Dyadic displacement | fractional log2 and bucket experiments | [B0-02](B0-02-collatz-junk.md), [B0-04](B0-04-mathematica-collatz.md), [B0-05](B0-05-mathematica-grammar.md), [B0-06](B0-06-mathematica-transforms.md) | D | Resolve displacement definition and rounding; distinguish phase from net growth. |
| H009 | Operator/semigroup theory | explicit agenda plus composition, Fourier, Dirichlet and generating transforms | [B0-04](B0-04-mathematica-collatz.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-10](B0-10-mathematica-general-scan.md), [B0-14](B0-14-article-portfolio.md) | E | Specify spaces and boundedness; transform of map values is not transform of iterates. |
| H010 | Orbit-length integral transform | primary idea list; stopping-time experiments are related, not the proposed transform | [B0-04](B0-04-mathematica-collatz.md), [B0-14](B0-14-article-portfolio.md) | E | Define integrand, extension, convergence without assuming universal termination. |
| H011 | Zero-absorbing variant | explicit G(0)=G(1)=0 and transform experiments | [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-14](B0-14-article-portfolio.md) | A,E | Separate G from absorbing-at-1 and ordinary cycle; verify equivalence of target property. |
| H012 | Random even iteration | primary idea list | [B0-14](B0-14-article-portfolio.md) | D | Specify randomness and prove any connection to deterministic Collatz. |
| H013 | Zeta/topology | primary idea list; explicit Dirichlet formulas related but not topology definition | [B0-07](B0-07-mathematica-hidden-sources.md), [B0-14](B0-14-article-portfolio.md) | E | Recover precise map/topology; no automatic identification with Dirichlet series. |
| H014 | Double integral/infinite iteration | idea list plus speculative composition/sums | [B0-04](B0-04-mathematica-collatz.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-14](B0-14-article-portfolio.md) | E | Define limits without circularly assuming convergence; check interchange hypotheses. |
| H015 | Power-of-two reduction | primary idea list | [B0-14](B0-14-article-portfolio.md) | A | Distinguish eventual hitting from one-step claim. |
| H016 | Trajectory generation/cache | recursive, fixed-length, first-hit and partial cache artifacts | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-03](B0-03-collatz-junk-notebooks.md), [B0-04](B0-04-mathematica-collatz.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-12](B0-12-mathematica-small-files.md) | F | Finite cap and explicit incomplete status; no inference from unevaluated recursion. |
| H017 | Automata/language limits | parity graphs, regex/suffix and equational trials | [B0-02](B0-02-collatz-junk.md), [B0-03](B0-03-collatz-junk-notebooks.md), [B0-05](B0-05-mathematica-grammar.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md) | A,C | Distinguish abstract words and realizable integer paths; excluded generic FSM source stays excluded. |
| H018 | Grammar vector encoding | hierarchical lexemes and ranking schemes; no established vector-space theorem | [B0-01](B0-01-collatz-junk.md), [B0-04](B0-04-mathematica-collatz.md), [B0-05](B0-05-mathematica-grammar.md) | C | Recover exact encoding and metric before stronger claims. |
| H019 | Orbit measures | weighted grammar, logarithmic phase, entropy and wavelet experiments | [B0-01](B0-01-collatz-junk.md), [B0-02](B0-02-collatz-junk.md), [B0-04](B0-04-mathematica-collatz.md), [B0-06](B0-06-mathematica-transforms.md), [B0-07](B0-07-mathematica-hidden-sources.md), [B0-10](B0-10-mathematica-general-scan.md) | C,D | Preserve affine offsets and signal convention; separate finite statistics from universal bounds. |

## Thematic synthesis and dependencies

- **A — Exact arithmetic and admissibility.** H001,H003,H004,H011,H015,H017. Common foundation: specify map variant, branch order, affine intercept and admissibility; distinguish abstract graph cycles from actual integer cycles. A is prerequisite for exact claims in C and for transferring B/E conclusions.
- **B — Analytic and complex iteration.** H001,H002. Correct historical cosine interpolation, reversed variants and Heaviside selector are separate objects. Integer agreement is the bridge to the conjecture; real/complex stability is not automatically sufficient.
- **C — Grammar and symbolic language.** H005,H006,H017,H018,H019. Recover independently named dictionaries; distinguish raw words, even-run lengths, compressed symbols and arithmetic action. Fixed-dictionary suffix transfer is a concrete historical candidate test, not a termination proof. Corpus selection may exclude nonterminating trajectories by construction.
- **D — Statistical and logarithmic dynamics.** H006,H007,H008,H012,H019. Separate dyadic phase, growth, entropy and probabilistic models. A random model is not the deterministic map; local motif frequencies alone cannot bound all orbits.
- **E — Operators and transforms.** H009,H010,H011,H013,H014. Distinguish composition operators, semigroups, transforms of one-step values and stopping-time objects. The historical zeta/topology idea has no precise topology recovered; a one-step Dirichlet identity does not settle iteration. Classical Mellin convergence and regularization require separate definitions.
- **F — Computational foundations.** H016. Reconstruct first-hit conventions, caps and cache semantics before any experimental C/D work; track exact arithmetic and incomplete orbits. F is enabling infrastructure, not a proof route.

Proposed dependency order for later consideration: A/F first where needed; C/D can share the verified trajectory substrate; B/E require explicitly stated domains and bridge lemmas. This is a planning suggestion only.

## Preserved pitfalls

1. Do not silently repair reversed analytic selectors or time-index parity recurrences.
2. Multiplicative slope products omit affine offsets; chronological order and actual admissibility matter.
3. Overlapping windows inflate nominal grammar savings; a long macro may merely memorize a corpus.
4. Terminal 1 in a parity word is not necessarily an executed odd step. An incomplete cached orbit is not a counterexample.
5. Transform products generally encode convolution, not functional iteration; distributional products may not exist.
6. Incorrect trial parity axioms cannot certify ordinary arithmetic.
7. Duplicate files or repeated idea statements do not constitute independent discoveries; secondary portfolio interpretation does not supply missing primary definitions.

## Handoff

B0-16 completes consolidated coverage and approach synthesis. B0-17 should draft bounded campaign proposals with scope, deliverables, dependencies, compute budgets, acceptance/stop criteria and explicit owner authorization gate. No experiments, formal proofs, papers or campaigns commissioned.
