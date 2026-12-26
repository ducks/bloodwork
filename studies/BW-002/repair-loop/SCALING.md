# How does the retry crossover move with project size?

Protocol set before collecting the larger projects. Use the published
four-module runs as the reference, keeping both compiler binaries and
the Bloodwork executable byte-identical. Repeat the same two pairs per
setup with 16, 48 and 96 modules, four functions per module, seed 42 and
50 unchanged retries. Hold depth at one and add consumers of the shared enum.
Every new module also adds one test, so this varies the amount of
dependent work and number of tests together.

We predict that with test-first setup, reapplying the pending edit costs
more as dependents grow. Expect an earlier CPU crossover at 96 modules
than at four. The first fallback may also become more expensive, an
opposing effect. With check-first setup we expect no crossover within 50.
Primary outcome is the first strict upstream lead after starting
behind on cumulative CPU. Report sustained leads and elapsed outcomes
separately, and keep both individual pairs. Exclude all setup steps.
Retain failed trials. The count of sizes is too small for a scaling law.

## Results on 2026-12-26

With test-first setup the 96-module crossover came earlier than the
four-module crossover in both orders. The trend was uneven. The
16-module and 96-module pairs crossed at the same CPU retry numbers.
The 48-module pairs crossed later than both.

Each cell gives pair 1 / pair 2 in execution order. These are the first
unchanged retries where upstream overtook the patch. The initial failure
counts toward cost but is retry zero. Each lead held through retry 50.

| Modules | Lines | Tests | CPU crossover | Elapsed crossover |
|---:|---:|---:|---:|---:|
| 4 | 147 | 5 | 14 / 19 | 22 / 45 |
| 16 | 555 | 17 | 7 / 6 | 5 / 5 |
| 48 | 1,643 | 49 | 9 / 9 | 11 / 10 |
| 96 | 3,275 | 97 | 7 / 6 | 7 / 7 |

What moved the crossover? On the 96-module workload the patch saved
more CPU on the first failure than it did at four modules. It also
spent more extra CPU per unchanged retry. The extra cost accumulated
quickly enough to erase the larger initial saving earlier. Mean retry
costs below are descriptive. The crossings above come directly from
the cumulative traces.

| Modules | Initial CPU saving (s) | Mean extra CPU per retry (ms) | Upstream CPU lead after 50 (s) |
|---:|---:|---:|---:|
| 4 | 3.74 / 3.98 | 392 / 292 | 15.87 / 10.60 |
| 16 | 4.96 / 4.33 | 616 / 906 | 25.82 / 40.95 |
| 48 | 4.33 / 5.45 | 505 / 600 | 20.93 / 24.54 |
| 96 | 4.71 / 4.90 | 715 / 815 | 31.03 / 35.83 |

With check-first setup the patch led on CPU at every prefix in all
eight pairs. It also finished ahead on elapsed time in all eight,
with a temporary reversal in one pair described below. Here positive
values are savings with the patch through retry 50, including the first
failure and excluding setup. These data do not measure whether running
an extra check pays for itself.

| Modules | CPU saved (s) | Elapsed saved (s) |
|---:|---:|---:|
| 4 | 174.44 / 178.73 | 135.63 / 140.41 |
| 16 | 203.70 / 137.57 | 171.99 / 68.10 |
| 48 | 155.94 / 154.40 | 98.53 / 114.76 |
| 96 | 181.41 / 153.98 | 157.01 / 115.82 |

All 32 bundles verified and all 1,680 commands met expectations.
All 1,600 unchanged retries reused every arithmetic pass and reran the
failing assertion. Only upstream test-first sessions advanced the saved
head on failure. The timing evidence agrees with the earlier mechanism
probe in HISTORY.md. We did not profile these timed commands.

These are development binaries on one shared Linux i7-7700K, four
workers and no daemon. We ran sizes in ascending order. Machine load
varied substantially and swap was nearly full. Two pairs per setup
cannot separate size effects from time-of-run effects. A stronger
follow-up would interleave sizes and independently vary test count.
The observed retry numbers are specific to these traces.

## Protocol and reproduction

Use the Bloodwork Nix shell, developer compiler builds at 1e9b6be
and 3395c70, and separate standard stores as in REMEMBERING.md and
UPSTREAM.md. From the repository root, set pair to the absolute path
of the prepared pair. This full replication executes 1,680 commands.
The initial scaling campaign reused the four-module runs from the
published note and executed 1,260 additional commands.

```bash
set -eo pipefail
cargo build --locked --offline
probe=studies/BW-002/repair-loop
dest=$(mktemp -d results/scaling.XXXXXXXX)
folders=()
for n in 4 16 48 96; do
    bash "$probe/history.sh" "$pair" 50 "$n" | tee "$dest/$n.log"
    folder=$(head -1 "$dest/$n.log")
    folders+=("$folder")
    python3 -B "$probe/history.py" "$folder" > "$folder/history.json"
    python3 -B "$probe/figure.py" "$folder/history.json" > "$folder/history.svg"
done
python3 -B "$probe/scaling.py" "${folders[@]}" > "$dest/scaling.json"
```

Sessions 1, 2, 7 and 8 begin with a passing test. Sessions 3 through
6 begin with a check and a passing test. The same five-step protocol
applies to every trial.

1. Prime a fresh cache and exclude priming from all totals.
2. Reverse the same two public fieldless enum variants at the hub.
3. Measure the initial failure (retry zero) and 50 unchanged retries.
4. Require identical input hashes, dependency cones and test verdicts
   across builds and orders at a given size. Allow differing store heads.
5. Compare sessions 1 vs 2 and 8 vs 7, then 4 vs 3 and 5 vs 6, always
   subtracting patched costs from upstream costs. Report each pair.

Each size uses the heart graph with depth one, one compilation unit
and one test per module plus the failing priority assertion. Absolute
times include process startup. CPU adds user and system time. Elapsed
sums process durations. A crossover requires a strict lead. A sustained
lead holds on every subsequent invocation through retry 50.

## Elapsed-time reversal at 48 modules

In the first check-first pair, upstream began ahead on elapsed time.
The patch took the lead at retry 2, lost it at 9 and regained it at 10.
In the patched run 1798309274355855230-2235682, retry 9 took 16.14
elapsed seconds and 1.97 CPU seconds. The next took 1.45 and 1.77.
Both commands reused 48 passes and reran the failing test. No CPU lead
change occurred. The timing data cannot identify the source of the delay.
We include both observations. A single first-crossing number would
give a misleading account of this pair.

## Local evidence

The working tree for the larger trials started at 4d9540a with the
study script changes in this directory. The harness, control and
candidate hashes matched the four-module run. The combined data is
in results/scaling.9CJJf6sJ/scaling.json. Each directory below contains
order.txt with raw run IDs, history.json and history.svg. The commands
and observations live in results/RUN/measurements.jsonl.

| Modules | Directory |
|---:|---|
| 4 | results/retries.pqMwzrom |
| 16 | results/retries.AmDaNG2x |
| 48 | results/retries.Z0sS8oXQ |
| 96 | results/retries.HhbhidhL |
