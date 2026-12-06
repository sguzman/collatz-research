# Second-generation Collatz research roadmap

Prepared 2026-12-04 at owner request. **Planning complete; every new campaign parked and unapproved for execution.** The first generation (B0, C01–C06) ended at [f7ca066](https://github.com/sguzman/collatz-research/commit/f7ca06612437079881c0834219fe7ba8f2b37979); those closures and original budgets are preserved. This roadmap is intentionally more ambitious but modular, not a promise of a solution. The owner may never activate any proposal and the roadmap remains useful.

## Starting point

- [C01](../C01/RESULT.md): exact parity/affine/inverse foundation; finite admissibility not infinite integer realization.
- [C02](../C02/RESULT.md): reusable checked Rust substrate, 102718 paired comparisons; no further original-budget runs, checked u128 not arbitrary precision.
- [C03](../C03/RESULT.md): compression depends on representation; first greedy fixed-width rule cannot strictly save bits; arithmetic descent is separate.
- [C04](../C04/RESULT.md): shared-tail sensitivity reverses valuation advantage; weighting and exclusion confounded; residue-law probabilities are not orbit laws.
- [C05](../C05/RESULT.md): integer-cycle attraction, infinitely many noninteger fixed points, nonunique analytic extensions, unresolved integer basin inclusion.
- [C06](../C06/RESULT.md): exact full unit-disk spectrum on unweighted killed bounded functions; strong l-one stability and weighted survival are equivalent bridges, not proofs.

## Campaign catalog

| ID | Proposed campaign | Research character | Dependencies | Plan |
|---|---|---|---|---|
| C07 | Formal verification and proof infrastructure | Foundation / high confidence | C01, C06 (selected exact lemmas); C03/C04 optional | [Open](./C07/PLAN.md) |
| C08 | Arithmetic descent and residue certificates | Primary conjecture-facing | C01, C02, C03, C04; C07 helpful not required | [Open](./C08/PLAN.md) |
| C09 | Cycle exclusion and exact Diophantine constraints | Primary conjecture-facing | C01, C08 certificate conventions; C07 optional | [Open](./C09/PLAN.md) |
| C10 | Weighted operators and Lyapunov inequalities | Primary conjecture-facing / high-risk | C06, C04; C08 useful | [Open](./C10/PLAN.md) |
| C11 | Stopping-time Dirichlet series and survival estimates | Primary conjecture-facing / high-risk | C06, C04; C10 optional | [Open](./C11/PLAN.md) |
| C12 | Grammar learning and symbolic arithmetic | Experimental / structural | C03, C01, C02, C08 | [Open](./C12/PLAN.md) |
| C13 | Statistical dynamics and dependence-controlled models | Experimental / diagnostic | C04, C02, C01 | [Open](./C13/PLAN.md) |
| C14 | Complex dynamics and lattice-specific obstructions | Speculative / high-risk | C05, C01; C07 optional | [Open](./C14/PLAN.md) |
| C15 | Research synthesis and paper candidates | Independent / editorial | B0, C01–C06; C07–C14 results optional | [Open](./C15/PLAN.md) |

## Recommended activation order (not a requirement)

1. C07 formalize core facts to protect later work from silent algebra/domain errors. C15 candidate inventory may run independently if the owner prefers writing to new research.
2. C08 exact descent certificates and C09 cycle restrictions: distinct arithmetic goals. Neither assumes termination; the first exposes uncovered classes, the second excludes only explicitly covered cycles.
3. C10 weighted operators and C11 stopping-time transforms: direct use of C06 obstructions; seek genuinely stronger bounds rather than cosmetic reformulations. C10 and C11 need not wait for every arithmetic campaign to finish.
4. C12 grammar and C13 dependence-controlled statistics: bounded empirical discovery, not proof campaigns by themselves.
5. C14 complex dynamics: selective lattice-facing/local analysis, deliberately lower priority because C05 shows strong limitations. C15 synthesis revisitable only with new authorization.

## Research triage

| Objective | Best proposal | Meaningful first success | Not success |
|---|---|---|---|
| Increase reliability | C07 | Audited checked lemmas | Proof assistant statements containing placeholders |
| Prove descent or exclude cycles | C08/C09 | Certified class coverage or a general necessary restriction | Finite positive samples or a fixed uniform horizon asserted universal |
| Derive operator/analytic estimates | C10/C11 | Independent inequality with explicit arithmetic implication, or rigorous no-go | Weight defined by assumed stopping time; finite matrix extrapolation |
| Discover structures | C12/C13 | Frozen comparisons with exact costs and dependence controls | Model tuning or compression claimed to imply termination |
| Understand analytic extension | C14 | Certified local statement or explicit lattice bridge obstruction | Uncertified plots interpreted as global basins |
| Communicate | C15 | Claim/evidence dossiers with prior-art audit | Automatic manuscript submission/publication |

## Scope and activation

All proposed budgets are per campaign, not approved resources or cumulative obligations. Start any one only after explicit owner selection; for example: "Authorize C08 with its proposed initial budget." Approve C07 toolchain downloads separately if needed. C15 is candidate planning only unless drafting separately approved. The [execution guidelines](GUIDELINES.md) contain common reproducibility, stopping, literature and CI rules. Each plan includes exact deliverables, acceptance, caps and negative-result closure. No new code, experiment, proof campaign, installation, manuscript, or external communication has been performed in preparing these proposals. No new theorem or literature priority claim is made. No automatic execution of any campaign.

## Current activation — 2026-12-06
C11 residual-first analytical scope activated by owner; [activation queue](C11/ACTIVATION.md). Original plan remains deferred outside this focused scope. All other proposals parked. Historical planning-only statements above describe pre-activation state.

## Closure — 2026-12-06
C11 residual-first scope complete, [RESULT](C11/RESULT.md). Original broader C11 plan and all other proposals remain deferred; zero active campaigns.
