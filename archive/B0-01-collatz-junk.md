# B0-01 — Primary source reading: Collatz Junk

Date: 2026-12-03. Static reading only; no legacy code executed. The following are assistant interpretations of historical files, not claims of new results or global novelty. Original sources remain unchanged at revision dda1f9378e927c342f632f3a55a7f69828764f4f. No source text has been migrated wholesale.

- [collatz.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz.wls)
- [collatz-seq.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz-seq.wls)
- [collatz-full-seq.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz-full-seq.wls)
- [collatz-grammar.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz-grammar.wls)
- [real-collatz.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/real-collatz.wls)
- [collatz_grammar_analysis_via_vector_space.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_grammar_analysis_via_vector_space.wls)
- [collatz_ratio_measure.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_ratio_measure.wls)
- [collatz_alternative_to_trig_clock.wls](https://github.com/sguzman/collatz-junk/blob/dda1f9378e927c342f632f3a55a7f69828764f4f/notes/collatz_alternative_to_trig_clock.wls)

## Extracted observations

- H001/H016: collatz.wls and collatz-seq.wls use a positive-integer map absorbing at 1, unlike the standard 1→4→2→1 cycle. Recursive sequence generation terminates at 1 and memoizes results; it is not a termination proof. collatz-full-seq.wls also gives affine formulas for repeated even and odd branch maps, independently of whether a parity itinerary is admissible.
- H005/H006: collatz-grammar.wls and collatz-full-seq.wls generate sliding windows of a parity word from start 93571393692802302, tally repeated windows and rank candidate replacements by frequency and length or symbol weight. The grammar script appears to mix C-indexed symbols and e/o weights; do not assume executable correctness. Overlapping occurrences are not necessarily realizable as disjoint replacements; raw frequency is not a compression certificate.
- H005/H018: collatz_grammar_analysis_via_vector_space.wls records a multi-level lexeme hierarchy, including eoeoe→alpha, eoe→beta, alpha o→gamma, ee→delta, beta beta→zeta and further composites. It ranks motifs by (length−1)×frequency and studies affine compositions, factorization and powers of two. Most cells are represented as comments in the exported script. The title alone does not establish a developed vector-space theorem. Preserve actual ordering of replacement and composition when reconstructing.
- H002: collatz-full-seq.wls defines tick(x)=(1+cos(pi x))/2 and tock=1−tick. real-collatz.wls contains apparent syntax/typing issues. collatz_alternative_to_trig_clock.wls explores complex iterates and exponential/parity alternatives, but the displayed blend assigns the odd branch to tick and even branch to tock, reversing ordinary parity on integers. Do not silently repair the historical expression; any corrected version must be separately labeled.
- H006/H019: collatz_ratio_measure.wls compares even/odd symbol counts, raw and compressed tallies, and ranks ratios across ranges up to 10000. Its parity encoding includes the terminal 1; a step-count ratio must distinguish the terminal symbol from executed steps. The historical script contains a hardcoded tally 1304 even and 788 odd; not independently reproduced or confirmed for a particular input.

## Intake disposition

Eight files read in full as text. No mathematical result accepted. Next batch: remaining collatz-junk scripts, then notebook extraction, then MathematicaMathFun priority files. Maintain a coverage ledger and preserve exact source anchors. Do not activate research campaigns until the owner directs it.
