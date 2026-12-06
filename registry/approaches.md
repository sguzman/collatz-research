# Historical approach candidates

Initial registry, based on historical README/idea lists and secondary portfolio summaries; no novelty, proof, or reproduction claimed. All entries are unverified and not authorized for new execution.

Source keys: [CJ](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/README.md), [MR](https://github.com/sguzman/math-research/blob/704b140efc5760d1e60380cf95727619cc9ee2bc/README.md), [AM](https://github.com/sguzman/articles/blob/c264c26cdfbeb55fbaa230ab47a3875710cee183/notes/math.md), [AT](https://github.com/sguzman/articles/blob/c264c26cdfbeb55fbaa230ab47a3875710cee183/notes/treatise.md), [PC](https://github.com/sguzman/math-portfolio/blob/0e2c5b2d1681114d145e7d301f5a544a4e9866c0/notes/collatz-junk.md), [PM](https://github.com/sguzman/math-portfolio/blob/0e2c5b2d1681114d145e7d301f5a544a4e9866c0/notes/MathematicaMathFun.md).

| ID | Historical idea | Source | Next intake task |
|---|---|---|---|
| H001 | Function composition / iteration operator | CJ, MR | Recover exact composition convention |
| H002 | Analytic parity selector / trigonometric clock | CJ, PC | Recover real and complex variants |
| H003 | Graph and inverse-tree structures | CJ, PM | Find graph definitions |
| H004 | Number-theoretic approach (broad) | CJ | Locate specific claims |
| H005 | Parity words and formal grammars / rewrite rules | CJ, PC, PM | Reconstruct rule induction and compression |
| H006 | Parity statistics and local motifs | CJ, PC | Recover sampling and statistics |
| H007 | Markov chains as hypothesis tests | CJ | Locate transition assumptions |
| H008 | Power-of-two buckets and boundary displacement | CJ | Recover bucket and deviation definitions |
| H009 | Operator theory / semigroups of bounded linear operators | MR, AM, AT | Identify space, operators and hypotheses |
| H010 | Integral transform of orbit lengths | MR, AM | Recover proposed transform |
| H011 | Zero-absorbing variant T(1)=T(0)=0 | MR, AM | Distinguish modified and standard maps |
| H012 | Random iteration across evens | MR, AM | Recover statement and randomness model |
| H013 | Zeta function and complex-plane topology | MR | Recover proposed map and topology |
| H014 | Double integral and indefinite iteration toward fixed point | MR | Recover integration and limit definitions |
| H015 | Reduction to odd step hitting power of two | MR | Disambiguate universal orbit claim vs single step |
| H016 | Memoization and computational trajectory generation | PC | Recover algorithms and baseline conventions |
| H017 | Automata / finite-state and language limits | PM | Recover states, transitions and scope |
| H018 | Grammar analysis via vector-space representation | PC | Recover vector encoding and metric |
| H019 | Logarithmic counting and orbit measures | PM | Recover exact measures |

These IDs are editorial groupings, not independent discoveries. MR and AM overlap and must be de-duplicated. PC and PM are secondary summaries; link primary scripts after review.

## B0-02 refinements

- H008/H019: dyadic logarithmic phase of the odd part and its variation along trajectories; see collatz_but_i_give_up_for_now.wls and collatz_but_its_unsolvable.wls.
- H005/H017: regex candidate languages and even-run-length encodings; see collatz_most_explanative_grammar_rules.wls.
- H002: correctly oriented and reversed analytic blends both occur in historical sources; see collatz_i_think.wls and collatz_alternative_to_trig_clock.wls respectively.
- H016: partial cached sequence with unresolved tail is a computational artifact, not a counterexample.

Full source links and caveats: [B0-02](../archive/B0-02-collatz-junk.md).

## B0-03 refinements

- H003/H017: historical two-state parity graph with arithmetic edge labels, line graph and cycle queries; separate three-state abstraction. Distinguish abstract walks from admissible integer trajectories.
- H002: explicit correctly oriented analytic interpolation recovered in notebook In[1–5]; cached Reduce failure is not a theorem.
- H016: first-hit count is distinguished from fixed-length iteration of the nonabsorbing map.

See [B0-03 notebook intake](../archive/B0-03-collatz-junk-notebooks.md) for immutable source anchors and caveats.

## B0-04 refinements

- H005/H019: historical compressed parity motifs carry multiplicative slope weights (9/8, 3/4, 27/8). Preserve the affine offsets and chronological composition in any eventual reconstruction; historical exponent/count assignments vary.
- H005/H018: parameterized grammar scores and greedy rule selection; multiple nominal compression metrics, not verified savings.
- H008/H016: explicit dyadic displacement-like experiments and requested stopping-time histograms up to one million starts (execution not verified).
- H009/H014: composition operator and speculative infinite sums; undefined limit and summability assumptions remain open.

See [B0-04](../archive/B0-04-mathematica-collatz.md).

## B0-05 refinements

- H005/H017: fixed dictionary transfer across starting integers and explicit compressed-suffix exception searches (requested ranges up to 10000); outcomes unverified. See enough_grammars_for_now.wls lines 889–964.
- H005/H018: iterative grammar induction state, expanded cardinalities and dictionary hierarchy; compare distinct substitution schemes and scoring rules without conflating local symbol names. Long macros may memorize a corpus.
- H003/H004: exploratory inverse-like congruences and arithmetic compatibility in grammar_stuff.wls; no established theorem.
- Generic text/pi grammar experiments excluded from substantive Collatz registry.

See [B0-05](../archive/B0-05-mathematica-grammar.md).

## B0-06 refinements

- H002/H009/H014: explicit Mellin/Fourier transform attempts of the analytic map; classical convergence and regularization must be distinguished. Some historical recurrences select parity by iteration index, not state.
- H011: primary-source zero-absorbing map confirmed, with plotting, iteration and transform attempts.
- H004/H017: equational proof attempts over parity algebra include incorrect trial axioms; no valid global result established.
- H005/H019: separate grammar dictionary with weights 3/4 and 9/4; historical tallies unverified.
- iteration_as_FSM.wls excluded from substantive intake unless further evidence establishes a concrete Collatz link.

See [B0-06](../archive/B0-06-mathematica-transforms.md).

## B0-07 refinements

- H019: explicit entropy/discrete wavelet/scalogram experiments on a finite Collatz orbit, disc-ztr.wls lines 268–308; no reproduced results.
- H009: primary historical Dirichlet series formula in found-it.wls, parity-split transform in log-zeta.wls, generating/Z transforms in gen-funcs.wls and backtomath.wls. Distinguish map values, orbit statistics, composition and convolution.
- H005/H006/H017: multiscale parity-window tallies at lengths 2,4,8,16,32 in lang_id_at_limit.wls.
- Adjacent valuation experiments remain parked absent a concrete historical Collatz link; no-direct-match paths are not definitive content exclusions.

See [B0-07](../archive/B0-07-mathematica-hidden-sources.md).

## B0-08 refinement

- H002/H001: complex_iterated.wls explicitly rewrites the reversed-parity cosine blend in complex exponentials and attempts symbolic composition. This is a related historical variant, not a correct integer Collatz extension. Fifteen other iteration/complex scripts yielded no direct match in provisional scans and were not imported.

See [B0-08](../archive/B0-08-mathematica-iteration-scan.md).

## B0-09 refinement

- H001/H002: spectral_theory.wls lines 325–424 records the reversed and correct cosine selectors and the absorbing-at-1 piecewise comparison. Distinguish map conventions; no demonstrated spectral theorem. Generic selector-only Fourier work in complex_nums.wls remains adjacent/parked.

See [B0-09](../archive/B0-09-mathematica-analysis-scan.md).

## B0-10 refinements

- H005/H019: irrational_nums.wls records alternative grammar seeds and successive extension by even symbols; log(3)/log(4) examined. No verified limiting claim.
- H002: mathy-stuff.wls preserves additional invalid/reversed selector variants; distinguish from correct interpolation.
- H009: grim.wls independently confirms Fourier transform of the analytic map; no proof recovered.

See [B0-10](../archive/B0-10-mathematica-general-scan.md).

## B0-11 refinement

- H001/H002: studying-polys.wls lines 230–285 records the integer HeavisideTheta parity selector and Nest experiments. Distinguish integer correctness from any real/complex extension; no new proof or execution.
- Five identical root/wls path pairs indexed by blob SHA; canonical relevance pending.

See [B0-11](../archive/B0-11-mathematica-step-selector.md).

## B0-12 refinements

- H002/H003: general parity blend and inverse solving of reversed selector; historical variants must not be conflated.
- H006/H016: just_some_fun.wls contains grouped starting-parity stopping experiments and SequenceSplit; reconstruct semantics before interpretation.

See [B0-12](../archive/B0-12-mathematica-small-files.md).

## B0-13 coverage note

All seven large remaining MathematicaMathFun files were screened as serialized text; no confirmed direct Collatz match. Encoded payloads were not decoded. The pinned snapshot now has initial dispositions for all 133 paths, not exhaustive semantic review. See [B0-13](../archive/B0-13-mathematica-large-files.md).

## B0-14 cross-source reconciliation

H009–H012 recur in math-research README and articles notes/math.md; H009 additionally specifies bounded-linear-operator semigroups in articles notes/treatise.md L29. H013–H015 are distinct README statements. Portfolio interpretations are secondary and do not establish primary definitions or new discoveries. See [B0-14](../archive/B0-14-article-portfolio.md).

## New owner-proposed approaches (not historical intake)

### N001 — Iterated Taylor coefficients and continuous iteration

**Status: PARKED / unapproved for execution.** Recorded 2026-12-06 at the owner's request. Origin: owner proposed transferring their research on coefficients of iterated functions to Collatz, including treating the coefficients as proxies for dynamics and integrating in the iteration variable; the mathematical formulation below is assistant-assisted. Source: owner discussion of 2026-12-06; no immutable historical source or priority claim asserted. Related historical IDs: H001, H002, H009, H014. Related completed campaigns: [C05](../campaigns/C05/RESULT.md), [C06](../campaigns/C06/RESULT.md). Related parked proposal: [C14](../campaigns/phase-2/C14/PLAN.md). This entry does not alter any campaign scope or budget.

**Question.** Can the exact coefficient evolution of an analytic integer-interpolating Collatz map yield useful global arithmetic bounds, perhaps via fractional iteration, integration in iteration time, or joint degree/time asymptotics?

Use the same uncompressed entire map as C05:
`F(z)=z/2+(5z/2+1)sin²(πz/2)`.
It satisfies F(0)=0 and agrees with the standard integer map. Define
`F^{∘n}(z)=Σ_{k≥1} a_k(n) z^k`, with n=0 denoting the identity.
The upper triangular iteration matrix is `M_{ij}=[z^j] F(z)^i` for i,j≥1. For integer n≥0, `a_k(n)=(M^n)_{1k}`; the leading k-by-k block suffices exactly because F has zero constant term.

Preliminary derivations (not independently formalized or numerically tested in this intake): F'(0)=1/2, [z²]F=π²/4, hence
- a₁(n)=2^(-n).
- a₂(n)=π²·2^(-n)·(1−2^(-n)).
- For every fixed k, the finite triangular block has distinct diagonal entries 2^(-j), 1≤j≤k, so a_k(n)=Σ_{j=1}^k c_{kj}·2^(-jn) with constants independent of n.

**Central obstruction / negative control.** Every fixed-degree coefficient tends to zero, but F^{∘n}(1) cycles 1→4→2→1. Thus coefficientwise convergence does not establish pointwise convergence at positive integers, and interchanging the n-limit and infinite Taylor sum is invalid without a suitable bound. Entire convergence for each fixed integer n does not provide uniform convergence as n grows. C05 also shows that analytic extensions are nonunique and attraction of integer cycles does not exclude hypothetical countercycles. The conjecture concerns finite first hit of 1, not convergence to the artificial fixed point zero.

**Deferred research tasks (not authorized):**
1. Audit prior art on iteration matrices, Carleman linearization, Bell-polynomial composition, Schröder/Koenigs linearization, iterative logarithms and existing analytic Collatz research. Separate known identities from candidate new results.
2. Derive exact symbolic coefficient recurrences and closed forms in n; cross-check against direct formal composition, including n=0,1 and simple elementary-function controls.
3. Study joint k,n growth, cancellation and certified Taylor truncation error at integer inputs, including the fundamental cycle as a mandatory negative control.
4. Explore finite-block real powers M^t, the formal generator log M, and differentiation/integration or Laplace/Z transforms in iteration time. Distinguish compatible formal blocks, locally convergent analytic iteration, and globally defined dynamics; do not assume an actual global flow exists. A nontrivial periodic orbit obstructs a global real autonomous one-dimensional flow embedding.
5. Investigate alternative interpolations or cycle-centered third iterates, and identify which conclusions are intrinsic to integer dynamics rather than artifacts of the chosen extension.
6. Seek an independently provable lattice-facing bridge: e.g. coefficient bounds yielding certified entry into the known cycle basin, finite descent, or a rigorous obstruction. Do not infer termination merely from fixed-degree decay, matrix eigenvalues, fractional iteration, or finite numerical agreement.

**Future acceptance:** a separately approved bounded investigation should produce an audited coefficient identity and a meaningful certified estimate or explicit no-go result, with the remaining global gap stated. No new experiments, code, manuscript, literature priority audit or campaign execution authorized by this record. No proof of Collatz is claimed.

### N002 — Start-index survival residual generating function

**PARKED / planning only**, 2026-12-06. Owner proposed encoding the truth or falsity of Collatz as a persistent mathematical residue using logical masks and coefficient functions. Assistant-assisted formulation and proposed scope: [C11 residual-first proposal](../campaigns/phase-2/C11/RESIDUAL-PROPOSAL.md). G_t(z)=sum_{n>=1} 1_{tau(n)>t} z^n, |z|<1. Positive full-support weighted survival already appears in completed C06; start-index generating function preserves individual unresolved indices. No new proof, experiment, novelty or campaign activation. General methodology [ZET-0100](https://github.com/sguzman/zetesis/blob/main/problems/ZET-0100/PROBLEM.md). Related H009/H010/H014, C01/C06, C11; N001 distinct.

N002 current disposition (2026-12-06): C11 residual-first analytical scope activated; see [ACTIVATION](../campaigns/phase-2/C11/ACTIVATION.md). N001 and all other proposals remain parked. No numerical experiment authorized.

N002 final disposition (2026-12-06): residual-first analytical campaign completed at bounded scope; [result and claim audit](../campaigns/phase-2/C11/RESULT.md). Global convergence unresolved; no automatic continuation. N001 remains parked.
