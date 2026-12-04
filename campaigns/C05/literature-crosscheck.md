# C05 literature cross-check — 2026-12-04

Lead supplied by owner from Pip. This is a focused comparison, not a comprehensive priority search or an endorsement of every theorem in the cited preprint.

## Chronology and primary evidence

- Roland Kaschek and Alexander Krumpholz, "An extension of the Collatz function," CTW 2013 proceedings, p.141, §2, [proceedings PDF](https://ris.utwente.nl/ws/portalfiles/portal/5296686/CTW2013_Proceedings.pdf#page=141). Visually inspected p.141. They attribute T(x)=(7x+2)/4+(5x+2)/4 cos(pi(x+1)) to Tempkin. By cos(pi(x+1))=-cos(pi x), this is exactly our uncompressed F. The original Tempkin source and date have not been established. Hence F was in published literature by 2013, regardless of earlier origins.
- Historical owner source [collatz_i_think.wls L365](https://github.com/sguzman/collatz-junk/blob/192be4d47134c9e05003cdb2caa9f40e7b210324/notes/collatz_i_think.wls#L365): Git commit author/committer time 2020-06-13T20:36:02Z, blob b15fd2f4fb2ab10a09076a488141645813c190f6, exact correct branch blend. Reopened at dated commit and matched pinned blob.
- Historical owner source [tick_tock.wls L69](https://github.com/sguzman/MathematicaMathFun/blob/31b2418bcff275979d915fc7235f0cd7ea9ffc4e/wls/tick_tock.wls#L69): Git commit author/committer time 2020-07-02T14:41:17Z, blob efe895d818d246e67ffae951ceab247b717eeb82, compact F. Reopened at dated commit and matched pinned blob. The commit reorganized file formats, so this is evidence by that date, not earliest possible creation.
- Volkan Dağlı, Zerrin Dağlı, Dağhan Dağlı, Emrah Yurtseven and Murat Emre Özkaya, "Spectral Stability, Fatou Basin Contraction, and Machine-Checked Multipliers in Holomorphic Extensions of Generalized Syracuse Dynamics," [arXiv:2611.11641v1](https://arxiv.org/html/2611.11641v1), submitted 2026-11-08. Lemmas 2.1–2.2 contain exactly F, its integer restriction and derivatives; Theorem 3.1 gives universal positive integer cycle attraction for compressed f and explicitly the 3/4 multiplier for fundamental uncompressed F cycle. The paper reports Lean checks; they were not independently executed here. No assumption of peer review. Historical sources prove the formula was in owner's corpus in 2020, but do not prove independence from earlier literature or priority.

## C05 disposition

The formula, integer restriction, derivative and fundamental multiplier were already recovered/derived in C05 before this literature cross-check (59a0979 and 7ea5fd0); now label these known/recovered, not novel. The exact disk radii in 02-local-dynamics.md are campaign-specific explicit bounds; no matching radii identified in the preprint, but novelty not established. Noninteger fixed-point obstruction and nonuniqueness are elementary; no novelty claimed. Koenigs jets, Schwarzian and 2-adic Lyapunov claims are literature leads, not established C05 results. The preprint discusses compressed f for these properties; do not transfer automatically to F. Its section 5 text also appears to have a typo in the Schwarzian definition (first numerator should be the third derivative); negative values on integers alone do not prove a negative Schwarzian on an entire real interval. These are reasons to verify individual claims rather than treat the preprint as a global convergence theorem. No ancillary Lean audit performed.

## Consequence for the uncompressed map (proof adapted from Theorem 3.1)

Let C be any positive integer periodic cycle of F, with e even and o odd members. It must have o>0 since repeated halving alone cannot return to a positive integer. The chain rule gives multiplier mu=3^o/2^e. On even integers F'(n)=F(n)/n; on odd integers F'(n)=[F(n)/n]*3n/(3n+1). Since the ratios F(n)/n telescope to 1 along C,

    mu = product_{n odd in C} 3n/(3n+1), strictly between 0 and 1.

Thus every positive integer periodic orbit is an attracting complex periodic orbit for this specific interpolation. The cycle 1,4,2 is a special case. This is a direct adaptation of the published compressed argument, not a new mathematical novelty claim. Equivalently it follows by inserting the forced even step after every odd step of the compressed integer cycle, preserving the multiplier. No proof of existence of another positive integer cycle.

This makes local attraction insufficient even to distinguish the known cycle from a hypothetical counterexample cycle. To prove Collatz via F one needs all positive integers to enter the fundamental basin, or separate arguments for boundedness and exclusion of all other integer cycles. This is the same unresolved bridge in 02-local-dynamics.md. C04 finite-residue/stochastic baselines complement, but do not prove, the global bridge.

No new numerical grid, symbolic expansion beyond depth3 or extra campaign authorized. C05 build/experiment checkpoint unchanged; literature attribution added before closure.
