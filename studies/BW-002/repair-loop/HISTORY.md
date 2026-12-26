# Does starting with a check change the price of a retry?

Before timing, predict that on the staged-only baseline the candidate
will spend more CPU on the two unchanged retries combined. Upstream
can advance the staged head on fallback. On the checked baseline
predict the opposite. Separately report the first red invocation and
three-command total, elapsed time and maximum RSS. Compare only the
developer workflow. Keep all other workflows in the bundles.

Use four modules, four functions per module, one iteration per fresh
session and two pairs per setup in the order in history.sh. Exclude
step zero. No profiling or additional warmups. Compare source hashes,
dependency cones and verdicts across all eight developer sequences.
Allow different store histories. Inspect whether the head advances
and reject cached failures. Do not infer the admission path from time.
These are development builds on a shared machine, an exploratory pilot.

## Replay

From the repository root in nix develop, build the control and candidate
as in UPSTREAM.md with the final build-pair.sh argument set to dev.
Use the pair's absolute path. Both compilers need their own standard
store. Run this pilot separately from the 96-module release campaign.

```bash
cargo build --locked --offline
probe=studies/BW-002/repair-loop
bash "$probe/history.sh" "$pair"
# Set out to the results/history.XXXXXXXX folder printed above.
while read -r trial id; do
    target/debug/bloodwork results verify "$id" || exit 1
done < "$out/order.txt"
python3 -B "$probe/history.py" "$out" > "$out/history.json"
first=$(awk 'NR==1 {print $2}' "$out/order.txt")
python3 -B "$probe/test_history.py" "results/$first/measurements.jsonl"
```

Each session uses a separate cache per workflow. Test-first starts with
one passing test command. Check-first adds a successful check before
that command. Both then reverse the variants and run test three times.
Only the first invocation sees a changed file relative to the preceding
command. CPU sums child user and system time. Elapsed time sums command
durations. Each phase's RSS is its maximum command peak. Differences
are control minus candidate. Sessions 1 and 2, then 8 and 7, measure
test-first. Sessions 4 and 3, then 5 and 6, measure check-first.
Arithmetic and rejection tests operate on a copy of the first session.

## Why compare two histories?

At 1e9b6be, staged_fallback_digest accepts NonFnEdit for a staged-only
head and declines NoFallback. A successful check seals the baseline.
The documentation and the source distinguish an accepted head from
a staged-only one. Updating an accepted head after a failed test would
be a separate change in behavior.

https://github.com/anomalyco/blood/blob/1e9b6be604e488535a86fd21174e84b241bae628/compiler/drive/session/checkout/store.blood

In the separate two-test staged.sh probe, the unchanged test-first retry
on upstream logged zero edits, zero producers and one graph page. The
candidate logged one edit, 13 producers and 189 pages. In the checked
setup both reported 13 producers and 179 pages, though admission differed
(full versus checkout_edit). These are profile counters in a smaller
fixture. They do not measure how much of the pilot's time each step took.

## Pilot on 2026-12-26

Bloodwork 93577a0 plus this study's scripts. Upstream 1e9b6be and
candidate 3395c70, both built with --dev, separate standard stores,
four workers, daemon and profiling disabled. Linux x86_64, i7-7700K,
shared desktop, swap nearly full. Each generated package had 147 lines,
26 functions, five tests and three edges. Seed 42. No inference ran.

Local campaign results/history.vVDDV0sC. The table below reports CPU
seconds, elapsed seconds and maximum RSS in MiB. The first column of
measurements covers the initial failure, the second covers both
unchanged retries together and the third covers all three commands.

| Session | Build and setup | First CPU / wall / RSS | Retries CPU / wall / RSS | Total CPU / wall / RSS |
|---|---|---:|---:|---:|
| 1 | control-test | 6.204 / 4.933 / 363.4 | 2.653 / 2.475 / 155.4 | 8.857 / 7.408 / 363.4 |
| 2 | candidate-test | 1.983 / 1.749 / 215.2 | 3.339 / 2.887 / 214.6 | 5.322 / 4.636 / 215.2 |
| 3 | candidate-checked | 1.923 / 1.673 / 213.9 | 3.035 / 2.588 / 214.6 | 4.958 / 4.261 / 214.6 |
| 4 | control-checked | 4.706 / 3.856 / 369.1 | 8.781 / 6.928 / 368.6 | 13.487 / 10.784 / 369.1 |
| 5 | control-checked | 4.760 / 3.799 / 367.8 | 8.826 / 6.959 / 368.7 | 13.586 / 10.758 / 368.7 |
| 6 | candidate-checked | 1.803 / 1.563 / 213.6 | 3.188 / 2.770 / 216.4 | 4.990 / 4.332 / 216.4 |
| 7 | candidate-test | 1.938 / 1.722 / 214.3 | 3.289 / 2.843 / 214.8 | 5.227 / 4.565 / 214.8 |
| 8 | control-test | 5.626 / 4.422 / 366.2 | 2.562 / 2.380 / 157.4 | 8.187 / 6.802 / 366.2 |

All eight bundles verified. All 152 observations met the expected
conditions, including intentional failures. The comparison used 24
post-edit commands. In every developer sequence the first red command
ran all five tests. Each unchanged retry reused four passes and reran
the failing priority assertion. The source revisions, dependency cones
and verdicts agreed. Only sessions 1 and 8 advanced the head on failure.

Both predictions held in both execution orders. Starting with a test,
the candidate spent 0.685 and 0.727 extra CPU seconds on the two
retries combined. Retry peaks grew by about 59 and 57 MiB. Starting
with a check, the same patch saved 5.746 and 5.638 CPU seconds on retries.
The first failure was cheaper with the candidate in all four pairs,
enough to reduce total CPU, elapsed time and maximum RSS over three
commands. A higher retry count could change that balance. This pilot
does not establish a crossover point or a release-build effect.

Next, vary the length of the unchanged retry sequence on the same
source. Keep staged and checked head histories separate. Check the
verdict on every invocation before comparing cumulative costs.

Local bundle IDs in session order

- control-test 1798306069845308048-2078933
- candidate-test 1798306119240147536-2080444
- candidate-checked 1798306158195130826-2081503
- control-checked 1798306196101752914-2082528
- control-checked 1798306250920719335-2083543
- candidate-checked 1798306306059129520-2084618
- candidate-test 1798306343653876416-2085568
- control-test 1798306380969785204-2086490
