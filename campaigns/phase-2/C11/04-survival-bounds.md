# R04 — Survival bounds and weight dependence

2026-12-06. Deductive analytical investigation only, no numerical run or formal proof checker. Use standard uncompressed first-hit convention from R01–R03. Write tau(n) for first hit of 1 (infinity allowed), B_t(n)=1_{tau(n)>t}, G_t(r)=sum_{n>=1} B_t(n) r^n for 0<r<1.

## 1. Exponential geometric residual decay is equivalent to a uniform linear stopping-time bound

For a fixed r in (0,1), the following are equivalent:
(A) There exist C>0 and 0<rho<1 with G_t(r)<=C rho^t for every integer t>=0.
(B) There exist a>0 and b>=0 such that every positive integer has finite tau(n)<=a n+b.

A implies finite tau because an infinite orbit at n contributes r^n for every t. For tau(n)>=1 take t=tau(n)-1: r^n<=C rho^(tau(n)-1). Taking logs yields tau(n)<=1+(log C+n log(1/r))/log(1/rho). Enlarge the additive constant to nonnegative if necessary; tau(1)=0. Conversely if B holds, tau(n)>t implies n>(t-b)/a; for t>=b, summing the geometric tail gives G_t(r)<=r^(floor((t-b)/a)+1)/(1-r)<=r^((t-b)/a)/(1-r). Enlarge the multiplicative constant for the finitely many smaller t. Take rho=r^(1/a). This equivalence is an informal theorem, not an independently established bound on tau. C06 already proved the analogue for n^(-s) weights: exponential decay is equivalent to a uniform logarithmic stopping-time bound. Thus changing from power weights to geometric weights changes the strength of the desired rate. Mere termination implies G_t(r)→0 but the dominated convergence argument provides no rate.

More generally, for positive summable weights w(n), exponential survival implies tau(n)<=1+log(C/w(n))/log(1/rho) for every n with tau(n)>=1. Choosing weights using unknown tau is circular: if all tau finite one could set w(n)=2^(-n)rho^tau(n), obtaining survival <=rho^t, but the construction does not supply an independent proof of finiteness. Do not claim such weights are effectively available.

## 2. Monotone weights cannot give a universal one-step contraction

For positive summable nonincreasing weights w on n>=2, define norm of a finitely supported F as sum |a_n|w(n). The R03 predecessor operator L sends z^10 to z^20+z^3. Hence ||L z^10||/||z^10||=(w(20)+w(3))/w(10)>1. No such weight gives even nonexpansiveness on the entire polynomial cone. This covers geometric and polynomial weights. For w(n)=n^(-s), s>1, the exact operator norm on weighted ell-one is 2^(-s)+(10/3)^s: the two-predecessor column ratios are 2^(-s)+(3m/(m-1))^s, decreasing in m=10,16,...; one-predecessor ratio is 2^(-s). Positivity yields the upper bound by summing absolute column contributions, and z^10 attains equality. For geometric weights the operator is unbounded (R03). These are uniform whole-space obstructions, not impossibility of orbit-specific bounds or other nonmonotone weights.

## 3. Exact dyadic decomposition and arithmetic location of a possible first defect

For n>=1, write n=2^j m with m odd. For m>1, tau(2^j m)=j+tau(m), including infinity. Therefore B_t(2^j m)=1 if j>t, and B_(t-j)(m) if j<=t. The same identity holds for m=1 with tau(1)=0. At the limit, B_inf(2^j m)=B_inf(m). Let O_inf(z)=sum_{m odd>=3} B_inf(m)z^m. Then
G_inf(z)=sum_{j>=0} O_inf(z^(2^j)).
Absolute convergence follows by partitioning the absolutely convergent series over positive integers. Thus G_inf(z)-G_inf(z²)=O_inf(z); the conjecture is equivalent to O_inf(r)=0 for any real r in (0,1).

If a least failing integer m exists, m is odd and m>=3, since an even failure has smaller failing half. If m≡1 mod4 then (3m+1)/4<m for m>1 and is reached after three standard steps (odd step, two halvings). It would also fail, contradicting minimality. Hence the first nonzero residual coefficient, if any, lies at m≡3 mod4. This is an elementary descent restriction, not a proof all such classes descend. It cannot be imposed on all failing integers; only the least one is so constrained.

## 4. Unconditional finite-time bounds and remaining gap

The known dyadic first-hit times imply
r^(2^(t+1)) <= G_t(r) <= r²/(1-r) - sum_{j=1}^t r^(2^j).
The lower bound is a single unresolved start, the upper bound subtracts only confirmed dyadic hits. At t=0 the upper equals G_0. The upper does not tend to zero: for example r³ remains in it, though 3 actually hits at time 7. More generally H_t is exact from R02, and the tail beyond N is between 0 and r^(N+1)/(1-r). If a certificate independently establishes that all n<=N hit by t, then G_t(r)<=r^(N+1)/(1-r); if such certificates exist for unbounded N, Collatz follows. This condition requires the actual arithmetic coverage, not merely a finite-series approximation. The equivalent convergence of finite-prefix coverage provides no independent progress to unbounded N by itself.

No new noncircular upper bound tending to zero has been established. The rate equivalence, exact norm for polynomial weights and dyadic decomposition sharpen the target and rule out naive uniform contraction. All claims informal, no novelty claim; no numeric diagnostic necessary for bounded acceptance because R03 and R04 deliver precise obstructions. R05 final synthesis remains.
