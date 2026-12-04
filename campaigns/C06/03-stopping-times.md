# C06-03 — Stopping-time transforms and the boundary obstruction

Date: 2026-12-04 local. The following are elementary analytical derivations for the standard uncompressed map, using A, E, Q, L, and tau defined in [02-operators.md](02-operators.md). No finite-trajectory assumptions, computations or solver runs. These constructions are present-day precise alternatives to the underspecified H010/H014 proposals, not claimed recovered original historical definitions.

## Discounted hitting-time function

For complex |z|<1, let h_z(1)=1, h_z(n)=z^tau(n) if tau(n)<infinity and 0 otherwise (0^0=1). This is bounded. On E, h_z=z Q h_z+z b, where b(n)=1_{T(n)=1}=1_{n=2}. Indeed the first step either hits 1 or consumes one step before a new hitting time; an infinite hitting time stays infinite. The unique bounded solution on E is z(I-zQ)^(-1)b by the Neumann series. This solution is analytic in the sup norm on the open disk. Its coefficient at z^j, j>=1, is Q^(j-1)b, exactly the indicator of tau=j. For real 0<r<1, h_r increases pointwise to the indicator of finite tau, not assumed identically1. The boundary limit cannot be substituted into the Neumann series in operator norm.

## A summable, full-support start distribution

For real s>1 let p_s(n)=n^(-s)/zeta(s), including 1. Define

    H_s(z) = sum_n p_s(n) h_z(n),
    S_s(m) = sum_n p_s(n) 1_{tau(n)>m},
    B_s(z) = sum_{m>=0} z^m S_s(m).

The first and third series converge absolutely for |z|<1; S_s(m) is nonincreasing in [0,1]. Absolute Fubini is justified for B_s by sum_{m>=0}|z|^m sum_n p_s(n)<=1/(1-|z|). Summing each geometric survival series gives (1-z)B_s(z)=1-H_s(z) for |z|<1, also on infinite paths. H_s(z) has nonnegative coefficients equal to mass at each finite stopping time, so for real r up to1, monotone convergence gives

    H_s(1-) = sum_{tau(n)<infinity} p_s(n),
    lim_m S_s(m) = lim_{r up to1} (1-r)B_s(r)
                 = sum_{tau(n)=infinity} p_s(n).

Since each positive integer has strictly positive weight, the vanishing of this last number for even one real s>1 is exactly Collatz. This also follows from bounded convergence of the survival indicators. For complex s with Re(s)>1 use the unnormalized Dirichlet sum D(s,z)=sum n^(-s)h_z(n); locally uniform absolute convergence on Re(s)>1, |z|<1 gives joint holomorphy by Weierstrass. Boundary r up to1 has dominated convergence for each such complex s, but only positive real s gives the direct zero-defect criterion without cancellation.

A concrete quantitative detection bound: if the limiting defect is at least p_s(n0) because n0 fails, any certified upper bound strictly less than p_s(n0) excludes all failures at n<=n0. Finite accuracy alone cannot exclude arbitrarily large counterexamples; the tail mass tends to0 even under full termination. For powers of two tau(2^j)=j, so their unconditional contribution to H_s(r) is 1/[zeta(s)(1-r 2^(-s))], and the dyadic contribution to S_s(m) is 2^(-s(m+1))/[zeta(s)(1-2^(-s))]. Neither dyadic expression establishes the full boundary limit.

## Truncated stopping times and moment criterion

For integer cap M>=0, tau_M(n)=min(tau(n),M)=sum_{m=0}^{M-1}1_{tau(n)>m}. Define E_s(M)=sum_n p_s(n)tau_M(n). This is finite, at most M, and equals sum_{m=0}^{M-1}S_s(m) by finite summation. As M tends to infinity, monotone convergence gives

    lim_M E_s(M) = sum_n p_s(n)tau(n)
                 = sum_{m>=0} S_s(m) = lim_{r up to1} B_s(r)

