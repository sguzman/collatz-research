# C03-01 — Historical dictionary reconstruction

Date: 2026-12-03 local. Primary pinned sources reopened, no legacy scripts executed. [Machine-readable registry](dictionaries.json). Source revision f8cd2d6bd96ec6e356c4067e959504919bccf427. Greek names transliterated solely for identifiers, case preserved. Ordered application is part of the definition.

The original collatzseq recurrence in enough_grammars_for_now.wls lines 1–23 ends with {1}; parity mapping therefore includes the terminal o, not an extra executed odd branch. Same convention in collatz_log_stuff.wls and more_collatz_and_analysis.wls. Historical seed 93571393692802302 is explicit; no execution or training use authorized outside the separate historical-seed allowance. All primary corpus runs remain pending.

## Explicit dictionaries

### fixed-nine

[Source](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/enough_grammars_for_now.wls) lines 376–396, 830–861; blob `74dc350cf0645eededfa4849e44e66356e6300ea`. explicit nine-rule list; strongest candidate for unresolved Out[55] suffix test, not proven identical.

| Symbol | Ordered RHS | Expanded word | Formal affine (a n+b)/d |
|---|---|---|---|
| alpha | e o e o e | eoeoe | (9n+10)/8 |
| beta | e o e | eoe | (3n+2)/4 |
| gamma | alpha o | eoeoeo | (27n+38)/8 |
| delta | e e | ee | (1n+0)/4 |
| zeta | beta beta | eoeeoe | (9n+14)/16 |
| A | e gamma | eeoeoeo | (27n+76)/16 |
| B | e alpha | eeoeoe | (9n+20)/16 |
| F | e beta | eeoe | (3n+4)/8 |
| G | e zeta | eeoeeoe | (9n+28)/32 |

### fixed-ten

[Source](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/enough_grammars_for_now.wls) lines 925–936; blob `74dc350cf0645eededfa4849e44e66356e6300ea`. explicit ordered list; independently corroborated in collatz_log_stuff.wls and more_collatz_and_analysis.wls.

| Symbol | Ordered RHS | Expanded word | Formal affine (a n+b)/d |
|---|---|---|---|
| alpha | e o e o e | eoeoe | (9n+10)/8 |
| beta | e o e | eoe | (3n+2)/4 |
| gamma | alpha o | eoeoeo | (27n+38)/8 |
| delta | e e | ee | (1n+0)/4 |
| zeta | beta beta | eoeeoe | (9n+14)/16 |
| A | e gamma | eeoeoeo | (27n+76)/16 |
| B | e alpha | eeoeoe | (9n+20)/16 |
| F | e beta | eeoe | (3n+4)/8 |
| G | e zeta | eeoeeoe | (9n+28)/32 |
| T | delta e o | eeeo | (3n+8)/8 |

### alpha-beta-gamma

[Source](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/collatz_log_stuff.wls) lines 105–213; blob `4a229b3e5d4e81c47ceff4e81d2f032d41a4030a`. explicit three-rule composition and historical slopes.

| Symbol | Ordered RHS | Expanded word | Formal affine (a n+b)/d |
|---|---|---|---|
| alpha | e o e o e | eoeoe | (9n+10)/8 |
| beta | e o e | eoe | (3n+2)/4 |
| gamma | alpha o | eoeoeo | (27n+38)/8 |

### ab

[Source](https://github.com/sguzman/MathematicaMathFun/blob/f8cd2d6bd96ec6e356c4067e959504919bccf427/wls/more_collatz_and_analysis.wls) lines 30–98; blob `e0c02d6dfbd7935906b3f3111dd0a791952d6f97`. local symbol namespace, independent of fixed dictionaries.

| Symbol | Ordered RHS | Expanded word | Formal affine (a n+b)/d |
|---|---|---|---|
| A | e o e | eoe | (3n+2)/4 |
| B | A o | eoeo | (9n+10)/4 |

Affine labels are assistant-derived by C01 recurrence, not historical results; formal action requires actual parity admissibility. Terminal-inclusive final token must not be evaluated as an executed branch unless the terminal marker is removed after expansion or tracked separately. Historical slope-only weights alpha=9/8, beta=3/4, gamma=27/8; independent A/B slopes 3/4,9/4. Offsets distinguish order and cannot be discarded.

## Suffix provenance and test separation

The explicit nine-rule list immediately precedes the invocation using Out[55] (lines 376–396); later explicit nine-rule applications appear at 830–861. The searches at 889–919 use Out[55] and compare the last three symbols with {delta,e,o}; the source does not bind Out[55] to a stable named value. Nine rules are the strongest source-supported reconstruction, not confirmed exact Mathematica output history. Test it as a labeled reconstruction; count length<3 separately. The explicit ten-rule list at 925–936 adds delta e o→T, so testing for unchanged delta,e,o after that rule would conflate different grammars. Report both variants independently; do not claim the ten-rule run reproduces Out[55].

## Next

Implement ordered nonoverlapping replacement with recursive expansion, exact affine checks and symbol-budget ledger. Compare historical terminal-inclusive versus executed-step words. Freeze learned dictionary before held-out evaluation. No corpus execution in this batch; derived labels need independent checks. No novelty or proof claim.
