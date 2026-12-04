# C03-03B — Learned grammar experiment results

Completed with bounded stop. Tested commit c87f4706cdc953c40f7407f547595c3f0d681a66; [CI run 47264145472](https://github.com/sguzman/collatz-research/actions/runs/47264145472), job 144810550385. Pinned Nix library and learner compilation passed; process exit 0. [Exact aggregate output](learned-results.json).

Training starts 1..64 all evaluated; held-out starts 2001..2059 fully evaluated (59 of 64 requested); partial next start excluded. 123 starts times five methods = 615 complete evaluations, all round trips and local affine checks passed. Both corpora use executed-step parity convention. All rules frozen before held-out trajectory generation. Learned rule list is empty: the greedy first-pair cost criterion rejected its best candidate. Indeed any first pair replacement can save at most floor(N/2) tokens, but expanding the alphabet from 2 to 3 requires two bits per token; even perfect pairing cannot reduce the payload, and positive dictionary cost makes strict improvement impossible. This is a structural limitation of the acceptance criterion, not an empirical failure of every possible grammar. A multi-rule lookahead, amortized rule costs, or alternative prefix-code objective could avoid that barrier, but none is authorized for additional execution in this campaign.

| Method | Training total bits | Held-out total bits |
|---|---:|---:|
| Raw / empty learned dictionary |1696|4781|
| A/B |1740|4370|
| Fixed nine |2248|5104|
| Fixed ten |2280|5136|
| Alpha beta gamma |2393|5870|

A/B saves 411/4781 = 8.5965% held-out, but loses 44 bits on training. This is an estimated fixed-width payload plus dictionary storage, not an actual file size. Framing omitted. No generalization claim outside the specified samples; no held-out tuning. Earlier historical results use a different sample and convention and should not be pooled.

Ledger: 1150000 used, full phase cap. Historical phase used 2999997; two prior CI runs conservatively reserved 800000; combined upper bound 4949997 of 5000000 (50003 remaining under this accounting). GNU time reports 0.00 seconds user/system/wall at display resolution, peak RSS 2304 KiB. Build/setup CPU/RSS not separately metered. No further corpus experiments planned. Historical seed not evaluated; budget limited. No legacy source execution.
