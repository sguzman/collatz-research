# R02 — Exact recurrence audit

2026-12-06. Standard uncompressed first-hit convention frozen in R01. Informal deductive audit, no Lean or experiment run.

Let L act on series with zero constant and linear terms by L(z^m)=z^(2m)+1_{m≡4 mod6,m>=10} z^((m-1)/3), m>=2. This is coefficient pullback by the killed map; even predecessors always exist, odd predecessors exist precisely for m=6k+4, k>=1. The omitted odd predecessor of 4 is 1, already absorbed. For |z|<1, the formula maps holomorphic series on the disk to holomorphic series there: at radius r, the odd sum is absolutely bounded by r^(-1/3) sum_m |a_m| (r^(1/3))^m. The even sum converges at r². The root-of-unity expression from R01 therefore holds and is removable at 0; its exponents are multiples of three. This proves continuity in the compact-open topology (including 0 by maximum modulus on smaller disks). G_t=L^t G_0.

## Hitting polynomial and exact hand controls

Define E_j(z)=sum_{tau(n)=j}z^n. E_0=z, E_1=z²; for j>=1, E_(j+1)=L E_j. Thus H_t=sum_{j=0}^t E_j and G_t=G_0-sum_{j=1}^t E_j. For j>=1, each E_j has leading monomial z^(2^j), since every predecessor is <=2m, with equality for even predecessor only. Exact first layers by predecessor arithmetic:

| j | newly hit starts | E_j |
|---|---|---|
| 0 | 1 | z |
| 1 | 2 | z² |
| 2 | 4 | z^4 |
| 3 | 8 | z^8 |
| 4 | 16 | z^16 |
| 5 | 5,32 | z^5+z^32 |
| 6 | 10,64 | z^10+z^64 |
| 7 | 3,20,21,128 | z³+z^20+z^21+z^128 |
| 8 | 6,40,42,256 | z^6+z^40+z^42+z^256 |
| 9 | 12,13,80,84,85,512 | z^12+z^13+z^80+z^84+z^85+z^512 |

Check first odd predecessor: 16→5 backward, 5→10 forward-backward predecessor, 10→3 and 64→21 backward. The odd predecessor of 4 would be 1 and is suppressed; the odd predecessor of 40 is 13. Forward examples: 5→16→8→4→2→1 (5 steps), 3→10→5→16→8→4→2→1 (7 steps), 13→40→20→10→5→16→8→4→2→1 (9 steps). Exact hand checks, not a computational census. Disjoint supports follow from first-hit time, so all polynomial coefficients are 0/1. H_t has degree 2^t. These facts establish R01's recurrence and complementary polynomial claims.

## Bivariate representation

For |z|<1 and |u|<1 set D(u,z)=sum_{j>=0} u^j E_j(z), B(u,z)=sum_{t>=0}u^t G_t(z). Since each n contributes to at most one E_j, absolute convergence and rearrangement follow from geometric bounds. D=z+u z²+u L(D-z), with L applied in z only. Also (1-u)B=z/(1-z)-D. For fixed real r in (0,1), lim_{u↑1}(1-u)B(u,r)=G_inf(r), by monotone convergence of D(u,r). This extends C06's time-variable boundary identity to an explicit start-index variable. No boundary vanishing established.

## Prior-work comparison

Neklyudov, arXiv:2106.11859, https://arxiv.org/abs/2106.11859, abstract accessed 2026-12-06: explicitly attributes reduced-map generating-function operator to Berg–Meinardus, gives dilation and third-root filter, and describes resolvent and stopping-time characteristic equation. Algebraically, its full operator sends monomial z^m to z^(2m) plus z^((2m-1)/3) if m≡2 mod3, as follows by summing the three roots. This corresponds to reduced odd map (3n+1)/2, not our uncompressed odd map 3n+1. For first-hit killing one must exclude predecessor 1 (m=2 in reduced, m=4 in uncompressed). The reduced operator therefore has a modulus-three filter; ours modulus-six and different exponent dilation. This is a convention adaptation, not an independent novelty claim. Secondary theorem index https://erdosproblems.ai/wiki/library/number_theory/neklyudov_2021_functional_analysis_collatz/corollary_4_14 identifies compact-open fixed-point equivalences; https://erdosproblems.ai/wiki/library/number_theory/neklyudov_2021_functional_analysis_collatz/theorem_4_9 identifies stopping-time equation. Full primary HTML attempt returned inaccessible; no full theorem proof or PDF inspected. Hardy-space assertions must not be transferred to bounded 0/1 series, which need not lie in H². No priority conclusion.

## Exit
R02 complete within analytical scope: exact recurrence checked by independent coefficient/predecessor derivation and ten hand layers, bivariate identity and source overlap documented. R03 next: finite closure and geometric norm obstruction. No numerical run or toolchain authorized.

Correction during R03: the j=9 row originally omitted the odd predecessor 85 of 256 (3·85+1=256, tau(256)=8). Corrected above; recurrence and other rows unchanged. Original R02 commit remains historical evidence.
