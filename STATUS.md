# Project state — 2026-12-03

Phase B0: repository bootstrap and historical research recovery. No original research campaign authorized yet.

- [x] Identify public source repositories, inspect default-branch trees and pin snapshots.
- [x] Inspect dedicated Collatz README (prior conversation), historical idea lists in math-research and articles, and portfolio summaries.
- [x] Locate MathematicaMathFun (correct repository name) and identify priority filenames.
- [x] Initial static triage of primary Wolfram scripts and notebooks in collatz-junk; preserve source references and record candidate claims. Batch B0-01: 8/25 research files read (excluding README and LICENSE); [notes](archive/B0-01-collatz-junk.md). Batch B0-02: all 21 .wls paths have initial dispositions (including 1 exact duplicate and 2 generic exclusions); [notes](archive/B0-02-collatz-junk.md). Batch B0-03: all four .nb paths received static input-cell dispositions; [notes](archive/B0-03-collatz-junk-notebooks.md). All 25 research paths now triaged; detailed reconstruction not complete.
- [ ] Inspect MathematicaMathFun priority files, then content-triage remaining files; notebooks/large files may need separate local extraction. Do not execute them. B0-04: 7/25 priority paths triaged (one exact cross-repository duplicate); [report](archive/B0-04-mathematica-collatz.md). B0-05: 17/25 priority paths triaged cumulatively (including one exact duplicate and two generic exclusions); [report](archive/B0-05-mathematica-grammar.md). Next: remaining eight priority scripts (discrete-alge, int-trans-logic, iteration_as_FSM, log-props, more_collatz_and_analysis, odd_even_odd_eq_proof, proofs_and_stuff, tick_tock), then non-priority relevance triage. Use bounded excerpts; persist summaries rather than carrying full notebooks in conversation.
- [ ] Review remaining relevant public article/portfolio sources and de-duplicate ideas across repositories.
- [ ] Complete historical provenance, coverage report and candidate campaign proposals; present to owner before activating campaigns.

The public snapshot manifest inventories default branches only, not all historical revisions. Private sources, if any, require separate nonpublic handling. No original code has been copied or run; initial Wolfram script and notebook triage is complete for collatz-junk. Scope is exclusively Collatz-related research. Unrelated material is excluded from extraction even if listed in the discovery manifest. Lean/Nix/toolchain and manuscript builds are deferred until needed. Initial repository license and ignore file retained unchanged.
