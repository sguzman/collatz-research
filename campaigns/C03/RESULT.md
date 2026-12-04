# C03 — Final result and arithmetic interpretation

Date: 2026-12-04 local. COMPLETE at approved bounded scope, with a falsified reconstructed suffix hypothesis and a negative learner result. No new experiment or novelty claim.

## Evidence and reproducibility

- [Four historical dictionaries and provenance](01-dictionaries.md), [registry](dictionaries.json). Exact Out[55] unresolved; nine-rule reconstruction explicitly labeled.
- [Rust engine](../../src/grammar.rs), [accounting](02-engine.md). Native and pinned Nix tests passed in CI 47258097762 and 47260030716.
- [Historical comparison](03A-results.md), [JSON](historical-results.json), [protocol](03A-protocol.md): 143 fully compared starts, 1144 dictionary/convention evaluations; six non-short suffix counterexamples (5,16,21,64,2006,2007), three short words, 134 matches. All completed round trips and macro arithmetic checks passed.
- [Learned comparison](03B-results.md), [JSON](learned-results.json), [protocol](03B-protocol.md): 64 training and 59 held-out starts, 615 completed evaluations, empty learned dictionary. A/B reduced estimated held-out bit cost by 8.60%, but increased training cost. Historical phase A/B held-out terminal-inclusive reduction 8.75%; different conventions and samples, not independent replications.
- Reproduction commands (only with separately authorized budget): pinned Nix cargo build --release --locked --offline --bin grammar_historical; execute target/release/grammar_historical under historical protocol limits. For learner use exact rustc commands in workflow c03-learned-once.yml. Tested commits and workflow IDs in phase reports. Do not edit or rerun one-shot workflows without reviewing authorization.

## Elementary arithmetic lemmas (deductive, not machine checked)

For an admissible executed word w with affine map (a n+b)/d, descent occurs exactly when (d-a)n>b. Here a=3^o, d=2^e, b>=0. If a>=d, strict descent is impossible for positive n. If a<d, descent is guaranteed above b/(d-a), subject to every prefix parity constraint. Thus compression gain and descent are separate objectives.

Examples: alpha=eoeoe, (9n+10)/8 grows; beta=eoe, (3n+2)/4 decreases for n>2; gamma=eoeoeo, (27n+38)/8 grows; delta=ee, n/4 decreases on positive admissible inputs. In the separate A/B dictionary, B=eoeo has (9n+10)/4 and grows. These are exact consequences of C01 composition, not new global results.

Concatenation: if u maps n to (a_u n+b_u)/d_u and v acts next, uv has triple (a_v a_u, a_v b_u+b_v d_u, d_v d_u). Its domain requires n admissible for u and the resulting state admissible for v. Multiplying slopes alone loses the additive term and domain restrictions; a dictionary is not a proof of termination.

Suffix observation: expansion of delta,e,o is eeeo; in terminal-inclusive first-hit words ending in this suffix the final o marks 1. The executed suffix is eee, so its starting state is 8. Matching compressed suffix implies passage through 8; passage through 8 does not force this tokenization, because earlier greedy replacements can cross its boundary. Example n=16 has word eeeeo; delta replacement produces delta,delta,o, not delta,e,o. This explains why the compressed suffix is not a universal arithmetic invariant. No claim that all terminating trajectories pass through 8 (e.g. 1,2,4). 

Fixed-width first-rule barrier: for N raw bits, at most floor(N/2) disjoint pairs can be replaced. Three-symbol alphabet requires two bits/token, so new payload >=2 ceil(N/2)>=N; positive dictionary cost forces strict loss. This is a theorem about this objective, not an impossibility of grammar learning. Larger first motifs, joint rules or variable-length codes are possible future directions, not tested here.

Candidate descent strategy (open): construct a collection of finite admissible macros and prove every integer n>1 has an executed prefix with strictly smaller positive endpoint. This would imply termination by strong induction; finite sample coverage and grammar compression alone do not establish that premise. No universal coverage or new proof asserted.

## Budget and limitations

4149997 actual ledger operations across two experiments, plus conservative 800000 grammar-test reserve = 4949997/5000000. Remaining 50003 under accounting; no further run. Both processes reported 0.00 seconds at GNU time display resolution and 2304 KiB peak RSS; cumulative setup/test CPU/RSS unmetered. Corpus incomplete, historical large seed omitted, exact Out[55] unknown, estimated bit payload excludes framing, historical dictionaries may reflect prior exposure to orbit patterns and held-out starts share tails. Learner design flaw retained explicitly. No legacy execution, paper, formal verification or claim of universal termination.

## Handoff

C04 dyadic phase/statistics/stochastic models is next recommended existing proposal, pending explicit owner authorization. Reuse checked trajectory substrate, avoid treating shared tails as independent observations, distinguish phase from growth. C05/C06 also remain proposed. Do not extend C03 or rerun completed experiments without separate approval.
