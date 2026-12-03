# B0-02 — Remaining Collatz Junk Wolfram scripts
Date: 2026-12-03. Static inspection; no original code executed. Historical source revision: dda1f9378e927c342f632f3a55a7f69828764f4f. These are assistant descriptions of historical experiments, not validated mathematical results. Review level: targeted source excerpts and static triage, not complete line-by-line verification.

| Source (immutable path) | Collatz-related content and disposition |
|---|---|
| [a_collatz_cached.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/a_collatz_cached.wls) | Memoized parity-word windows, tallies, ranking by length×frequency and (length−1)×frequency; H005/H016. |
| [collatz_but_i_give_up_for_now.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_but_i_give_up_for_now.wls) | Odd-part factorization and fractional base-2 logarithm along trajectories from 27 and 9780657630; signs of successive differences; H008/H019. Also parity motifs and affine iterates. |
| [collatz_but_its_unsolvable.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_but_its_unsolvable.wls) | Piecewise absorbing map, repeated (3x+1)/2, empirical bigram frequencies, factorization and logarithmic phase; H006/H008/H019. Filename is not an undecidability result. |
| [collatz_cached.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_cached.wls) | Memoized single-step evaluations and Mathematica definition introspection; H016. |
| [collatz_e_o_complete_grammar.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_e_o_complete_grammar.wls) | Recursive lexeme replacement, overlapping substring counts, ranking and expansion of composite rules; H005. Lines 272–432 especially useful. |
| [collatz_i_think.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_i_think.wls) | Correctly oriented cosine selector at lines 308 and 365, affine branch composition, ratio and limit expressions at 372–394; H001/H002/H019. |
| [collatz_running_out_of_ideas.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_running_out_of_ideas.wls) | Identical Git blob to collatz_i_think.wls (b15fd2f4fb2ab10a09076a488141645813c190f6); counted as duplicate, not another discovery. |
| [collatz_most_explanative_grammar_rules.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_most_explanative_grammar_rules.wls) | Candidate regex-like parity language, even-run lengths and hierarchical compression; speculative modified maps (lines 80–218) not established as equivalent; H005/H017/H019. |
| [collatz_template.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_template.wls) | Reusable absorbing trajectory and grammar template; exact blob also present in MathematicaMathFun/wls/collatz_template.wls; H005/H016. |
| [collatz_why_are_we_here.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_why_are_we_here.wls) | General affine iteration formula and cosine parity selectors; H001/H002. |
| [collatz_with_more_caching.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_with_more_caching.wls) | Memoized orbit generation and cached partial output containing unevaluated recursive tail; H016. Do not treat displayed tally with unresolved symbol as complete. |
| [recursion-limimt.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/recursion-limimt.wls) | One-line generic recursion setting, no standalone Collatz idea; excluded from research extraction. |
| [testing-caching.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/testing-caching.wls) | Fibonacci timing example, not Collatz-specific; excluded from research extraction. |

## Recovered distinctions

- Dyadic phase: the historical expression is fractional log2 of the odd part of the positive integer, equal mathematically to fractional log2 of the integer itself. Even steps preserve this phase; odd steps may change it. This is an editorial observation about the expression, not a newly commissioned proof campaign. Floating-point computation near boundaries needs care. Preserve the original plots and intended interpretation separately.
- Parity-language research has at least three encodings: raw e/o words, a hierarchy of replacement symbols, and lengths of even runs between odd symbols. The regex candidates are hypotheses, not a proven characterization of terminating orbits. A grammar describing observed terminating trajectories cannot by itself establish termination.
- The correctly oriented cosine blend is already present in collatz_i_think.wls; the reversed blend noted in B0-01 belongs to a different historical file. Preserve both variants rather than attributing a correction to the assistant.
- The cached partial sequence is evidence of a computational limitation in the historical session, not a divergent orbit.
- No unrelated geometry, Fibonacci, or general programming experiments imported.

## Coverage

All 21 .wls paths now have an initial disposition (8 previously read, 12 newly fetched, one exact duplicate identified via blob hash). Four .nb paths remain pending static notebook inspection. Some large script outputs were sampled or summarized rather than examined exhaustively; detailed reconstruction and claim verification remain deferred. Next: notebook triage, then MathematicaMathFun Collatz-specific scripts. Source manifest remains an inventory, not a relevance certification.
