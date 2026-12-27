# BW-002 replication protocol

## Findings · 26 December 2026

The combined compiler changes reduced elapsed time in every mirrored
block, including on the adapted Soft Serve scheduler. The comparison
covers a first failure and three identical retries. The permutation
candidate alone returned the first failure sooner than the combined
build in every synthetic block. Both CPU and elapsed leads reversed
by the first retry.

| Workload | Median elapsed saved vs upstream | Median reduction | Range of reductions | Median CPU saved |
|---|---:|---:|---:|---:|
| 96 enum users | 2.904 s | 32.4% | 32.3–35.3% | 4.455 s |
| One enum user | 3.041 s | 34.5% | 32.8–36.0% | 4.780 s |
| Adapted Soft Serve | 2.896 s | 34.6% | 33.8–49.0% | 3.930 s |

For each block, average the two sessions per build first. Divide the
difference between those means by the comparator mean for that block's
percentage, then take the median of the five percentages. Ranges are
observed extrema. The absolute and percentage medians are calculated
separately.

| Elapsed seconds saved vs upstream | Block 1 | Block 2 | Block 3 | Block 4 | Block 5 |
|---|---:|---:|---:|---:|---:|
| 96 users | 3.414 | 2.904 | 2.928 | 2.890 | 2.890 |
| One user | 3.192 | 3.241 | 2.858 | 3.041 | 3.001 |
| Soft Serve | 3.084 | 2.846 | 7.366 | 2.891 | 2.896 |

The Soft Serve control averaged 15.04 s in block three and 8.36–8.92 s
elsewhere. Reuse averaged 7.67 s in that block and 5.47–5.83 s elsewhere.
The one-minute load readings before its four sessions rose as high as
5.28. Load does not establish the cause. All sessions are included.

### What moved the cost

The upstream comparison combines enum admission, staged publication
and exact-coverage reuse. The incremental benefit of reuse over restaging
alone was smaller. At 96 users it saved a median 471 ms total elapsed
(7.2%) and 1.183 s first-failure CPU. At one user the corresponding
medians were 608 ms (9.6%) and 1.486 s. Mean retry CPU against
restaging alone changed direction across blocks at both fanouts.

Compared with the permutation candidate, reuse took a median 45 ms
longer to show the first failure at 96 users and 51 ms longer at one.
It saved 718 and 410 CPU ms per retry respectively. The total elapsed
advantage by retry one was a median 372 and 232 ms respectively.

Separate profiles reproduced the earlier 98 and three first-failure
checks for reuse vs 675 for upstream. On Soft Serve, upstream performed
seven checks and 588 producers. Reuse performed three and 18. Both
had zero checks and producers on retry. Most of the Soft Serve
difference was already present on the first failure. The median
per-retry elapsed saving there was negative five milliseconds.
Soft Serve compares only upstream and the combined build, so the
individual contribution of exact-coverage reuse there is unknown.

### Evidence and boundaries

The 100 timed sessions contained 100 passing setup commands and 400
expected failures. The 10 diagnostic sessions contained 30 commands.
All matched the source, test, cache and cone checks. All 88 synthetic
bundles and three scheduler comparison bundles passed results verify.
The pinned release, upstream development compiler and reuse development
compiler each matched the Rust scheduler and independent observer on all
28 fixtures and 100 generated cases for the ordered adaptation.
The cases are shared across builds. The intentional regression changed
the deadline test's outcome from delivered to failed. The production
scheduler and observer were untouched.

This is a transfer test on a single adapted, one-file program with one
test. The original uses numerical priority. Results describe test-first
development builds on this host. They do not establish release speed,
typical edit frequencies, or the safety of arbitrary cache histories.
Five blocks on a shared machine are descriptive. Clock rate, OS caches,
other jobs and scheduling were uncontrolled.

Bloodwork was built from a clean local snapshot
bada74e2c4e98c75c31d1e0dd0b7e6d7c4446179 based on
eb961246bc8f1cffaa9a289cc8993fefc0ed2c77. Only study files differed
from the base. The CLI and source checks ran in that checkout. The
four existing compiler binaries matched the REUSE.md hashes. They
were held fixed for the replication. Compiler source starts at Blood
1e9b6be604e488535a86fd21174e84b241bae628. The bootstrap was Blood
0.0.23 #1b505c10 with standard store vintage #ce5d0f30. Linux x86_64,
i7-7700K, four physical cores, four compiler workers, daemon disabled,
tmpfs scratch, Rust 1.100.1, Cargo 1.100.0 and Clang 23.1.7.

