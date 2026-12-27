# BW-002 replication protocol

## Before timing

Replicate REUSE.md from a clean Bloodwork checkout while holding all four
development compiler binaries fixed. Do not pool old results. Five blocks
each contain forward and reverse runs of all four builds at 96 and one
enum users. Rotate the four orders by a balanced Latin square for blocks
1–4 and use the original order in block 5. Alternate the two workload
sizes around Soft Serve. Within a workload and block, every arm has the
same mean position and each pair is observed in both orders.

The primary outcome is total elapsed time for the first failed test and
three unchanged retries, excluding passing setup. Predict lower totals for
reuse than upstream at both fanouts, lower initial CPU than restaging and
lower mean retry CPU than permutation. Check whether the permutation
candidate returns the first failure sooner and when cumulative costs
cross. Compare arm means within each block and report all five differences,
their median and range. Treat blocks as the units of replication. Also
show individual sessions. Host load, order, startup and cache history can
move timings. Keep slow commands. No time cutoffs beyond the harness's
120 s command timeout. Retain incomplete sessions and stop on failure.
Use separate profiles after timing, with one retry. No additional warmups.

For transfer, compare upstream and reuse in both orders each block.
In an isolated copy of Operation Soft Serve replace numerical priorities
with a public enum and derived ordering. Swap Complete and Timeout.
The existing simultaneous deadline test must fail with failed instead of
delivered. Check source, cone and verdict agreement, unchanged retries,
stable heads and actual execution. Predict fewer first-failure checks
and lower total elapsed with reuse. A one-file scheduler may instead be
dominated by fixed costs. This adapts a real workload to the edit under
study. It does not estimate the frequency of such edits in the wild.

Preflight before collecting times used the pinned release to check, test
and build the ordered adaptation and to compare all fixtures plus 100
generated cases with independent Rust replay. A separate exploratory
profile of reuse on Soft Serve confirmed the expected assertion failure.
Exclude preflight, setup and profiles from measured totals. The Soft
Serve driver times subprocesses and uses child resource counters.
Compare within workloads only. Require successful bundle verification,
equal source revisions, cone hashes, cache flags and test results across
arms per workload before interpreting durations.
