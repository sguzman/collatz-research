# C01-03 — Bounded independent arithmetic cross-check

Date: 2026-12-03 local. Status: PASS for specified finite scope. The [audit script](audit.js) compares direct integer stepping with affine endpoint formulas and predicted residue-class counts from [C01-01](01-map-and-words.md); inverse formulas from [C01-02](02-inverse-cycles-axioms.md) are compared with independently collected forward edges. Run: node campaigns/C01/audit.js (no dependencies). Executed in a hosted JavaScript V8 isolate; Rust/Nix absent in the local execution environment. This small audit is separate from the authorized C02 Rust/Nix substrate, which remains pending.

## Actual results

| Check | Count |
|---|---:|
| starts | 10000 |
| max_word_length | 16 |
| shortcut_words | 131071 |
| standard_words | 131071 |
| standard_admissible | 6763 |
| standard_impossible | 124308 |
| shortcut_unobserved | 84688 |
| standard_unobserved | 98 |
| prefix_endpoint_checks | 340000 |
| inverse_target_checks | 20000 |
| first_hit_checks | 5 |

No assertion failures in either of two executions of the same script. First run measured 336 ms elapsed; persistence run measured 345 ms elapsed. These are wall-clock measurements, not CPU accounting. Peak process memory and CPU time are not exposed by the isolate; typed-array count storage is approximately 1 MiB, and the remaining data structures are bounded by the stated word/start limits. Compliance with the exact CPU/memory ceilings was not independently metered; no large compute work undertaken.

## Interpretation and boundaries

All words of lengths 0 through 16 were enumerated separately for T and S; counts include the empty word. Observed direct-prefix counts match predicted class cardinalities among starts 1..10000. Unobserved admissible words are not disproved or experimentally witnessed: their residue class has no positive representative in the tested start interval. The shortcut residue mapping was checked for uniqueness at each length. Endpoint comparisons cover both maps and all 17 prefix lengths per start, including zero. For inverse checks, both target and predecessor start are limited to 1..10000, so predecessor completeness outside that range is deductive only. Odd-only inverse and general cycle characterizations remain deductive, not exhaustively tested. Five first-hit edge cases were checked, not every start's full orbit. No unbounded cycle search or Lean proof.

Numeric arithmetic is exact within these chosen limits: even the all-odd formal word has a=3^16, b≤3^16−1, d≤2^16 (for shortcut c=3^16−2^16); products with starts ≤10000 or modular inverse <65536 remain below 2^53. This is not an arbitrary-precision general trajectory tool. No historical code was executed. See [results.json](results.json) for machine-readable counts.

Next: C01-04 result memo and handoff to C02. No new campaign activated.