The local collection is results/prepub.vk7_6dxl. See tables/sessions.csv,
tables/contrasts.csv, tables/profiles.csv, tables/summary.json and
manifest.json. The collection includes the input snapshot
bundle, raw Soft Serve rows, preflight logs and verified.txt. The
snapshot contains the collection protocol. The analyzer and this
write-up were added separately after the snapshot. For review, use
the numerical tables and methods. Keep raw logs, checkout paths and
machine inventories local.

## Before timing

Replicate REUSE.md from a clean Bloodwork checkout while holding all four
development compiler binaries fixed. Do not pool old results. Five blocks
each contain forward and reverse runs of all four builds with 96 users and
with one user. Rotate the four orders by a balanced Latin square for blocks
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

## Repeat the campaign

Use the pinned Nix shell on x86_64 Linux with a clean Bloodwork checkout.
Make a separate scratch directory outside all checkouts. Start with the
four development builds from REUSE.md, or supply the exact binaries from
manifest.json and their own adjacent standard stores. Set pair, third and
fourth to the absolute build paths. Keep the common wrapper layout from
build-pair.sh and build-restage.sh. Use an executable tmpfs with room for
several simultaneous caches. Start from the root of the checkout.

```bash
set -euo pipefail
make setup
make build
make doctor
make fmt-check
make lint
make test-rust
p=studies/BW-002/repair-loop
export TMPDIR=$(mktemp -d /dev/shm/bw-replication.XXXXXXXX)
python3 -B "$p/prepub.py" "$pair" "$third" "$fourth" | tee "$TMPDIR/order.log"
out=$(head -1 "$TMPDIR/order.log")
python3 -B "$p/prepub_report.py" "$out" "$out/tables"
python3 -B "$p/test_prepub.py"
```

The driver requires a clean tree and uses the development CLI. Set the
working directory to the clean checkout when running analysis. To analyze
the frozen collection with the later analysis script, point to that
script by absolute path. The original order file refers to sibling
results/RUN directories. Each contains metadata, environment, raw
measurements and verification checksums. Soft Serve measurements live
in the collection directory. Block zero is reserved for profiling.
Sessions list each trial's costs in nanoseconds. The contrast CSV
reports comparator minus reuse in milliseconds. Each row uses the mean
of the two mirrored sessions per arm. No confidence interval or
independence of individual retries is assumed.

For the behavioral preflight, copy workloads/icecream/blood to an
isolated directory and apply soft-serve.patch from inside the copy.
Run blood check, blood test and blood build --dev there with the pinned
bootstrap. In a disposable checkout of the same revision, substitute
that ordered main.blood for workloads/icecream/blood/main.blood and run
the following from its root with the same CLI. Never run the timed
driver against the substituted tree.

```bash
target/debug/bloodwork workloads compare icecream --generate 100 --seed 42
```

The enum priority adaptation and direct subprocess timings are a new
workload and measurement path. Earlier scheduler and repair-loop
durations are incompatible with these Soft Serve timings.

The replication used the upstream and reuse wrappers on PATH for
two further independent comparisons after timing, each with
`workloads compare icecream --generate 100 --seed 42 --timeout 240`.
The three local replay bundle IDs in release, upstream and reuse
order are 1798354339841449208-469789, 1798355793098060038-540228 and
1798355801597494754-540992. Their scenario files, Rust histories and
normalized scheduler results agreed across all three runs.

The [published extract](../../../site/forgetting.json) contains the
individual session costs, separate profiles, paired differences and
input hashes. Raw result directories stay local. The patches against
Blood use the [upstream MIT license](LICENSE-Blood).

To recover the exact collection tree, run the following from the
release checkout before collecting. Use the later analysis script
from the original checkout after collection. The analysis expects
the collection checkout as the current directory.

```bash
analysis=$PWD/studies/BW-002/repair-loop/prepub_report.py
git worktree add --detach ../bloodwork-replication bada74e2c4e98c75c31d1e0dd0b7e6d7c4446179
cd ../bloodwork-replication
# Follow the build and collection steps above through the assignment of out.
python3 -B "$analysis" "$out" "$out/tables"
```
