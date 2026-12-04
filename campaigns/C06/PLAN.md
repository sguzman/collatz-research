# C06 — Operators, transforms and stopping times

Status: COMPLETE at authorized bounded scope; [final result](RESULT.md). Owner explicitly authorized original proposed initial budget, 2026-12-04 local. B0, C01–C05 complete. [Original scope](../PROPOSALS.md#c06--operators-transforms-and-stopping-times).

Limits: analytic derivations first; optional finite matrices dimension <=256 with explicit boundary handling; 30 CPU-minutes; 512 MiB RAM. No GPU, no old campaign reruns or legacy source execution. No expansive numerical spectral search. Stop at well-posedness audit and first bounded obstruction/bridge report; finite spectra are not evidence of an infinite-dimensional spectral proof.

- [x] C06-01: finish source-led transform ledger. Initial primary source recovery and Dirichlet derivation in [01-transform-intake.md](01-transform-intake.md). Check generating and Z transform indexing, Laplace/Fourier convention and classical/distributional distinction, composition vs convolution, and original undefined integral/topology ideas.
- [x] C06-02: construct bounded-function Koopman and killed operators on specified domains, prove discrete semigroup and resolvent identities, distinguish pointwise/strong/uniform convergence and continuous-time embedding. Establish unconditional bridge and obstruction; examine weighted spaces only within bounded well-posedness scope.
- [x] C06-03: define truncated stopping-time transforms and unconditional extended limits, justify exchanges and convergence. Optional small finite-matrix diagnostic only with explicit exit-vs-hit boundary conditions and predeclared cap; skip if analytic obstruction sufficient. Concise relevant literature comparison with citations before novelty assessment.
- [x] C06-04: synthesize proved elementary facts, failed ideas, precise remaining hypotheses and closure. No novelty or global convergence claim.

High reasoning recommended for conceptual operator/domain choices and bridge; Medium for routine implementation or source audit. No new manuscript or post-C06 campaign authorized.
