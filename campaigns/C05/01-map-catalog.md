# C05-01 — Initial historical analytic map catalog

Date: 2026-12-04 local. Static source recovery begun under authorized C05. Eight pinned primary scripts reopened, exact excerpts inspected. No numerical orbit or symbolic solver executed. Historical input cells are not verified outputs. Define T(n)=n/2 for positive even n and 3n+1 for positive odd n, nonabsorbing at1. Let E(z)=(1+cos(pi z))/2 and O(z)=1-E(z).

## Pinned source evidence

| Source | Blob | Lines | Recovered expression and disposition |
|---|---|---|---|
| [collatz_i_think.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_i_think.wls) | b15fd2f4fb2ab10a09076a488141645813c190f6 | 300–394 | Correct blend E(z)z/2+O(z)(3z+1); separate substituted expression with input (1+3n)/2 and a later selector evaluated at n instead of that input. Do not identify these as iterates without checking. |
| [collatz_alternative_to_trig_clock.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_alternative_to_trig_clock.wls) | 2b47f1f9503fe1d13e3dada90ad10166df004de4 | 32–130 | Reversed O(z)z/2+E(z)(3z+1); equivalent exponential expression co, complex plots and composition attempts. Historical plotting depth beyond current symbolic cap not executed. |
| [tick_tock.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/tick_tock.wls) | efe895d818d246e67ffae951ceab247b717eeb82 | 5–89 | Correct tick=E, tock=O, branch blend initially Real-pattern restricted then generic definitions; compact F and Nest depth2/3. |
| [complex_iterated.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/complex_iterated.wls) | ee2773aa43401a8190ac918f65233599b565a041 | 57–105 | Reversed R with cosine/exponential versions, symbolic twofold iteration. One intermediate Nest expression omits x in last exponential term; do not silently certify it. |
| [studying-polys.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/studying-polys.wls) | 96a012e0869ca245f876d6be84964b41c6b43ca1 | 230–285 | HeavisideTheta((-1)^n)n/2+HeavisideTheta((-1)^(n+1))(3n+1), correct on integers; no specified holomorphic extension. |
| [spectral_theory.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/spectral_theory.wls) | 33603b0c8675cb49868329c37a487dbc849210c5 | 325–424 | Malformed reversed selector with constant 1/2 instead of n/2, then R, then correct F, then absorbing-at-1 integer piecewise map. Distinct objects. |
| [discrete-alge.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/discrete-alge.wls) | 9dd1d65f16a02f92884daaa0771f162e682bfb33 | 5–58 | Correct compact F; Mellin/Fourier inputs recorded for provenance, not pursued here (C06 parked). |
| [curvy-curves.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/curvy-curves.wls) | 69f60fd8a63e1a28adccfc27a05636ca06bffd0b | 102–142 | Solve[a==R(x),x] and integer parity expansion of R. No verified inverse result. R inverse equation is not the T predecessor problem. |

## Initial exact classification (new derivations, not historical proofs)

F(z)=(2+7z-(2+5z)cos(pi z))/4 is entire, real on R, and agrees exactly with T at every positive integer because cos(pi n)=(-1)^n. F(0)=0. For real x>=0, it is a convex combination of x/2 and 3x+1, hence maps positive reals to positive reals. F(1)=4, not1. Integer orbit agreement follows by induction, not numerical closeness.

R(z)=(2+7z+(2+5z)cos(pi z))/4 is entire but reversed, R(2)=7 instead of1, R(1)=1/2 instead of4; not a positive integer self-map. Its exponential representation is exact through cos(pi z)=(exp(i pi z)+exp(-i pi z))/2. Historical inverse Solve requests concern R, not F or T. Malformed selector Q=E(z)(3z+1)+O(z)/2 has Q(1)=1/2 and Q(2)=7, so also fails.

Historical Heaviside formulation agrees on integer arguments ±1 where step values are unambiguous. No integer agreement determines a holomorphic extension uniquely. A real-sign variant using H(cos(pi x)) is a new possible piecewise real formulation, not the historical complex-power expression; discontinuities at half-integers and boundary conventions need separate treatment. Absorbing A(1)=1 agrees with F before the first hit, not afterward.

