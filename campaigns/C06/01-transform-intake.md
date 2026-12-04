# C06-01 — Historical operator and transform intake (initial)

Date: 2026-12-04 local. Reopened seven unique pinned primary files, eight bounded excerpts. Only Collatz-relevant content retained. Historical input cells are not verified outputs. No legacy code run. Let T be the nonabsorbing standard integer Collatz map, A the absorbing-at-1 variant, G the zero-sink variant with G(0)=G(1)=0. The C05 analytic extension F agrees with T, not A at1.

## Historical primary evidence

| Source | Blob | Lines | Recovered idea / obligation |
|---|---|---|---|
| [math-research README](https://github.com/sguzman/math-research/blob/704b140efc5760d1e60380cf95727619cc9ee2bc/README.md#L10-L14) | 0d0fe432b8cc0a375417368e7cf9d868b1e8acaf | 10–14,111–112 | Operator theory, indefinite iteration, integral transform of orbit lengths, zero sink, zeta/topology mapping positive integers into complex plane, double integral with inner infinite iteration toward fixed point. No specified function space, topology, measure, integration domain beyond positive reals, integrand, kernel, or existence of limit. Do not assume convergence. |
| [articles treatise](https://github.com/sguzman/articles/blob/c264c26cdfbeb55fbaa230ab47a3875710cee183/notes/treatise.md#L29) | 1c44dd59b14151bf8aa368051b43a70ed6b49c13 | 29 | Explicit ambition to apply semigroups of bounded linear operators; no operator/domain defined. |
| [articles math notes](https://github.com/sguzman/articles/blob/c264c26cdfbeb55fbaa230ab47a3875710cee183/notes/math.md#L12-L16) | 2e701bdaf11b765a50232a48c8b82f2a46ed0616 | 12–16 | Duplicate statements of operator, indefinite iteration, orbit-length transform and zero sink. |
| [found-it.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/found-it.wls#L247-L291) | 505ecc46a7321c64f61c78398e7135f82b691243 | 247–291 | Correct parity blend, DirichletTransform and explicit zeta expression, real-axis plot beyond convergence domain, limit at infinity, one-step linear comparator 7n/4 and powers of7/4. |
| [log-zeta.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/log-zeta.wls#L481-L536) | 8aa9ceb9c3bf3aa769b9ee4cb97c8d46d9109a3e | 481–536 | Odd/even Dirichlet split with correct branches, followed by distinct absorbing-at-1 map and FixedPointList lengths. List length is not automatically stopping time; terminal duplicate/initial state convention must be accounted for. |
| [discrete-alge.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/discrete-alge.wls#L5-L58) | 9dd1d65f16a02f92884daaa0771f162e682bfb33 | 5–58 | F, MellinTransform with symbolic gamma/delta-like expression, FourierSequenceTransform, FourierTransform. No specified regularization; complex DiracDelta argument not automatically a distribution on complex variables. |
| [i-did-it.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/i-did-it.wls#L696-L775) | 9ed2748c4fa4eb770832e36dde5a373fe7f2d412 | 696–775 | F, Laplace formula, Z expression, Dirichlet formula, FourierTransform raised to powers2/3 and inverse transform attempt, explicit square of delta derivative. Products of such distributions not defined in ordinary distribution theory; transform multiplication represents convolution where justified, not functional composition. |

## First exact diagnostic: one-step Dirichlet series

For complex s, define n^{-s}=exp(-s log n), log n real. The historical expression is exactly the Dirichlet series of **one-step map values**, D_T(s)=sum_{n>=1} T(n)n^{-s}.

For Re(s)>2, split absolutely convergent sums into even n=2m and odd n:

    D_T(s) = 2^{-s} zeta(s-1)
             + 3(1-2^{1-s}) zeta(s-1)
             + (1-2^{-s}) zeta(s)
           = (3-5*2^{-s}) zeta(s-1) + (1-2^{-s}) zeta(s).

This equals the expanded formula in found-it.wls, since (7+5(1-2^{2-s}))/4=3-5*2^{-s} and (2+2(1-2^{1-s}))/4=1-2^{-s}. Absolute convergence iff Re(s)>2: for n>=1, n/2<=T(n)<=4n, so the absolute series is comparable to sum n^{1-Re(s)}. At real s<=2, positive terms diverge. The zeta expression gives meromorphic continuation, not convergence of the original series outside its justified domain. At s=1 the zeta(s) pole is multiplied by 1-2^{-1}=1/2, so it persists; at s=2 the coefficient of zeta(s-1) is7/4. These poles concern one-step values only. For A, D_A=D_T-3; for G on positive indices, D_G=D_T-4. The n=0 term is excluded.

For real s tending to +infinity, D_T(s) tends to T(1)=4 by dominated convergence using any fixed s0>2. This is a statement about the first coefficient, not termination. A and G instead give limits1 and0. The mean one-step affine scale 7/4 across parity cannot be iterated as a mean trajectory growth rate without a distributional argument; C04 explicitly found repeated-tail dependence.

## Initial operator candidate (new definition, not recovered historical operator)

Let X=ell^infinity(N_positive), complex bounded functions, and (Kf)(n)=f(A(n)). K is linear, well-defined and norm1 by the sup bound and constant-one test. Its integer powers are K^j f=f composed with A^j, an unconditional discrete semigroup. This is different from squaring F as a scalar function and from a nonlinear operator f -> f composed with itself. It does not imply existence of a strongly continuous continuous-time embedding or convergence of K^j. The next stage will specify killed states, pointwise-vs-uniform convergence, and bridge/resolvent obstructions.

## Next bounded intake

Reopen gen-funcs.wls, backtomath.wls, zero-sink definition and the relevant composition/sum source anchors; verify Laplace and generating identities with indexing, distinguish continuation from series convergence and Fourier distribution products from ordinary functions. No new numerical run or finite matrix yet. A source-led and externally attributed literature comparison remains required before closure; no novelty claimed.
