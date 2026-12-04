# C04 — Final research result

Date: 2026-12-04 local. COMPLETE at approved bounded scope. No new orbit execution in this synthesis. All claims below are either elementary deductive observations or explicitly finite descriptive results. No universal termination or novelty claim.

## Evidence trail

- [Historical metric reconstruction](01-metrics.md): eight primary sources, pinned revision/path/blob/line anchors, unresolved C normalization, unspecified Markov law and wavelet defaults.
- [Predeclared protocol](02-design.md): fixed split, exact phase comparisons, conditional parity and valuation surrogates, controls, shared-tail sensitivity and resource constraints.
- [Implementation checkpoints](03A-implementation.md), [models and controls](03B-models.md), [runner](03C-runner.md), [verification](03D-execution.md).
- Build run 47369608229: 11/11 pure tests passed, pinned Rust 1.95.0, release compile successful.
- [Verified results](03E-results.md), [full 36-section aggregate](results.json): one-shot run 47378918206, tested commit e9ab4072cb35a44499c28ef605bd7a72d10520e0, job145201399472; completion and exit0 verified. Independent aggregate consistency checks documented there.

## 1. Exact phase vs growth (deductive)

Write n=2^k(1+D), k=floor(log2 n), 0<=D<1. Phase phi=log2(1+D). For a positive u128, M=n*2^(127-k) gives an exact integer order key, with no representational overflow. M(n/2)=M(n) for even n; hence neither phase nor D can detect a single even step's contraction. If n is odd >1, y=3n+1 and k(y)-k(n) is 1 or 2. Then phi(y)-phi(n)=log2(3+1/n)-(k(y)-k(n)), positive in the first case and negative in the second. Phase decrease can therefore accompany actual growth. Example 3->10 grows while normalized mantissa decreases from 1.5 to 1.25. A phase-only monotone descent certificate cannot follow directly from these observations.

Numerical results: 80 naive floating floor errors among 382 deliberately adversarial boundary fixtures, 74 rounded-to-one phases; separately stable endpoint distances remained positive as required. Exact ordering avoids these errors. All 574253 executed even primary edges passed invariance; maximum odd phase/log identity residual 3.33e-16. Historical C displacement remains unresolved; D is a new reparameterization of phase, not an independent predictor.

## 2. Statistical evidence and dependence

Train and test each reached 1 for all 4000 predeclared starts (425675 and 433448 executed transitions). This is a finite stratified block sample, not all integers up to 100000. No censoring in this sample. Mean first-hit time 106.41875 / 108.362. Survival tables and reached histograms preserved.

Structural even-row parity baseline P(next odd|even)=1/2 is close to fitted 0.502379974. Visit-weighted even-row test log loss improves from 1 to 0.999965786 bits; novel-state even-row loss increases to 1.000025309; per-start mean loss increases to 1.000339991. Second-order fit does not outperform first-order fit on identical eligible contexts (even-row 0.999973785 vs 0.999965435). No evidence here that an additional previous parity supplies useful out-of-sample predictive structure under the specified models.

Valuation geometric baseline vs train-fitted model: held-out visit-weighted 1.976317253 -> 1.964028002 bits (improvement 0.012289251, about 0.622%). Across all ten test magnitude bands the fitted model improves (fitted minus baseline range -0.019834555 to -0.007368813 bits). Yet on 9048 novel unique odd source states the direction reverses: 1.983421751 -> 1.997242558 bits (worsening 0.013820808, about 0.697%). Brier agrees. Novel mean valuation 1.999115827 vs geometric mean2; visit-weighted test mean1.985131378. The geometric baseline is the better of these two on this particular novel-state sensitivity sample, not proven optimal.

Held-out visits 433448, 394313 already-seen source visits (90.9712%); unique test source states50110, shared24977, novel25133. Training and test are disjoint starts, not disjoint edge observations. Novel-state sensitivity simultaneously changes weighting and excludes shared states; cannot attribute score reversal uniquely to shared-tail leakage or deduplication without a separate factorial comparison. Novel states also are not an iid or uniform residue sample. No significance claims. The frozen fitting protocol and all negative results preserved. No tuning or extra runs.

