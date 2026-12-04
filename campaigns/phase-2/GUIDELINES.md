# Second-generation execution guidelines

Planning approved 2026-12-04; execution of C07–C15 is NOT authorized. Base [research protocol](../../docs/RESEARCH.md) remains authoritative. All original B0/C01–C06 budgets and closures remain intact. These are new independent campaigns, not continuations of exhausted experiments.

## Activation and handoff

Owner selects a campaign ID and approves its initial ceiling or a revised one. Read relevant RESULT.md reports and current main at activation; update STATUS, selected PLAN and campaign index with authorization, exact scope, next unfinished checkpoint and budget. A bare continuation never selects a parked proposal. Other campaigns remain parked. Dependencies refer to completed artifacts unless explicitly marked optional; new research prerequisites must be approved if not already complete. No automatic campaign chaining. Owner can park any campaign. No separate work is implied by a dependency link.

## Evidence discipline

- Standard T is uncompressed first-hit-at-1 unless explicitly changed. Name and bridge S, U, A, G and F; separate first-hit, fixed and terminal-symbol conventions. Preserve all exact domain/congruence assumptions. A failed proof, counterexample, negative result or inconclusive bounded search is a useful closure; do not invent extra work to obtain a positive result.
- Begin with an exact question, discriminating test, prior results and counterexample/known-result controls. Literature review at activation identifies prior art and actual definitions; record sources, dates, relevant theorem numbers and scope, and any access limitations. Historical owner provenance is not proof of global priority. No claim of novelty absent a sufficiently focused literature check and human review.
- Label proofs, conjectures, finite results, heuristics, known or rediscovered facts, historical source statements and machine-checked statements separately. Verify algebra independently (including edge cases). Formal theorem dependencies and axioms audited. No universal proof from a finite experiment, density estimate, analytic continuation, matrix spectrum, numerical orbit or statistical fit.
- For computation predeclare ranges, seeds, exact arithmetic/precision, resource counters, classifiers, stop conditions, and result schema. Prefer isolated Rust + pinned Nix, Lean for formal statements, no Python requirement. Reuse C02 checked API only within new budget; distinguish checked overflow, censoring, true hit, exit, budget exhaustion and invalid inputs. Confirm exact commit in CI, retain raw or sufficient machine-readable evidence, and independently reconcile reported summaries.
- Inspect all existing CI triggers before modifying code. Do not trigger retired C02/C03/C04/C05 runs inadvertently. Use separate build-only and one-shot experiment gates with explicit run-attempt policy and path filters; account for build/test/retry overhead. Use process and job limits where supported, track actual ledger and peak memory/time, disclose unmetered resources and stop conservatively. No claim that a wall-time limit enforces exact aggregate CPU. No GPU, new expensive downloads or budget increases without explicit approval.
- Persist each batch promptly to the repo with verified commit and exact paths. Prefer small bounded batches; keep full logs/results outside chat. On tool failures record actual state and avoid blind retry loops. No background completion promises. At closure include acceptance checklist, proof/evidence links, resources used, unresolved obligations, and explicit stop/park decision.

## Escalation rules

High reasoning for new mathematical formulations, proof audit, literature comparison and architecture; Medium for bounded implementation, testing and reporting. Human action only for genuine authorization, resource increase, tool access or QA. Do not require the owner to invent next tasks inside an active approved plan. If acceptance is met, stop even when budget remains. If failed premise makes the objective impossible, record proof/counterexample and close or request a separately scoped redesign. If a new idea is discovered, propose it as a parked follow-up rather than silently executing it. Manuscript drafting, publication, external contact and large compute require explicit approval.

## Phase-2 closure

There is no aggregate completion deadline or mandate to run all proposals. Each selected campaign is independently complete at its acceptance/stop criteria. No work is pending merely because a proposal exists. The conjecture remains open unless a valid, independently reviewed universal proof is obtained.
