# C02 — Final result and reproducibility handoff

Date: 2026-12-03 local. Disposition: COMPLETE at approved bounded scope. C01 and C02 foundation complete. No global Collatz theorem or novel result asserted.

## Acceptance evidence

- [Implementation contract](01-contract.md), [Rust library](../../src/lib.rs): two distinct stepping implementations with checked u128 arithmetic; five map conventions; first-hit and fixed modes; executed parity and terminal parity; bounded, map-keyed completed-tail cache; explicit invalid, overflow, censoring and budget outcomes.
- [Initial CI](02-initial-ci.md): native and Nix tests passed. Both Cargo and Nix locks recovered from actual CI output. [Final tested revision](https://github.com/sguzman/collatz-research/commit/4e566d5b1bb3eb54a052c5fe8359ef6379a888c4) passed locked native and Nix tests.
- [Comparison protocol](03-runner-protocol.md), [result](03-comparison-result.md), [manifest](comparison.json), [CI run](https://github.com/sguzman/collatz-research/actions/runs/47253735964): 102718 identical paired records, zero mismatches, 9880032 logical transitions, 5704 fully compared sequential starts plus 5704 seeded draws and a partial final start. All first-hit comparisons reached their map-specific target; fixed-length comparisons completed. Physical transitions reduced by 58.26%, not a measured speedup.
- Experiment measured 0.12 seconds CPU and wall, 4308 KiB peak RSS; output small aggregate record. Earlier unit tests bounded by their explicit budget objects (upper bound 66000 logical transitions across the three successful CI runs, hence at most 9946032 combined with the comparison). Setup/build and prior unit-test CPU/RSS not separately measured. Do not claim exact cumulative resource metering. No further experiments authorized by this closure.

## Reproducibility

Tested code revision: 4e566d5b1bb3eb54a052c5fe8359ef6379a888c4. Nix input revision 02c2b5b48355961ddce5bb2b7d5dd1a56449ed65; Nix Rust 1.95.0. Dependency-free Cargo crate. From repository root, commands for a separately authorized reproduction:

    nix develop --no-write-lock-file --command cargo test --locked --offline
    nix develop --no-write-lock-file --command cargo build --release --locked --offline
    (
      ulimit -v 524288
      ulimit -t 600
      ulimit -f 10240
      /usr/bin/time -v target/release/compare
    )

Run comparison only with an independently approved budget; original C02 budget is essentially consumed. The command is recorded for reproducibility, not a request to run now. The existing CI configuration can run comparisons on relevant source changes; before any further code change or manual dispatch, review the workflow and prevent unintended repeated C02 runs under the exhausted authorization. This closure changes documentation only, which does not match the workflow push paths.

## Limitations and handoff

u128 overflow conservatively rejects some shortcut/odd-only intermediate products; this is not arbitrary precision. Odd-only even starts excluded from this experiment. Samples drawn with replacement are not necessarily unique. Aggregate result does not retain all orbit records; a downstream campaign can call the library to obtain executed parity vectors and terminal parity independently. Output is a Rust data structure, not a general-purpose CLI serialization interface. Cache benefit measured in physical steps, not isolated timing. Shared result and stopping helpers limit the independence of the two implementations; comparisons are not formal verification.

C03 is the recommended next campaign, motivated by historical fixed dictionaries and suffix experiments. Its approved scope must be established separately before new computation. Reuse C01 exact affine semantics and C02 trajectory API; keep historical dictionary reconstruction distinct from new learning. C04–C06 remain proposed. No manuscripts or formal verification commissioned. Stop here pending owner selection.
