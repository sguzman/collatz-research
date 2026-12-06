# R03 — Exact closure obstructions

2026-12-06. Informal deductive proofs; no computation or machine verification. Use standard uncompressed first-hit convention from R01/R02. On finitely supported series with coefficients at exponents >=2, L(z^m)=z^(2m)+1_{m≡4 mod6,m>=10} z^((m-1)/3).

## 1. No fixed finite-dimensional linear realization of the exact polynomial orbit

For j>=1, E_j=L^(j-1)z² has degree exactly 2^j and leading coefficient one, from the even predecessor chain and the strict smaller degree of any admissible odd predecessor. Thus E_1,...,E_k are linearly independent for every k: in a nonzero finite linear combination, the largest index with nonzero multiplier has a uniquely highest degree. No fixed finite-dimensional linear space of series contains the entire first-hit orbit. In particular there cannot be a finite-dimensional linear state space V, time-independent linear evolution M:V→V, linear decoder J into formal series, and v with J M^(j-1)v=E_j for all j>=1. Cayley–Hamilton would also force a nontrivial constant-coefficient recurrence, contradicting distinct degrees. The residuals G_t are likewise linearly independent: in a finite relation sum c_t G_t=0, coefficients beyond 2^max(t) force sum c_t=0, and substituting G_t=z/(1-z)-H_t then gives a relation among H_t, which have distinct degrees 2^t. This excludes this precise linear realization, not symbolic circuits, nonlinear encodings, finite-degree truncation, or time-dependent decoders. Degree growth alone does not imply exponential description complexity: z^(2^t) has a compact expression.

## 2. No fixed residue-mass quotient for all finitely supported inputs

For integer q>=1, define R_q(F)_a=sum_{m≡a mod q} [z^m]F, a=0,...,q-1. These are well-defined on polynomials, not generally on G_t itself (infinite residue masses). There is no map M_q, even nonlinear, satisfying R_q(LF)=M_q(R_q(F)) for every nonnegative polynomial supported at degrees >=2.

Proof: choose m=10 and F=z^m, J=z^(m+q). Both have identical input residue vector. If 6 does not divide q, the first monomial has two allowed predecessors while the second has only the even predecessor, hence their output residue vectors have different total mass (2 versus 1). If 6 divides q, both have two predecessors, and their even predecessors 2m and 2(m+q) have equal residues. Their odd predecessors (m-1)/3 and (m+q-1)/3 differ by q/3, not divisible by q, so after subtracting the equal even contribution their residue vectors differ. Thus no such decoder exists. The counterexamples also use only 0/1 coefficients. This does not exclude tracking additional moments, variable-modulus summaries, a restricted orbit-specific rule or approximate aggregation.

A sufficient variable-modulus refinement for one step on inputs supported at m>=2 is R_(6q) plus the coefficient at m=4: even output residue is 2m mod q; odd branch eligibility is m≡4 mod6 and its output residue is (m-1)/3 mod q, determined by input m mod 6q, except the forbidden predecessor of 4. This is a sufficient refinement, not a minimal-modulus or exponential lower-bound theorem.

## 3. Geometric coefficient norm cannot give universal contraction

For fixed real 0<r<1 define ||F||_r=sum_m |a_m|r^m. With m=6k+4, k>=1, F=z^m has ||F||_r=r^m. Its output has norm r^(2m)+r^((m-1)/3). The ratio is at least r^(-(2m+1)/3), which diverges along m=10,16,22,... . Therefore L is unbounded on polynomials in this fixed norm; no bounded extension to the corresponding weighted l1 space or universal contraction inequality ||LF||_r<=c||F||_r exists for any finite c. Same-radius evaluation cannot provide a uniform contraction on the entire positive coefficient cone. The actual residual trajectory is nevertheless decreasing coefficientwise; the proof does not show that G_t(r) fails to vanish. Nor does it rule out compact-open bounds using larger radii, alternate weights or a restricted cone.

## 4. Correction and scope

Rechecked the R02 small predecessor table and found an omitted term in E_9: 256 has odd predecessor 85, so E_9=z^12+z^13+z^80+z^84+z^85+z^512. R02 document corrected with explicit historical note. The recurrence itself was correct. Other layers 0..8 unchanged. No numerical experiment performed.

R03 exit: three precise negative results and one sufficient residue-refinement rule. R04 remains useful to study orbit-specific or alternative-weight bounds rather than universal geometric norm contraction. No inference about truth or falsity of Collatz; no novelty claim or Lean verification.
