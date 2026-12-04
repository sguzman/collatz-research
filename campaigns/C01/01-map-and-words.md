# C01-01 — Map conventions and finite parity-word arithmetic

Date: 2026-12-03 local. AI-assisted deductive reconstruction. Proofs below are elementary arguments, not machine-checked or claimed novel. Historical motivation: [B0-01](../../archive/B0-01-collatz-junk.md), [B0-02](../../archive/B0-02-collatz-junk.md), [B0-03](../../archive/B0-03-collatz-junk-notebooks.md), [B0-06](../../archive/B0-06-mathematica-transforms.md). No finite experiment executed in this batch.

## 1. Map and observation conventions

On positive integers let T(n)=n/2 when n is even, and T(n)=3n+1 when n is odd. T(1)=4. Define A(n)=T(n) for n>1, A(1)=1. On nonnegative integers define G(0)=G(1)=0, G(n)=T(n) for n>1. Define the shortcut map S on positive integers by S(n)=n/2 for even n and S(n)=(3n+1)/2 for odd n. On positive odd integers define U(n)=(3n+1)/2^v2(3n+1), where v2 is the exponent of 2 dividing a nonzero integer.

The standard conjecture is that for each n>0 there exists j≥0 with T^j(n)=1. For each individual positive n:
- T hits 1 iff A hits 1: the maps agree until the first hit, including when n=1 initially.
- T hits 1 iff G hits 0: the trajectories agree until 1, and G cannot jump to 0 from a positive n>1.
- T hits 1 iff S hits 1: S groups either one even step or an odd step followed by its forced even step. The skipped intermediate value is even and ≥4, so cannot hide a first visit to 1. Every T trajectory is partitionable into these blocks (with a possible unfinished block at a finite cutoff).
- T hits 1 iff U iterated from the odd part of n hits 1: initial halving reaches the positive odd part in v2(n) steps, then consecutive odd visits are precisely U transitions. Intermediate halving steps before the next odd value cannot skip 1. U(1)=1.

No equality of raw iteration counts is asserted. For S use weights 1 (even) and 2 (odd) to recover full T step counts; for U use 1+v2(3n+1) plus initial halving count. These count conversions apply to complete blocks through first hit, not arbitrary unfinished T prefixes.

First-hit time τ(n)=min{j≥0:T^j(n)=1}, with infinity if the set is empty. At finite cap L check the initial state and the state after each executed step including step L. If no hit occurs report censored, not divergent. Fixed-length T iteration is separate and may continue beyond 1. The executed parity word of k steps records the parity of x_0 through x_(k-1), not x_k. A historical terminal-inclusive encoding appends the parity of the final state separately; it is not an extra step.

## 2. Exact affine composition for T words

For a word w over E,O in chronological order, let e(w),o(w) count symbols. Define formal branches E(x)=x/2, O(x)=3x+1 on rational numbers; formal composition is defined even for inadmissible words. Starting from (a,b,d)=(1,0,1), append:
- E: (a,b,d) becomes (a,b,2d).
- O: (a,b,d) becomes (3a,3b+d,d).

Induction by substitution proves F_w(x)=(a x+b)/d with a=3^o and d=2^e. For two consecutive words u then v, their triples compose as (a_v a_u, a_v b_u+b_v d_u, d_v d_u). This preserves intercepts; slope alone is insufficient. Example EO has F(x)=3x/2+1, while OE has F(x)=(3x+1)/2: same slope, different intercept and admissibility.

For a positive integer n, the word is an actual T prefix iff at every proper prefix p, the rational F_p(n) is an integer of the parity required by the next symbol. Equivalently a_p n+b_p is congruent to 0 mod 2d_p for next E, or d_p mod 2d_p for next O. Sufficiency follows inductively: each congruence ensures the specified branch is the actual next step and produces a positive integer. Necessity is immediate from actual parity. This is the general exact predicate, including empty word.

## 3. Shortcut parity words: one residue class per word

Encode a length-k S itinerary by bits s_i (0 even, 1 odd). Its formal affine action after j steps is (3^h_j n+c_j)/2^j, with h_j=sum of the first j bits and c_0=0. Appending 0 leaves c unchanged; appending 1 gives c_(j+1)=3c_j+2^j. This follows from direct branch composition.

Claim: every bit word of length k occurs precisely for positive integers in one residue class mod 2^k. Proof by induction. For k=0 all starts form the unique class mod 1. Suppose the length-j prefix has class r mod 2^j. For two positive starts in that class separated by 2^j, their j-th states differ by the odd integer 3^h_j, so the next parities are opposite. More generally the two lifts mod 2^(j+1) have opposite next parity, each constant within its lift (state difference an even multiple of 3^h_j). Exactly one lift satisfies the requested next bit and each lift has positive representatives. This proves existence and uniqueness. The classes for distinct words are disjoint since the deterministic map assigns one word per start; therefore they partition all residues.

The final numerator congruence 3^h_k n+c_k ≡ 0 (mod 2^k) identifies that same unique class: every actual word satisfies it, and the coefficient is odd, so it has exactly one solution class. This shortcut simplification should not be blindly substituted for the full T prefix predicate.

## 4. Standard T words: finite admissibility and forced pairs

An actual T itinerary cannot contain OO because O sends an odd positive integer to an even positive integer. Conversely, any finite E/O word with no OO is realizable as a prefix of unrestricted T: append E if it ends in O, then scan chronologically, replacing each OE pair by shortcut bit 1 and each remaining E by bit 0. The resulting shortcut word has a nonempty positive residue class by section 3. Expanding its S blocks recovers the given T prefix (possibly with the appended E). Conversely every actual T prefix expands in precisely this way; the appended E is forced. Thus its full set of positive starting integers is the corresponding single class mod 2^m, where m is the number of shortcut blocks after completion. Empty word has modulus 1. This result does not apply unchanged to first-hit-truncated words or absorbing maps. In particular finite admissibility does not imply a prefix belongs to a terminating trajectory without further evidence.

## 5. Bounded independent check specification (not executed)

For all requested E/O and bit words of lengths 0..16, compute predicted class or impossibility by the above rules. Independently simulate direct T/S parity for starts 1..10,000 up to length 16; compare each observed word, admissibility and exact affine endpoint. A residue with no representative ≤10,000 is not an observed failure; validate its congruence symbolically and report finite coverage separately. Enumerating all words must not trigger a Cartesian product of all starts and words: index observed prefixes by length and word, and compare predicted classes using counts and/or representative checks within the approved range. Verify endpoint, empty words, OO exclusion, trailing O, and first-hit edge cases. Record actual checks, resource use and any counterexample in C01-03.

## 6. Open obligations and scope

The above is finite arithmetic, not a Collatz proof. No inference from realizability of every finite shortcut word to existence of a positive integer realizing an arbitrary infinite word is justified. The distinction between compatible residues and a single ordinary positive integer is essential. Inverse-edge/cycle conditions, historical parity-axiom audit and finite cross-checks remain for later C01 tasks. No executable work or Lean verification was performed here.
