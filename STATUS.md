# Project state — 2026-12-03

Phase B0 COMPLETE. Owner explicitly authorized C01 and C02 with proposed initial budgets on 2026-12-03 local time. C01 and C02 complete at bounded scope. Owner explicitly authorized C03 with proposed initial budget on 2026-12-03 local. C03 complete at bounded scope; C04–C06 remain proposed only.

- [x] Identify public source repositories, inspect default-branch trees and pin snapshots.
- [x] Inspect dedicated Collatz README (prior conversation), historical idea lists in math-research and articles, and portfolio summaries.
- [x] Locate MathematicaMathFun (correct repository name) and identify priority filenames.
- [x] Initial static triage of primary Wolfram scripts and notebooks in collatz-junk; preserve source references and record candidate claims. Batch B0-01: 8/25 research files read (excluding README and LICENSE); [notes](archive/B0-01-collatz-junk.md). Batch B0-02: all 21 .wls paths have initial dispositions (including 1 exact duplicate and 2 generic exclusions); [notes](archive/B0-02-collatz-junk.md). Batch B0-03: all four .nb paths received static input-cell dispositions; [notes](archive/B0-03-collatz-junk-notebooks.md). All 25 research paths now triaged; detailed reconstruction not complete.
- [x] Initial path disposition and static text screening of MathematicaMathFun; compressed payloads and exhaustive semantic reconstruction remain unverified. Do not execute legacy files. B0-04: 7/25 priority paths triaged (one exact cross-repository duplicate); [report](archive/B0-04-mathematica-collatz.md). B0-05: 17/25 priority paths triaged cumulatively (including one exact duplicate and two generic exclusions); [report](archive/B0-05-mathematica-grammar.md). B0-06: all 25/25 priority paths triaged (21 substantive candidates, one exact duplicate, three exclusions/ambiguous); [report](archive/B0-06-mathematica-transforms.md). B0-07: 16/108 non-priority paths scanned (7 confirmed, 2 adjacent/parked, 7 no-direct-match); [report](archive/B0-07-mathematica-hidden-sources.md). B0-08: 32/108 non-priority paths scanned cumulatively (8 confirmed, 2 adjacent/parked, 22 no-direct-match); [report](archive/B0-08-mathematica-iteration-scan.md). B0-09: 48/108 non-priority paths scanned cumulatively (9 confirmed, 3 adjacent/parked, 36 no-direct-match); [report](archive/B0-09-mathematica-analysis-scan.md). B0-10: 64/108 non-priority paths scanned cumulatively (12 confirmed/related, 3 adjacent/parked, 49 no-direct-match); [report](archive/B0-10-mathematica-general-scan.md). B0-11: 85/108 non-priority paths dispositioned cumulatively (13 confirmed/related, 4 adjacent/parked, 63 no-direct-match, 5 exact duplicate pointers pending canonical relevance); [report](archive/B0-11-mathematica-step-selector.md). B0-12: 101/108 non-priority paths dispositioned (16 confirmed/related, 4 adjacent/parked, 74 no-direct-match, 5 duplicate pointers, 2 administrative); [report](archive/B0-12-mathematica-small-files.md). B0-13: all seven large canonical files fetched and screened, no confirmed direct matches; [report](archive/B0-13-mathematica-large-files.md). Overall 133/133 paths dispositioned; 108/108 non-priority (16 confirmed/related, 4 adjacent/parked, 81 no-direct-match, 5 duplicate pointers, 2 administrative). All duplicate pointers have canonical dispositions. Negative scans provisional; compressed payloads not decoded. Use bounded excerpts; persist summaries rather than carrying full notebooks in conversation.
- [x] Review remaining relevant public article/portfolio sources and reconcile overlapping idea-list statements. B0-14: math-research README, all 14 portfolio Markdown files and nine selected article texts screened; H009–H012 overlapping idea statements reconciled; no new family. [Report](archive/B0-14-article-portfolio.md). B0-15: 16 additional canonical article texts screened (no direct matches), two exact duplicates, 51 derivative/alternate artifacts and 25 administrative paths dispositioned without independent inspection. All 103 article paths now dispositioned. [Report](archive/B0-15-article-coverage.md). B0-16: consolidated coverage (286 paths in five pinned snapshots) and all 19 approach IDs crosswalked into six overlapping themes; [synthesis](archive/B0-16-historical-synthesis.md).
- [x] Consolidate historical provenance, coverage and approach synthesis (B0-16).
- [x] B0-17: draft bounded candidate campaign proposals; [portfolio](campaigns/PROPOSALS.md). All bootstrap acceptance items complete. Subsequent campaign authorizations recorded in the campaign-specific sections below.

The public snapshot manifest inventories default branches only, not all historical revisions. Private sources, if any, require separate nonpublic handling. No original code has been copied or run; initial Wolfram script and notebook triage is complete for collatz-junk. Scope is exclusively Collatz-related research. Unrelated material is excluded from extraction even if listed in the discovery manifest. Lean/Nix/toolchain and manuscript builds are deferred until needed. Initial repository license and ignore file retained unchanged.

## Active work

- [x] C01: [result memo](campaigns/C01/RESULT.md), [plan](campaigns/C01/PLAN.md). Deductive notes and finite audit complete; exact CPU/RSS unmetered; no global theorem claimed.
- [x] C02: [final result](campaigns/C02/RESULT.md), [plan](campaigns/C02/PLAN.md). Locked Rust/Nix CI and bounded comparison passed: 102718 pairs, zero mismatch, 9880032 logical transitions. No further C02 computation authorized.

