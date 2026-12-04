# C03-03A — Historical corpus results

PASS, bounded stop. Tested commit 56553e5c10d6a8a38f05bf006a2d0a797d516c45, [run 47261234694](https://github.com/sguzman/collatz-research/actions/runs/47261234694), job 144800895228. [Exact aggregate output](historical-results.json). 2,999,997 of 3,000,000 symbol operations used. Fully processed starts 1..72 and 2001..2071; one partial next start not counted. 143 trajectories, eight dictionary/convention evaluations each (1144 total), no nonreached outcomes among encountered starts, no roundtrip or macro arithmetic assertion failure. GNU time reported 0.00 s user/system/wall at its resolution, 2304 KiB peak RSS, exit 0. Setup/build resource usage not metered separately.

## Suffix

Nine-rule reconstructed historical terminal-inclusive form: 134 matches, 6 non-short exceptions (5,16,21,64,2006,2007), 3 short words; 134/140 eligible = 95.71%. This refutes universality for this reconstruction, not necessarily unresolved Mathematica Out[55]. Ten-rule form terminates in token T on 134 starts. No global termination implication. No execution of legacy scripts.

## Held-out terminal-inclusive estimated payload bits

| Method | Payload | Dictionary | Total |
|---|---:|---:|---:|
| Raw |6238|0|6238|
| Fixed nine |6480|248|6728|
| Fixed ten |5928|280|6208|
| Alpha beta gamma |7539|104|7643|
| A/B |5636|56|5692|
| RLE |11154|0|11154|
| Fixed four-bit blocks |6368|0|6368|

A/B saves 546/6238 = 8.75% on this held-out sample, while fixed ten saves 30 bits. These are estimated payloads plus dictionary costs, not file sizes; framing omitted. On training terminal-inclusive sample, raw 2015 bits, A/B 2074+56=2130, fixed ten 2052+280=2332: neither wins. Corpus limited by repeated token-operation accounting, not full 10000 starts.

## Remaining budget

Two verified grammar-test CI runs each execute two grammar tests on both native and Nix, each test capped at 100000 symbols: conservative reservation 800000. Historical 2999997 plus reservation gives 3799997, leaving at least 1200003 of 5 million symbols. No historical rerun. Next implement learning in an isolated binary and avoid triggering existing broad src CI tests (or reserve another 400000). Prefer separate one-shot workflow that builds and runs with a hard remaining cap; train only on starts 1..2000 and evaluate disjoint held-out 2001..10000. Exact actual coverage to be reported. Historical seed omitted unless budget permits.
