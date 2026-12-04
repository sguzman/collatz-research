# C06-02 — Bounded operators: convergence bridge and full-disk obstruction

Definitions and proofs, 2026-12-04. Work with complex Banach spaces. Let N={1,2,...}, E={2,3,...}, A(1)=1, A(n)=T(n) otherwise, and tau(n)=inf{k>=0:A^k(n)=1} in N_0 union {infinity}. In particular tau(1)=0 and tau(2^j)=j. No assumption of finite tau.

## 1. Koopman operator and absorbing projection

On X=ell^infinity(N), Kf=f composed with A, P f=f(1)*1. K and P bounded norm1; P^2=P and KP=PK=P. K^m f=f composed with A^m. Since every n>=1 has preimage 2n, K is an isometry. It is not onto: Kf(1)=Kf(2) always.

Collatz is equivalent to pointwise convergence K^m f(n)->Pf(n) for every n and f in X. Forward direction: eventually A^m(n)=1. Reverse: use f=1_E, for which K^m f(n)=1_{tau(n)>m}, a decreasing sequence of zeros/ones. Pointwise convergence for all bounded f implies weak-* convergence against ell^1 by dominated convergence. Conversely weak-* convergence implies pointwise via coordinate masses. None of this asserts norm convergence.

For f=1_E and n=2^(m+1), K^m f(n)=1. Hence ||K^m f-Pf||_infty=1 for every m, unconditionally. In fact ||K^m-P||=2: upper bound triangle inequality, lower bound f(1)=-1 and f(n)=1 for n>1 with same starting power. There is no strong operator convergence to P on ell^infinity, much less norm convergence, even if Collatz holds. This is not a disproof of Collatz.

## 2. Killed composition operator

On Y=ell^infinity(E), extend f by zero at1 and define Q f(n)=f(T(n)) if T(n)>1, zero otherwise. Q^m f(n)=1_{tau(n)>m} f(A^m(n)) with the zero-extension convention, including m=0. Q is a contraction and isometry, since for any y in E the even predecessor 2y in E maps to y. Q^m norm=1 for every m; Q is not onto since (Qf)(2)=0. Collatz equivalent to Q^m 1 pointwise tending to0, not to strong convergence in Y.

### Spectrum: exact closed unit disk, unconditional

Let delta_j denote evaluation at 2^(j+1) for j>=0, a bounded complex-linear functional on Y. Then Q' delta_0=0 and Q' delta_j=delta_{j-1} for j>=1. For each complex lambda with |lambda|<1, define phi_lambda=sum_{j>=0} lambda^j delta_j. This converges in the dual norm by the geometric bound and is nonzero (evaluation on the indicator of 2 equals1). Direct index shift yields Q' phi_lambda=lambda phi_lambda. Thus phi_lambda annihilates range(Q-lambda I), which is not onto. Consequently every |lambda|<1 lies in sigma(Q). Spectrum closed implies entire closed disk included, and ||Q||=1 with Neumann-series resolvent outside the disk gives reverse inclusion. Therefore sigma(Q)={lambda:|lambda|<=1}, spectral radius1, unconditionally. The mechanism is just the infinite chain of powers of2; neither counterexample cycles nor divergent integer orbits are required. No spectral gap of this killed operator can prove the conjecture.

In particular 1 is in spectrum. The map X -> C direct-sum Y, f -> (f(1), f|_E-f(1)), is bounded invertible, and conjugates K to diag(1,Q). Thus K also has the full closed unit disk spectrum. Isolation of eigenvalue1 is impossible in this natural space. These are exact infinite-dimensional statements, not finite-matrix extrapolation.

## 3. Resolvents and time embedding

For complex |z|<1, R(z)=(I-zQ)^(-1)=sum_{m>=0} z^m Q^m in operator norm; norm <=1/(1-|z|). For real 0<=r<1, R(r)1 at n equals sum_{m<tau(n)}r^m, i.e. (1-r^tau)/(1-r) for finite tau and 1/(1-r) otherwise. Monotone limit as r rises to1 equals tau in extended nonnegative reals. Supremum over n is 1/(1-r) because powers of2 have arbitrarily large tau. Hence ||R(r)||=1/(1-r), exact even if Collatz true. Pointwise normalized (1-r)R(r)1 tends to 1_{tau=infinity}; its norm is always1. A norm resolvent bound cannot remove the obstruction.

K^m and Q^m are discrete semigroups. Neither has a uniformly continuous continuous-time embedding on the same Banach space with time-one equal to that operator: a uniformly continuous semigroup has bounded generator B and exp(B) is invertible, but K and Q not onto. This does not establish nonexistence of every strongly continuous embedding with unbounded generator; that broader question is parked.

## 4. A different topology has the correct convergence notion

Define forward killed mass operator L on ell^1(E) by (La)(y)=sum_{n in E:T(n)=y}a(n). Pairing with bounded f gives Q=L' (bilinear complex dual pairing), norm<=1 by absolute sum, norm1 from even predecessor. For positive mass a, ||L^m a||_1=sum_n a(n)1_{tau(n)>m}; for arbitrary signed/complex a use <= with |a|. If Collatz true dominated convergence yields strong stability L^m a->0 for all a in ell^1. Conversely test delta mass at n, whose norm remains1 until killed. Thus strong stability on ell^1 is precisely equivalent to Collatz. Still ||L^m||=1 from dyadic starts, and no uniform stability. This provides a well-posed forward transfer alternative, not a proof of stability.

Counting-measure ell^p (1<=p<infinity) composition Q is bounded by 2^(1/p) because each target has at most two predecessors by C01. K bound 2^(1/p) also holds for A: 1 has predecessors1 and2 only. These do not imply contraction or any spectral characterization in those spaces. Weighted-space spectral work requires specified weights, domain and independent inequalities; not claimed here.

## 5. Consequences and next step

Uniform convergence and a spectral gap in the unweighted killed ell^infinity framework are ruled out, even under the conjecture. Pointwise/weak-* convergence or strong ell^1 stability are correct bridges, but are equivalent to the unresolved statement. An optional finite truncation cannot overcome the exact full-disk obstruction: boundary kills conflate exits with hits and may yield nilpotence despite arbitrarily long true trajectories. No finite matrices needed to establish this obstruction; C06-03 will examine stopping-time transforms with summability and precise exit/censoring distinctions, and external literature attribution before closure. No computation, external novelty assessment, or formal verification in this phase.
