# C11 — Residual-first analytical campaign: final result

Closed 2026-12-06 at the approved bounded analytical scope. R01–R05 complete. Collatz remains unresolved. No further authorized work.

## Synthesis

For the standard uncompressed Collatz map T and first hitting time tau of 1 (including infinity), let G_t(z)=sum_{n>=1} 1_{tau(n)>t} z^n, for |z|<1. Its limit exists locally uniformly by geometric domination. At any real 0<r<1, G_inf(r)=0 iff every positive integer reaches 1. This is a reformulation of termination, extending the full-support weighted survival viewpoint already developed in C06; not a proof of convergence to zero.

The killed predecessor operator L acts on monomials z^m, m>=2, by z^(2m) plus z^((m-1)/3) exactly when m≡4 mod6 and m>=10. G_t=L^t G_0 with G_0=z²/(1-z). The first-hit polynomials E_0=z, E_1=z², E_(j+1)=L E_j for j>=1 have disjoint 0/1 supports and degree 2^j. Consequently G_t=z/(1-z)-sum_{j=0}^t E_j. The bivariate time/start generating functions obey the boundary identity in R02. The omitted z^85 term of E_9 was corrected in R03 and the corrected layers rechecked at closure. For each m in E_8 (6,40,42,256), its admissible predecessor sets are respectively {12}, {80,13}, {84}, {512,85}; their union is exactly the corrected E_9.

## Claim audit

| Claim | Disposition | Evidence |
|---|---|---|
| Exact killed recurrence and root-of-unity filter | Supported by coefficient/predecessor derivation; analytic convergence on open disk | [R01](01-architecture.md), [R02](02-recurrence-audit.md) |
| Finite first-hit polynomials, disjoint support and degree 2^j | Supported; exact small hand controls, corrected j=9 | R02, [R03](03-closure-obstructions.md) |
| Bivariate boundary identity and geometric tail bound | Supported under stated disk domains | R01–R02 |
| Fixed finite-dimensional linear realization of all E_j or G_t | Ruled out by linear independence; not a general compression impossibility | R03 |
| Fixed residue-mass quotient for arbitrary nonnegative finitely supported input | Ruled out by explicit monomial pairs; variable modulus refinement sufficient | R03 |
| Bounded universal one-step operator in fixed geometric coefficient norm | Ruled out by monomial ratios diverging | R03 |
| Universal nonexpansiveness for positive nonincreasing summable weights | Ruled out by column m=10 | [R04](04-survival-bounds.md) |
| Polynomial weight n^(-s), s>1, operator norm 2^(-s)+(10/3)^s | Supported by maximum column ratio attained at m=10 | R04 |
| Exponential G_t(r) decay iff uniform linear stopping-time upper bound | Supported as equivalence, neither side established for all starts | R04 |
| Dyadic decomposition and least failure ≡3 mod4 | Supported; restriction only on least failure | R04 |
| Noncircular upper bound tending to zero | Not obtained | R04 |
| Novelty or proof of Collatz | Not established | All stages |

All supported mathematical statements are informal deductive arguments, not machine-checked results. Closure review checked domains, first-hit boundary, positivity, predecessor congruences, the corrected small table, highest-degree argument, residue counterexamples, column norm and both rate-equivalence directions. No new computational experiment or independent external mathematical review. Literature overlap with Berg–Meinardus and Neklyudov documented in R01–R02; full primary text comparison remains incomplete and no priority claim follows. Existing C01/C06 conclusions preserved.

## Acceptance and stopping

- [x] Exact transform identities with domains and explicit geometric truncation error.
- [x] Independently rederived recurrence and hand controls, including documented correction.
- [x] Precise obstructions to proposed closure/contraction methods and justified alternative-weight equivalences.
- [x] Explicit unresolved arithmetic obligation and final claim audit.
- [x] No optional diagnostic needed or authorized; no numeric run, Lean/toolchain install, GPU, manuscript, or publication. Reasoning/tooling resource use not separately metered.

The central open obligation is an independent bound G_t(r)→0, or equivalent coverage of arbitrarily long initial integer prefixes. Exponential decay is a stronger sufficient target; geometric weights require a linear stopping-time bound rather than the logarithmic bound associated with C06's power weights. Whole-space one-step contraction is excluded for monotone weights; restricted cones, nonmonotone weights and symbolic/nonlinear encodings are not excluded. These are possible future directions, not authorized tasks. Original C11 Dirichlet-series scope remains deferred; other phase-2 campaigns and N001 stay parked. Stop; do not chain campaigns automatically.