in the extended nonnegative reals; Tonelli applies even if infinite. Finite limit for one s>1 suffices for Collatz, but the conjecture alone gives no summability estimate from this proof. In particular finite tau everywhere in an arbitrary deterministic system does not imply a finite weighted mean: choosing disjoint sufficiently long finite chains can produce infinite mean. No converse is asserted for this particular arithmetic map. If independently established tau(n)<=C log(n)+D, the moment is finite for every s>1 by convergence of the logarithmically weighted zeta series. Such a uniform logarithmic bound would be stronger than mere termination.

A useful equivalent stronger criterion: for fixed real s>1, exponential decay S_s(m)<=C rho^m (C finite positive, 0<rho<1) implies every tau(n) is finite and at most O(log n). For tau(n)>m, S_s(m)>=n^(-s)/zeta(s); set m=tau(n)-1 after proving finiteness and take logs. Conversely, if tau(n)<=a log n+d with a>0, then tau(n)>m implies n>exp((m-d)/a); summing the p-series tail via integral comparison gives S_s(m)=O(exp(-(s-1)m/a)) for large m. Thus exponential decay of a full-support weighted survival is equivalent to a uniform logarithmic bound (allow additive constants), not merely the conjecture. A weighted spectral gap that establishes this estimate would carry real extra arithmetic content. No such estimate obtained. For |z|<1, any direct computation that terminates at cap M has a bound on its unresolved discounted hitting terms: each unknown future hit contributes magnitude <=|z|^(M+1) times its start mass, if tau>M; an unknown infinite path contributes zero.

## Finite spatial and temporal cutoffs

For integer N>=2, consider the killed restriction on E_N={2,...,N}: rows n with T(n) in E_N map to that column; rows with T(n)=1 or T(n)>N are zero. This combines two distinct absorbing events unless separately labeled: true hit and exit from the artificial domain. For N=3, n=3 exits immediately to10, whereas its actual path later reaches1. A zero row therefore cannot certify a hit. If a finite restriction is nilpotent, every restricted path leaves E_N within some finite bound, through either event. Conversely, a directed cycle entirely in E_N gives a nonzero periodic subspace for the finite map. Nilpotence of all such restrictions would exclude nontrivial finite cycles but not unbounded nonterminating orbits. The infinite Q has norm1 and full closed disk spectrum irrespective of any finite-section eigenvalues.

For a finite rectangular computation of the hitting sum over n<=N with cap M, maintain confirmed hits, unresolved starts and optional separately tagged exits; never count an exit as a hit. With real 0<r<1, exact confirmed sum C is a lower bound, and C + r^(M+1) times unresolved in-range mass + tail mass sum_{n>N}p_s(n) is an upper bound if all unresolved in-range paths actually executed M steps. For early spatial exits replace r^(M+1) by r^(steps_executed+1) for that start (the exit state is >1); for overflow or failed transitions use only the last known completed step. The same inequality at r up to1 reduces to total unknown mass. Tail mass <=N^(1-s)/[(s-1)zeta(s)] by integral comparison. For E_s(M), omitted mass contributes at most M times tail mass. No unconditional finite-error bound for the untruncated expectation follows from these finite facts.

The optional dimension<=256 numerical matrix is deliberately omitted: exact infinite-dimensional obstruction and explicit finite boundary example answer the question without spending compute or implying a spectral transfer. No remaining analytic requirement depends on an experiment.

## Literature and scope

See [literature-crosscheck.md](literature-crosscheck.md). The transform bridge is closely related to existing stopping-time generating-function and resolvent work, with a different standard-map convention and positive full-support weight. The historical zeta/topology and continuous double-integral proposals remain unspecified. The sum and limits here replace neither with a claimed original definition. No proof of boundary equality, uniform logarithmic stopping time, all-integer stability or conjecture. No novelty or formal verification claimed.