C01 audit executed twice in V8 (first wall time 336 ms; second 345 ms); exact CPU/RSS metering unavailable. C02 complete; native and pinned Nix CI passed, including locked Cargo and bounded comparison. Exact cumulative setup/test CPU/RSS not metered. No Lean toolchain or manuscript commissioned.

## Completed campaign C03

- [x] C03: [final result](campaigns/C03/RESULT.md). Historical suffix reconstruction falsified by six exceptions; A/B held-out savings; empty learned dictionary explained by first-rule barrier. Conservative ledger 4949997/5000000. No further C03 runs authorized.

## Completed campaign C04

- [x] C04: [final result](campaigns/C04/RESULT.md), [full aggregate](campaigns/C04/results.json). 8000/8000 reached, exact controls passed, 910329/10000000 transitions. Fitted valuation improvement reverses on novel unique odd states; 90.9712% shared train/test source visits. No further C04 runs authorized.

## Completed campaign C05

- [x] C05: [final result](campaigns/C05/RESULT.md), [grid](campaigns/C05/grid.json), [visualization](campaigns/C05/grid.svg). Map audit, local analytic proofs, literature attribution and one bounded 16384-point diagnostic complete; 30204 computed grid images. Integer basin bridge remains open. No further grid runs authorized.

## Completed campaign C06

- [x] C06: [final result](campaigns/C06/RESULT.md), [operator proofs](campaigns/C06/02-operators.md), [stopping-time transforms](campaigns/C06/03-stopping-times.md), [literature comparison](campaigns/C06/literature-crosscheck.md). All four stages complete. Exact full-disk spectral obstruction and survival/strong ell-one bridges; global arithmetic limit open. No optional matrix needed or run; no numerical budget used.

## First-generation portfolio complete

B0 and C01–C06 complete at authorized bounded scopes. No unfinished authorized work remains. New campaigns, further experiments or papers require explicit owner direction. Do not continue automatically. No universal Collatz proof or novelty claim.

## Second-generation roadmap (planning only)

- [x] Owner authorized drafting a second-generation roadmap on 2026-12-04 local. [Roadmap](campaigns/phase-2/README.md), [execution guidelines](campaigns/phase-2/GUIDELINES.md), and nine individual C07–C15 proposals complete.
- All C07–C15 are PROPOSED / PARKED. No execution, experiments, proof formalization, toolchain installation or manuscript drafting authorized. No unfinished authorized work remains; stop until explicit campaign selection.

## Deferred owner-proposed approach — 2026-12-06

- [N001 — Iterated Taylor coefficients and continuous iteration](registry/approaches.md#n001--iterated-taylor-coefficients-and-continuous-iteration) recorded for future investigation. PARKED; no campaign, budget, experiment or automatic continuation authorized. Existing campaign closures and parked proposals are unchanged.

## Residual generating function intake — 2026-12-06

- N002 recorded and linked to [C11 residual-first proposal](campaigns/phase-2/C11/RESIDUAL-PROPOSAL.md). Collatz-specific research is canonical in this repository, general methodology in [ZET-0100](https://github.com/sguzman/zetesis/blob/main/problems/ZET-0100/PROBLEM.md). C06 already contains weighted survival equivalences; do not duplicate its completed work. All campaigns remain parked or completed. Next suggested owner decision: approve C11 residual-first scope and bounded ceiling; no execution yet.

## C11 residual-first activated — 2026-12-06

Owner selected C11, on High. [Activation and queue](campaigns/phase-2/C11/ACTIVATION.md), [architecture](campaigns/phase-2/C11/01-architecture.md). R01 complete; R02 ready upon Medium continuation. Analytic-only bounded scope; optional numerical ceilings not explicitly approved, no experiments or toolchain authorized. Original C11 Dirichlet variant and all other phase-2 proposals remain deferred. No duplicate work in Zetesis. Prior B0/C01–C06 closure intact. No new checked proof or novelty claim. Next: audit recurrence, controls and literature.

2026-12-06 — C11 R02 complete: exact killed recurrence, first-hit polynomial layers j=0..9, bivariate boundary relation and reduced/uncompressed literature comparison archived. R03 ready. No numeric experiment or machine proof; primary full text inaccessible. See campaigns/phase-2/C11/02-recurrence-audit.md.

2026-12-06 — C11 R03 complete: exact finite-dimensional linear realization, fixed residue-mass closure and geometric norm contraction obstructions; sufficient one-step residue refinement. Corrected R02 E_9 omission of z^85. R04 ready. No experiment, Lean verification or novelty claim. See campaigns/phase-2/C11/03-closure-obstructions.md.

2026-12-06 — C11 R04 complete: weight-dependent rate equivalences, exact polynomial-weight norm, monotone-weight obstruction, dyadic decomposition and minimum-failure congruence archived. No noncircular vanishing upper bound. R05 final synthesis ready; no numeric run or Lean proof. See campaigns/phase-2/C11/04-survival-bounds.md.

## C11 residual-first closure — 2026-12-06

All R01–R05 complete; [final result and claim audit](campaigns/phase-2/C11/RESULT.md). Bounded acceptance met by exact identities, geometric tail error and precise closure/weight obstructions. No vanishing residual bound or Collatz proof; no machine check or numerical experiment. Original broader C11 scope, N001 and all other phase-2 campaigns remain parked. No active authorized work. Stop until explicit new authorization.
