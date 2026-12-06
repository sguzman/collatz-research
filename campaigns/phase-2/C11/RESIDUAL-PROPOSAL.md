# C11 extension — start-index residual generating function

**Proposed / parked; named scope and budget approval required before research execution.** Owner requested preservation and expressed interest in pursuing the residual generating function on 2026-12-06. This file is planning only. No new experiment or proof campaign activated. C11 remains the canonical home, rather than creating a competing campaign or reopening C06.

General method: [ZET-0100](https://github.com/sguzman/zetesis/blob/main/problems/ZET-0100/PROBLEM.md); logical conditional algebra: [ZET-0099](https://github.com/sguzman/zetesis/blob/main/problems/ZET-0099/PROBLEM.md). Collatz-specific research stays in this repository; Zetesis maintains general methodology and links.

## Starting point and overlap

Use standard uncompressed T and first hitting time tau of 1, including tau(1)=0. Define B_t(n)=1_{tau(n)>t} and G_t(z)=sum_{n>=1} B_t(n) z^n for |z|<1. B_t decreases pointwise; dominated convergence yields G_inf, with nonnegative 0/1 coefficients. At each fixed real r in (0,1), G_inf(r)=0 iff Collatz; otherwise a failing n contributes at least r^n. First nonzero coefficient identifies least failing start. Truncation at N has absolute error at most |z|^(N+1)/(1-|z|); finite t also contains unresolved eventual hits. At t=0, G_0(z)=z²/(1-z). These are elementary candidate derivations, not a new claim of novelty or a solution. C06 already established positive full-support weighted survival equivalence for zeta weights, finite-error bounds, and a spectral obstruction in the unweighted killed operator. Geometric weighting and indexing by starting integer are a specialization/representation change; the substantive question is a stronger bound or structural identity with independently provable consequences.

## Proposed bounded investigation, not approved for execution

1. Audit C06 and C01 conventions and targeted prior literature on Collatz survival/predecessor generating functions, parity vectors and functional equations. Distinguish start-index variable z from C11's time-discount variable.
2. Derive exact G_{t+1} identities from even and odd predecessor classes, with the absorbing first-hit boundary. Investigate root-of-unity filters and composition/dilation on residue-class generating functions; track branch feasibility and congruences rather than assuming independent parity. Test identities against hand-worked controls and simple nonterminating maps.
3. Identify whether any recurrence closes in a useful finite representation, or record a precise closure obstruction. Seek noncircular certified inequalities for G_t(r) or a norm tending to zero; compare weights and existing C06 barriers. No assumption that finite coefficient observations or analytic extension away from integers implies global termination.
4. Optional one bounded exact diagnostic only if needed: use the existing C11 ceilings (45 CPU-min, 1 GiB RAM, 100 MiB output, n<=100000, t<=1024, <=5M transitions; three fixed evaluation parameters at most). Prefer exact integer/rational coefficients and rigorous geometric tails; distinguish true hits, unresolved starts, overflow and spatial exits. No GPU. No old experiment reruns. Resource ceilings are proposed, not approved allocations.
5. Conclude with audited identities and one useful independently justified estimate or documented obstruction/failure; no proof claim from reformulation or finite data, no automatic follow-on. Record evidence and remaining arithmetic gap.

Activation proposal: C11 residual-first scope, High for conceptual design and literature audit, Medium for bounded implementation after explicit owner approval. C07–C10 and C12–C15 remain parked, and N001 remains a separate parked Taylor-coefficient approach. Existing C11 Dirichlet-series questions are preserved; do not silently broaden the residual-first run to all proposals.

## Current disposition — 2026-12-06
Owner selected this scope. Superseded for execution status by [ACTIVATION.md](ACTIVATION.md); analytical-only, proposed numerical ceilings not yet approved. R01 architecture complete.

## Final disposition — 2026-12-06
Residual-first analytical scope complete and closed; [final result](RESULT.md). No further execution authorized. Original broader Dirichlet-series scope remains deferred.
