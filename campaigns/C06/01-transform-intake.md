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

## Completed targeted transform audit

Four more pinned primary files reopened, seven bounded excerpts. The following are newly checked derivations, not claims of historical theorem verification by executing Wolfram.

| Source | Blob | Anchors | Disposition |
|---|---|---|---|
| [gen-funcs.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/gen-funcs.wls#L131-L255) | 796366d5c3d089a3b1b799a6c1d179bae6fb4c6c | 131–175,187–255 | Historical ordinary generating and unilateral Z rational expressions agree below. Later even doubling variant and odd-only zero-on-even function are not T. |
| [backtomath.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/backtomath.wls#L225-L339) | d60eea03e13f07371d4dd4056d67728bc5bcb40c | 225–339 | Correct positive-integer-pattern memoized definition, generating/Z/Fourier sequence requests, then generic analytic expression. Symbolic call on unrestricted n need not evaluate with integer pattern. |
| [collatz-op.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/collatz-op.wls#L441-L469) | 9baf75b3774af7f64dd5aaf1b2b936d280cee473 | 441–469,514–546 | C[f]=f composed with f; speculative nested sums over i>=0 and j>=1 with summand C[collatz][i] independent of j; infinite-power expression undefined; parity series and geometric series later. |
| [int-trans-logic.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/int-trans-logic.wls#L490-L550) | 17368b77516eae7eb0246d65297ae7d5fb62b768 | 490–550,968–1032 | Explicit integer G zero sink and Mellin request for piecewise formula; no specified continuous interpolation, and intermediate variant uses default odd branch even off integers. |

### Ordinary generating and Z series

Extend T(0)=0. For |x|<1, H(x)=sum_{n>=0}T(n)x^n. Even terms sum m*x^(2m)=x^2/(1-x^2)^2. Odd terms sum (6m+4)*x^(2m+1)=x*(4+2x^2)/(1-x^2)^2. Thus H(x)=x*(4+x+2x^2)/(1-x^2)^2. Equivalently ( ( -2+3x)/(1+x)^2 + (2+5x)/(1-x)^2 )/4, matching gen-funcs. Unilateral Z(z)=H(1/z)=z*(2+z+4z^2)/(z^2-1)^2 for |z|>1. On the unit circle coefficients T(n) do not tend to zero, so ordinary series fail even pointwise. Rational continuation is not a convergent series there. A subtracts 3x and G subtracts 4x, or 3/z and 4/z in Z. The odd-only series is x*(4+2x^2)/(1-x^2)^2, and even doubling replaces x^2 by 4x^2 in H numerator; the corresponding historical Z formulas follow. Multiplication of H convolves coefficient sequences, not Collatz composition: [x^2]H^2=16 but T(T(2))=4. Historical rational plots outside convergence regions cannot certify series identities there.

### Classical Laplace and Mellin

Use F(x)=(2+7x-(2+5x)cos(pi x))/4 on x>=0. For Re(s)>0, absolute Laplace convergence follows from |F(x)|<=3x+1. Integration of 1,x,cos(pi x),x*cos(pi x) gives

    L_F(s) = (2/s + 7/s^2 - 2s/(s^2+pi^2)
                    - 5(s^2-pi^2)/(s^2+pi^2)^2)/4.

This matches the expression in i-did-it.wls L696–775. The rational extension is not the original integral outside its justified half-plane. For Mellin M_F(s)=integral_0^infinity F(x)x^(s-1) dx, the origin requires Re(s)>-1 (F(x)=x/2+O(x^2)), whereas infinity requires Re(s)<-1 (x/2<=F(x)<=3x+1 for x>0). Hence no absolute convergence strip. No classical two-ended improper integral even conditionally: for Re(s)<=-1 the origin leading x^s/2 has no convergent improper integral, including the oscillating boundary; for Re(s)>-1 the nonoscillating infinity term 7x^s/4 gives leading primitive 7R^(s+1)/(4(s+1)), while integration by parts bounds the cosine term by O(1+R^Re(s)) or O(log R) at the borderline, and the remaining constant term is lower order. The leading primitive is unbounded in modulus. This does not rule out explicitly regularized transforms. Mellin of G requires a choice of interpolation or measure; e.g. an integer-supported function set to zero off integers is Lebesgue-zero almost everywhere and loses its orbit data.

### Fourier and the composition trap

For real x, F has at most linear growth, hence defines a tempered distribution, not an L1 function. With transform convention hat f(w)=integral_R f(x)exp(-iwx)dx, distributionally hat 1=2pi delta, hat x=2pi i delta', hat cos(pi x)=pi(delta(w-pi)+delta(w+pi)), and hat x cos(pi x)=i pi(delta'(w-pi)+delta'(w+pi)). Substituting the four terms of F yields

    hat F = pi delta(w)+(7pi i/2)delta'(w)
          -(pi/2)(delta(w-pi)+delta(w+pi))
          -(5pi i/4)(delta'(w-pi)+delta'(w+pi)).

Different Fourier conventions change constants and sign. The historic powers of this expression contain undefined delta/delta-prime products in ordinary distributions; no ordinary inverse-transform identity follows. Even for Schwartz functions where convolution products are justified, transform multiplication corresponds to convolution, not composition. No regularization supplied. The Fourier sequence transform of T likewise is not an absolutely or ordinarily pointwise convergent series on the unit circle; it can be defined distributionally on the circle, but squaring still requires justification.

### Nonlinear composition and indefinite sums

C[f]=f composed with f is not linear: for f(x)=x, C[2f](x)=4x whereas 2C[f](x)=2x. C^k[f]=f iterated 2^k times, not k times. In the literal historical double sum over i,j the summand is independent of j; for G and i=3, G(G(3))=5, so its inner sum diverges. Replacing it with a genuine time series would still count positive pre-hit states, not give zero. For G, a nonnegative weighted sum of pointwise limiting indicators of nonzero states is well-defined and zero iff all trajectories hit zero, but its vanishing is exactly the conjecture, not a conclusion. The stopping-time formulation later supplies a precise alternative. H013 zeta/topology and H014 historical double integral remain undefined as stated, not repaired by inventing historical definitions.

No computation or solver executed in this phase. Transform identities are elementary derivations; no novelty claim.