## 3. Terminal identities and candidate descent criterion (deductive)

For a standard first-hit path n=x_0,...,x_tau=1 with e executed even and o executed odd steps, exact telescoping log growth yields

    e = log2(n) + o*log2(3) + sum_{odd sources x} log2(1+1/(3x)).

For a completed path, every odd source's successor is followed by exactly K=v2(3x+1) even halvings before the next odd state (possibly terminal 1); the initial even run has v2(n) steps. Thus e=v2(n)+sum K. This identity also holds for n=1 with all zero terms. On the stored corpus e-sum K=4000 (train) and 4007 (test), the aggregate initial-even-run contribution inferred from completed paths. EO count equals OE count plus number of even starts (positive even starts end at odd 1); observed EO-OE=2000 on both splits. OO is structurally impossible. Consequently pooled parity statistics and terminal valuation averages are linked by endpoint constraints, not evidence of independent random steps.

For the odd-only iteration U(x)=(3x+1)/2^K, let x_i be the successive odd states, x_i>=3 for i<m (before hitting1). Exactly

    log2(x_m/x_0) = sum_{i<m} log2(3+1/x_i) - sum_{i<m} K_i.

Because x_i>=3, log2(3+1/x_i)<=log2(10/3)<2. A sufficient finite-prefix descent condition is sum K_i > m*log2(10/3); in particular sum K_i>=2m suffices. If every odd start greater than1 has such a finite prefix or reaches1, strong induction (and initial removal of powers of2) gives termination. This is a conditional criterion, not established universal coverage. An infinite positive nonterminating odd sequence cannot have liminf average K>log2(10/3), since the displayed bound would force x_m below1. No demonstrated lower bound on all such paths. Geometric surrogate E[K]=2 and negative sampled drifts do not supply that missing universal hypothesis. Sharper bounds could exploit the exact positive correction term; no further campaign authorized.

The uniform residue controls are separate from first-hit data: all 4096 length12 shortcut parity words appear exactly once and all prefixes uniform, and odd residues modulo256 produce the geometric bins [64,32,16,8,4,2,1,1]. In general exactly one odd class modulo2^(k+1) has valuation k (3 invertible modulo the power of2). This proves the residue-law count, not its applicability to deterministic orbit sampling.

## 4. Signal and multiscale findings

Observed width2/4/8 parity-word support sizes3/8/55 match the counts of binary words avoiding OO (Fibonacci recurrence from appending E or O). All such words observed at these widths in the finite sample; not an asymptotic language theorem. Width16/32 use only first40 starts per split, so plug-in entropy per symbol cannot be interpreted as an entropy-rate decline across widths. For the structural Markov surrogate only, stationary parity weights2/3 even and1/3 odd give entropy rate2/3 bits per standard step; this is a model property, not deterministic orbit entropy.

G97 fixed signal comprises120 distinct integer values, so empirical state-value entropy is exactly log(120) in chosen base; this statistic measures multiplicity, not temporal predictability. First zero at index119, parity entropy0.948078244 bits. Explicit padded Haar energy conservation relative residual7.03e-16. Original Mathematica basis/coefficients not recovered. Optional log-signal transform and seed27 plot omitted; seed27 reference fixture checked.

## 5. Closure and limitations

Total charged transitions910329/10000000 (9.10329%); all planned primary comparisons complete, so stop despite remaining budget. Experiment process user0.14s, system0.00s, wall0.15s, peak RSS7136KiB, actual compact aggregate below100MiB. Build/setup resources not separately metered; stdout file-size limit not applicable to pipes, actual log size checked. No historical large seed outside range executed, no old campaign reruns. All elementary deductive statements above are unformalized; no Lean artifact or paper requested. Statistical results not independent replication or proof of convergence.

C05 analytic and complex extensions recommended next, under original proposal only after explicit owner authorization; C06 also proposed. No unfinished C04 work. Medium sufficient for routine tasks; recommend High for defining complex extensions, domains, and bridge lemmas.
