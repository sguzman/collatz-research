# C01 — Result and handoff

Date: 2026-12-03 local. Disposition: COMPLETE at the approved finite-audit scope; computational checks passed. No solution of the Collatz conjecture or novelty claim.

## Deliverables and evidence

- [Map conventions and finite words](01-map-and-words.md): deductive equivalences for first-hit behavior, exact chronological affine composition, prefix parity congruences, unique residue classes for shortcut words, and standard finite-word realizability iff no consecutive odd symbols.
- [Inverse and cycle audit](02-inverse-cycles-axioms.md): exact inverse branches, affine fixed-point criterion with admissibility, eventual power-of-two target and counterexamples to historical parity axioms.
- [Independent finite audit](03-bounded-audit.md), [code](audit.js), [counts](results.json): starts 1..10000, lengths 0..16, 262142 word classifications across T and S, 340000 affine endpoint comparisons, 20000 restricted inverse comparisons, five first-hit examples. Two runs passed, 336 and 345 ms wall time. Exact CPU/RSS not metered. The 6,763 admissible standard words include 98 not witnessed in the tested interval; mathematical realizability is not empirical coverage.
- Historical motivation and provenance are preserved in the linked notes and B0 archive. No historical scripts executed.

## Acceptance and boundaries

Map conventions and encodings are explicit; claimed identities have elementary deductive arguments or identified gaps; finite coverage is recorded. The authorized audit scope is complete and no additional C01 computation is planned. Precise resource compliance cannot be certified from the hosted isolate; the measured wall times and bounded data structures are recorded instead. No Lean verification, independent peer review, exhaustive cycle search or global termination proof. Odd-only inverse formulas and general cycle criteria were not exhaustively tested. Arbitrary infinite parity itineraries need not correspond to an ordinary positive integer.

## C02 handoff

Use unrestricted T and distinguish first-hit and fixed-length modes. For first hit check time zero and the last allowed step. For every successful step record the parity of its input; terminal-inclusive encoding is a separate view. Overflow/cap cannot be interpreted as divergence. Keep standard and shortcut conventions distinct; weighted shortcut steps are not raw shortcut iteration counts. C02 should not reuse the finite JS audit's fixed-size arithmetic assumptions. Use checked integer arithmetic and explicit failure, an independent reference implementation, and cache only verified completed suffixes. C03–C06 remain unapproved.

Open research questions (parked): stronger arithmetic constraints on *terminating* words, rigorous transfer from grammar statistics to integer dynamics, and exclusion of nontrivial cycles or unbounded orbits. These are not acceptance obligations for C01.
