# The Cost of Remembering

BW-002 · Research note · 26 December 2026

How many times do you have to rerun a failing test before a compiler
optimization starts costing you time? On this four-module fixture the
answer depended on a command we ran before introducing the failure.

**Start with a passing test.** Our enum reorder patch reached the first
failure faster. Upstream took the lead on cumulative CPU at retries 14
and 19. The elapsed-time leads came later, at 22 and 45. Each lead
held through retry 50. At retry 25 the second pair already favored
upstream on CPU and still favored the patch on elapsed time.

**Run a successful check before that passing test.** No crossover
occurred in either pair. The candidate saved 136 and 140 elapsed
seconds over the first failure and 50 retries. Neither comparison
includes the setup commands, so these results do not tell developers
whether adding a check would pay for itself.

## What changed?

The test runner did the same visible work on all 400 unchanged retries.
It reused four passes and reran the failing priority assertion every
time. The difference appeared in the compiler's saved project state.
Only the two upstream test-first sessions advanced their stored head
on the first failure. The edited snapshot stayed stable on all retries.

In a separate instrumented probe (HISTORY.md), upstream could advance
a staged-only head during a full import. Its next attempt then had
zero edits to stage. The patch avoided that import but kept handling
the same pending edit. A checked head stayed put for both compilers.
This mechanism fits the timings. The timed runs had profiling off,
so we cannot assign individual seconds to compiler internals.

## How the lead changed

Cumulative upstream seconds minus patched seconds. Positive favors
the patch. Each cell shows CPU / elapsed seconds. Pair numbers follow
execution order within each setup. Retry 0 includes the initial failure.

| Setup and pair | Retry 0 | Retry 10 | Retry 25 | Retry 50 |
|---|---:|---:|---:|---:|
| Test first 1 | +3.74 / +2.78 | +1.21 / +3.38 | -4.90 / -0.83 | -15.87 / -8.58 |
| Test first 2 | +3.98 / +2.96 | +3.54 / +7.08 | -2.55 / +3.30 | -10.60 / -1.16 |
| Check first 1 | +3.85 / +2.96 | +37.04 / +28.10 | +82.62 / +61.71 | +174.44 / +135.63 |
| Check first 2 | +4.27 / +3.47 | +44.24 / +35.24 | +99.93 / +80.97 | +178.73 / +140.41 |

The full sequences are below. CPU and elapsed are seconds, peak RSS
is the largest process peak in MiB. All three measures exclude setup.

| Session | Build and setup | CPU | Elapsed | Peak RSS | Local run |
|---|---|---:|---:|---:|---|
| 1 | control-test | 72.98 | 69.04 | 363.5 | 1798306636169793058-2093448 |
| 2 | candidate-test | 88.85 | 77.62 | 216.9 | 1798306711701081946-2096838 |
| 3 | candidate-checked | 86.56 | 76.44 | 216.8 | 1798306795677617345-2100883 |
| 4 | control-checked | 261.00 | 212.07 | 372.8 | 1798306879418214374-2105561 |
| 5 | control-checked | 259.44 | 209.60 | 371.9 | 1798307099558359363-2115916 |
| 6 | candidate-checked | 80.72 | 69.18 | 216.3 | 1798307317512490236-2119986 |
| 7 | candidate-test | 89.02 | 77.53 | 216.7 | 1798307393412457652-2122495 |
| 8 | control-test | 78.41 | 76.36 | 364.2 | 1798307477345179311-2124877 |

## Limits and provenance

All 420 invocations met their expected conditions. All eight bundles
verified. Source revisions, test dependency cones and verdicts matched
across sessions. There were no discarded samples. The local directory
results/retries.pqMwzrom contains order.txt, binary hashes, history.json
and history.svg. The raw observations live in results/RUN/measurements.jsonl.

We used the same development binaries as HISTORY.md, upstream 1e9b6be
and candidate 3395c70, on one shared Linux i7-7700K. Four workers,
daemon disabled, separate standard stores. Bloodwork started at 6d9d822
with the retry extension in the working tree. The 147-line fixture
uses five tests. The host had nearly full swap and variable competing
load. The elapsed crossover varied by 23 retries between pairs. There
is no reliable universal threshold here. We have no optimized build
measurements. A useful follow-up would vary the number of dependent
modules while keeping the edit and starting history fixed.

## Prediction and protocol recorded before timing

Before timing, predict a cumulative CPU crossover by retry 25 in the
test-first setup and none through 50 after a successful check. Primary
outcome is the first retry at which upstream has consumed strictly less
cumulative CPU than the candidate after starting behind. Also report
every reversal and the first lead held through the end. Elapsed time
is a separate outcome. Exclude setup. Retry zero is the first failed
invocation. Use prefixes of the same trace at 10, 25 and 50 unchanged
retries. These checkpoints share history.

Repeat the pilot's eight sessions in the same order, measuring only
the direct retry sequence. Compare like-for-like source hashes, cones,
and verdicts across sessions. Require the failed assertion to execute
every time. Reject incomplete pairs. No additional warmups or profiling.

## How to reproduce

Start in the Bloodwork Nix shell. Use UPSTREAM.md to provision a pair
with build-pair.sh in dev mode. Run the following from the checkout
with pair set to the absolute build directory. Allow 420 sequential
commands. The smoke profile controls project size only.

```bash
set -eo pipefail
cargo build --locked --offline
probe=studies/BW-002/repair-loop
bash "$probe/history.sh" "$pair" 50
# Use the results/retries.XXXXXXXX directory printed above as out.
while read -r trial id; do
    target/debug/bloodwork results verify "$id"
done < "$out/order.txt"
python3 -B "$probe/history.py" "$out" > "$out/history.json"
python3 -B "$probe/figure.py" "$out/history.json" > "$out/history.svg"
python3 -B "$probe/test_crossings.py"
```

To run a single session put one prepared wrapper directory first on
PATH. Omit --prime-check to start with a passing test alone.

```bash
PATH="$pair/control-bin:$PATH" TMPDIR="$pair/tmp" BLOOD_DAEMON=0 \
    BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 \
    target/debug/bloodwork study run BW-002 --experiment repair-loop \
    --language blood --profile smoke --seed 42 --modules 4 --functions 4 \
    --warmup 0 --iterations 1 --timeout 120 --retries 50 --prime-check
```

Each session starts in a fresh project cache. A single passing test
command primes it, optionally preceded by a successful check. Then we
reverse the public variants of Adjustment, breaking one priority assertion.
Run test 51 times on that same broken revision. At each retry number
we sum user plus system CPU nanoseconds since the first failure, including
that invocation. Separately sum process elapsed nanoseconds. A tie is
neither a lead nor a reversal. The sustained lead must remain strictly
positive for its holder at every remaining checkpoint.

For each setup we reverse the compiler order in the second pair. This
partly controls for order effects. The same session contributes to all
51 points on a line. Only two pairs per setup support any comparison.
The test repeats a known failure and never changes the code to try a
repair. These durations cannot estimate agent inference or productivity.
