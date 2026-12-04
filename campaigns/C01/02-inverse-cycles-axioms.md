# C01-02 — Inverse edges, cycle constraints and parity axioms

Date: 2026-12-03 local. Deductive audit; not machine-checked or claimed novel. Map conventions and word coefficients are those of [C01-01](01-map-and-words.md).

## Inverse edges

For positive integer y, standard T has even predecessor 2y always. Its only possible odd predecessor is (y−1)/3. This is a positive odd integer iff y ≡ 4 (mod 6): write y=6j+4, j≥0, giving predecessor 2j+1. Conversely substituting any odd positive predecessor gives y=6j+4. For shortcut S the even predecessor is again 2y, and the odd predecessor (2y−1)/3 is positive odd iff y ≡ 2 (mod 3). Indeed y=3j+2 gives 2j+1. These lists exhaust the branches. Absorbing maps change predecessor sets at their sinks and at T(1)=4; do not reuse the unrestricted formulas there.

For odd-only U and positive odd y, all predecessors are n=(2^a y−1)/3 for integers a≥1 with 2^a y ≡ 1 mod 3. The numerator is positive and odd after division by 3, and 3n+1=2^a y has exactly valuation a because y is odd. If y is divisible by 3 there are none; otherwise a must be even when y ≡1 mod 3 and odd when y ≡2 mod 3. This characterizes inverse edges, not coverage of every positive integer by the inverse tree.

## Cycles

For a nonempty unrestricted standard itinerary w, with o odd and e even steps, C01-01 yields F_w(n)=(3^o n+b)/2^e, b≥0. A positive cycle necessarily has o≥1 (all halvings strictly decrease) and b>0 (an odd step adds a positive intercept retained by subsequent branches). Thus

(2^e−3^o)n=b, hence 2^e>3^o.

A word with o≥1 describes a positive cycle iff the denominator is positive, divides b, the resulting candidate n is positive, and the full prefix parity predicate of C01-01 holds. Necessity follows from the fixed-point equation; sufficiency follows because admissibility makes F_w the actual iterate. This does not guarantee minimal period equal to word length. For S use k shortcut steps and h odd bits: replace denominator by 2^k−3^h and b by the corresponding c. The same proof applies. For U, expand each odd transition into O followed by its exact number of even steps; the standard condition applies. No unbounded cycle exclusion follows.

Example of why graph admissibility alone fails: word OE is realizable as a finite T prefix (e.g. start 3), but slope 3/2 prevents any positive fixed point. Word OEE gives (3n+1)/4, whose candidate n=1 satisfies the prefix predicate: the known 1→4→2→1 cycle. An abstract parity graph cycle is not an integer cycle certificate.

## Power-of-two target

Historical statement: [math-research README L149](https://github.com/sguzman/math-research/blob/704b140efc5760d1e60380cf95727619cc9ee2bc/README.md#L149), reduction involving whether 3n+1 ever equals a power of 2. Interpret carefully: for each positive integer n, hitting some 2^j (j≥0) is equivalent to hitting 1, since subsequent halving reaches 1; the converse includes 2^0. For a start not already a power of two, the first entry into the powers of two must be an odd step, since if an even step n/2 is a power of two then n already was one. Thus the conjecture is equivalent to every non-power-of-two start eventually visiting an odd m with 3m+1=2^a. This is an eventual orbit condition, not a one-step property of every odd n. For example 3·3+1=10 is not a power of two. For positive m the equation has precisely m=(2^a−1)/3 for even a≥2, because powers of 2 alternate modulo 3. This family is a target set, not a proof all trajectories meet it.

## Historical parity-axiom audit

Primary source: [odd_even_odd_eq_proof.wls](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/odd_even_odd_eq_proof.wls), blob 4a2aa4fa645215a1b63d1266bbbf957763823ddc; exact source reopened, not executed.

Interpret odd=1, even=0 in Z/2Z, add and mult as modular operations. The initial conjunction in lines 5–23 has a true first conjunct add(mult(odd,odd),odd)=even (1·1+1=0), but a false second conjunct add(mult(odd,even),odd)=even (1·0+1=1). The displayed cached ProofObject only lists the first conjunct as its hypothesis and reduces that statement to True; it does not establish the false second conjunct. Later trials explicitly assume add(even,odd)=even, which is false under this interpretation (0+1=1). They cannot certify the desired integer parity result. The later five-odd nested sum is odd, not even; the final trial with odd right-hand side and correct two addition rules is consistent with parity arithmetic. Do not identify a true statement under the intended interpretation with verification of a historical prover run.

Correct parity addition table: E+E=E, E+O=O, O+E=O, O+O=E. Multiplication table: E·E=E, E·O=E, O·E=E, O·O=O. The odd branch sends odd to even; the even branch cannot be resolved using parity alone: 2→1 odd, 4→2 even. One needs residue modulo 4 to distinguish these. This explains why the local E→E, E→O, O→E graph is necessary but not a sufficient certificate of cycles.

## Remaining check

C01-03 will independently compare word predictions, actual prefixes and endpoints within the approved finite bounds and check inverse formulas on positive targets ≤10,000. No unbounded search, historical code execution, or numerical budget used here. C01-04 will report what has and has not been established.
