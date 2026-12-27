# Can exact-coverage reuse recover the first failure and keep retries cheap?

## Findings · 26 December 2026

The permutation candidate returned the first failure 22–67 ms sooner
than reuse in all four comparisons. By the first unchanged retry, reuse
led it on cumulative elapsed time and CPU in every comparison. Reuse
had the lowest total CPU and elapsed time of all four builds after
three retries. These observations cover the same failing revision on
one shared host.

Relative to restaging alone, reuse saved 1.23 / 1.08 CPU seconds on
the first failure at 96 users and 1.34 / 1.49 at one user. Relative
to the permutation candidate, it saved 718 / 681 CPU ms per retry at
96 users and 383 / 388 at one. Retry CPU against restaging alone
changed direction between orders at both settings.

Each cell shows forward / reverse order in seconds. Totals include
one failure and three retries. Mean retry costs exclude the failure.

| Users | Build | First CPU | Mean retry CPU | Total CPU | First elapsed | Total elapsed |
|---:|---|---:|---:|---:|---:|---:|
| 96 | Upstream | 7.749 / 7.770 | 1.422 / 1.429 | 12.015 / 12.056 | 5.228 / 5.083 | 9.075 / 8.935 |
| 96 | Permutation | 3.304 / 3.175 | 2.112 / 2.098 | 9.641 / 9.468 | 2.195 / 2.175 | 7.261 / 7.231 |
| 96 | Restage | 4.517 / 4.428 | 1.415 / 1.410 | 8.762 / 8.658 | 2.737 / 2.696 | 6.540 / 6.495 |
| 96 | Reuse | 3.284 / 3.348 | 1.394 / 1.417 | 7.467 / 7.599 | 2.217 / 2.242 | 6.014 / 6.073 |
| 1 | Upstream | 6.809 / 6.826 | 1.432 / 1.420 | 11.106 / 11.085 | 4.875 / 4.865 | 8.740 / 8.706 |
| 1 | Permutation | 2.216 / 2.182 | 1.808 / 1.810 | 7.640 / 7.611 | 1.874 / 1.864 | 6.534 / 6.533 |
| 1 | Restage | 3.589 / 3.730 | 1.414 / 1.424 | 7.831 / 8.002 | 2.494 / 2.531 | 6.305 / 6.353 |
| 1 | Reuse | 2.246 / 2.244 | 1.425 / 1.422 | 6.521 / 6.509 | 1.911 / 1.907 | 5.732 / 5.734 |

### What the separate profiles showed

First failure → retry. Each pair gives checks / producers.

| Build | 96 users | One user |
|---|---:|---:|
| Upstream | 675 / 3,870 → 0 / 0 | 675 / 3,872 → 0 / 0 |
| Permutation | 98 / 398 → 98 / 398 | 3 / 18 → 3 / 18 |
| Restage | 675 / 3,870 → 0 / 0 | 675 / 3,872 → 0 / 0 |
| Reuse | 98 / 397 → 0 / 0 | 3 / 17 → 0 / 0 |

All 24 bundles verified. The 16 timed sessions agreed within each
workload on sources, cones and outcomes. All 48 timed retries reused
96 passes and executed the failing priority assertion. Only the
permutation candidate left the staged head unchanged. The eight
profile sessions matched the timed test evidence. The reuse profiles
replicated the diagnostic counts from ANCESTOR.md.

### Correctness and limits

All 13 tests in compiler/query/cache/facts_tests.blood passed, including
the new simulated-disk test. The matching selection reused an ancestor.
Different coverage, mixed coverage and the missing snapshot each rebuilt
once. The unaffected selection matched cold replay evidence. Selecting
the broken function failed in both modes. The CLI guards confirmed the
generation-one function edit, unchanged checked head, clean failing
cones, successful restoration and fallback on renamed or added variants.
The missing snapshot is synthetic. These tests do not establish safety
for every selected request, concurrent store changes or disk faults.