## Preliminary local and bridge observations for next design

F'(z)=[7-5cos(pi z)+pi(2+5z)sin(pi z)]/4. Thus F'(even integer)=1/2, F'(odd integer)=3. F has attracting fixed point0 with multiplier1/2 and attracting exact 3-cycle 1->4->2->1 with multiplier3/4 for F^3. Local attraction follows from holomorphic differentiability and multiplier modulus <1; quantitative disks and a rigorous bridge still to be developed in C05-02. For the cycle use F^3, not F itself, near1. Coexistence of the attractor0 prevents an unrestricted all-positive-real attraction claim for the 3-cycle. Positive integers cannot reach0 under F, but excluding their membership in other dynamical sets remains a distinct task.

For any entire h, F(z)+sin(pi z)h(z) agrees with T on integers; even derivatives there may differ (take nonzero h). Thus the off-integer dynamics of one extension are not a unique consequence of Collatz. A proof using a particular extension must actually connect its basin to every positive integer.

Remaining bounded intake: check other already identified malformed variants and index-selected recurrences, audit composition convention up to depth3, finite agreement controls and local bridge proofs. No numerical experiment yet; current preliminary observations not formalized or literature-novelty claims.

## Additional recovered variants and completed integer audit

Four further primary files/anchors were directly checked, including repeated inspection of discrete-alge.wls.

- [mathy-stuff.wls, L59–85](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/mathy-stuff.wls#L59-L85), blob 530cf7a4578108587142a9a18d1902c12bf82a12: P(z)=(1-(1+cos(pi z))/z)z/2+((1+cos(pi z))/z)(3z+1), meromorphic with genuine pole at0; P(4)=15/2 rather than2; odd inputs give n/2. Later R is separate.
- [discrete-alge.wls, L114–153](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/discrete-alge.wls#L114-L153), previously pinned blob: time-index selector cos(pi n) in recurrence a[n+1] rather than cos(pi a[n]); a[0]=3 would give a[1]=3/2 rather than10. The stated initial condition in source is0, which does not establish general agreement. At L153 the state selector has wrong coefficient: ((1+(-1)^a)/2)a-(-1)^a(1+3a); even a=2 gives -5, not1.
- [i-did-it.wls, L37–60 and L632–641](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/i-did-it.wls#L37-L60), blob 9ed2748c4fa4eb770832e36dde5a373fe7f2d412: index-selected see[n] recurrence not state-selected. Later a/2+(1+(-1)^a)(1+5a/2)/2 is precisely reversed R on integers. Transform work remains C06.
- [proofs_and_stuff.wls, L117–148](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/proofs_and_stuff.wls#L117-L148), blob d861f577ae26c20d936147eaeb6e3a1f430a7f14: ordered piecewise odd-first makes n=1 map to4 (last n=1 condition shadowed), absorbing-first gives n=1 fixed. No equality of full orbits after first hit.

For positive integer y, T inverse candidates are 2y and (y-1)/3 when y≡4 mod6. In contrast, R restricted to positive integer sources can hit an integer only from an even source: (y-1)/3 positive even iff y≡1 mod6 and y>=7. R maps odd inputs to noninteger halves. Neither formula solves the full complex inverse equation. Historical Solve inputs remain unverified, not claimed impossible.

For F, exact agreement at all integers and T-invariance imply F^j(n)=T^j(n) by induction; finite check bounded at j=1,2,3. For A and G the corresponding identity is before first hit, then fixed1 and next-step zero sink respectively. Executed BigInt audit in V8: starts1..256, 1536 F/H integer-agreement comparisons and 1536 A/G convention checks, five exact rational counterexamples. Reproduction source [audit.js](audit.js), actual output [audit.json](audit.json). The executed tool code uses equivalent BigInt expressions; saved source is a standalone reproduction, not separately executed. No floating-point orbit, symbolic solver, complex grid or legacy source run. CPU/RSS not instrumented for this small audit.