Local evidence is under results/reuse.zQD64i50 (96 users) and
results/reuse.9AP6bLKG (one user). Each contains reuse.json, input
hashes, order.txt, load.txt and guard and compiler logs. The original
three binary hashes and harness match RESTAGE.md. This is Bloodwork
at eb96124 with working tree changes, Blood 0.0.23 bootstrap #1b505c10,
Linux x86_64 on a shared i7-7700K and tmpfs scratch. One-minute load
fell from 3.62 to 1.77 across the 96-user timed sessions and ranged
from 1.28 to 1.51 at one user. The reuse sessions were adjacent in
the middle of each sequence. Two orders cannot isolate machine drift
or establish a general crossover. Keep this campaign separate from
the original three-build study.

## Protocol before timing

Test the policy from ANCESTOR.md without the environment switch and
trace. Apply reuse.patch after unit-permutation.patch and restage.patch.
The new branch runs for publishing selected queries at the committed
head with an older local seal and no workspace borrow directory.
It asks open_ancestor_cache for exact coverage, forbids mixed seals
and keeps the existing validation and delta checks. It can affect
selected requests beyond this enum workload.

Use the compiler's simulated disk before benchmarking. Warm selected
queries for two independent functions. Publish a type error in one
without checking it. Compare the unaffected function against cold
evaluation. Expect reuse for its own unmixed seal, and a fresh rebuild
for different coverage, mixed coverage and an unavailable snapshot.
The missing-base control substitutes a private, unpublished snapshot
in a test seal and requires DiskFault.Unavailable. Selecting the broken
function itself must fail in warm and cold evaluation.

Use the same compiler pair and restaged binary as RESTAGE.md. Add the
new development build with its own standard store. Run at 96 users
then one user. Each workload keeps 96 modules, four functions per
module, 96 arithmetic tests and the priority assertion, seed 42 and
four workers. Run upstream, permutation, restage, reuse, then reverse.
Use fresh test-first caches, no daemon or warmups. Exclude setup from
all costs. Include the initial failing reorder and three unchanged
retries. Keep separate single-retry profiles outside timing.

Predict lower first-failure CPU than restaging alone and lower mean
retry CPU than the permutation candidate in both orders. Report total
CPU and wall time separately. Expect 98 checks at 96 users and three
at one user with no retry checks. Require matching revisions, cones,
verdicts and cached flags. Report both orders, including reversals.

## Reproduction

Use the Nix shell and the pinned upstream repository from UPSTREAM.md.
Set repo to its absolute path and lab to an empty absolute scratch
directory outside checkouts. Keep all four build directories separate.
The reuse build has no BW_ANCESTOR variable or custom trace. The
dedicated regression patch only changes a compiler test file.

```bash
set -euo pipefail
cargo build --locked --offline
p=studies/BW-002/repair-loop
pair=$lab/pair
third=$lab/restage
fourth=$lab/reuse
bash "$p/build-pair.sh" "$repo" "$pair" dev
bash "$p/build-restage.sh" "$repo" "$third" "$pair"
bash "$p/build-restage.sh" "$repo" "$fourth" "$pair" reuse
export TMPDIR=$(mktemp -d /dev/shm/bw-reuse.XXXXXXXX)
bash "$p/guard.sh" "$fourth/candidate" checkout_edit
bash "$p/restage-guard.sh" "$fourth/candidate-bin/blood"
python3 -B "$p/test_restage.py"
for users in 96 1; do
    bash "$p/restage.sh" "$pair" "$third" "$TMPDIR" "$fourth" "$users" | tee "$lab/$users.log"
    out=$(head -1 "$lab/$users.log")
    python3 -B "$p/restage.py" "$out" --reuse-users "$users" > "$out/reuse.json"
done
```

In each results directory, order.txt maps arms to raw
results/RUN/measurements.jsonl. The first eight sessions are timed.
The last four provide counters only. load.txt records Linux load
averages before each session. Summary costs are nanoseconds. Session
retry costs are sums. The reuse savings section divides the retry
difference by three and reports positive savings when reuse costs less.
