# One byte before OFFSET

The pilot confounded marker, wording and length. We expect a higher median
paired check duration for the triple slash in Blood and more definitions
reported rechecked. No directional prediction for Cargo.

Use the four-module heart with seed 42, hub target, two private transforms,
one warmup block and ten measured blocks. Each arm starts from the same
uncommented baseline in its own workspace and store. Compare E21
(`//  Input offset`) with E04 (`/// Input offset`) immediately before
the public constant. Alternate the first arm by block. Pair within each
language and measured iteration, retaining only complete validated blocks.
Report the median of E04 minus E21 in milliseconds, individual signs and
the rechecked counts if reported. Preserve the original E03 fixture.
This is a local exploratory follow-up. Neither internal phase timings nor
a causal explanation can be recovered from check durations alone.

```sh
make pressure-comments TOPOLOGY=heart FLAGS="--target hub --iterations 10 --warmup 1"
```

## Local observations

Run 1798260392267213912-534663 at 5e79245 used Nix on an i7-7700K
running x86_64 Linux. Blood 0.0.23 reported #1b505c10, store #ce5d0f30.
Cargo 1.100.0 drove rustc 1.100.1. Keep this campaign separate from
the earlier pilot, which had a different compiler fingerprint and wording.
All 308 process records passed, including 28 warmup records. The total
covers 220 driver invocations and 88 executable validations.

| Check | Ordinary median ms | Triple median ms | Median paired difference ms | Triple longer |
|---|---:|---:|---:|---:|
| Blood | 19.58 | 434.89 | +415.29 | 10/10 |
| Cargo | 52.89 | 54.38 | +1.13 | 6/10 |

Paired differences in iteration order, rounded to 0.01 ms

- Blood — 403.55, 414.47, 412.20, 436.98, 489.32, 438.78, 403.88, 416.11, 412.49, 445.87
- Cargo — 3.77, −0.43, 1.78, 4.85, 1.07, −0.61, −0.32, 1.70, 1.20, −6.56

Blood reported a seal hit and zero definitions rechecked for every
ordinary comment. Every triple-slash edit missed the seal and rechecked
one of 33 definitions. Both arms reported cold=false and zero rebuilds.
Median compiler-reported peak RSS rose from 34.35 to 254.16 MiB.
Memory was an exploratory observation. The two directional predictions
held in this sample. Cargo's small differences went both ways.

## Where to look next

Run 1798260508829856608-552110 captured one instrumented pair.
Run 1798260531993758877-557464 repeated it with four counterbalanced
blocks. These 70 additional process records passed. Keep their durations
separate because profiling changes the work performed.

```sh
make pressure-comments LANGUAGE=blood TOPOLOGY=heart FLAGS=--query-profile
make pressure-comments LANGUAGE=blood TOPOLOGY=heart FLAGS="--query-profile --iterations 4"
```

Inspect stderr for the edited check in results/<id>/measurements.jsonl.
Across the five pairs, BLOOD_QUERY_PROFILE=1 reported checkout_edit
with zero edits for E21 and full with one edit for E04. In the four-block
repeat the compiler's import counter ranged from 6.92 to 20.77 ms for
E21 and 390.17 to 682.96 ms for E04. The slowest block is included.
The full label describes the admission route. The timer includes fallback
work, so these values cannot isolate parsing, filesystem access or the
time to check a definition. See the pinned implementation around lines
1040–1117 of compiler/drive/session/execute.blood.

https://github.com/anomalyco/blood/blob/f3fc22cb0beab5bef698feaf274a7d472deb61af/compiler/drive/session/execute.blood

Both edits insert a new comment above a public constant. This does
not establish the cost of revising existing documentation. Next, vary
visibility and edit existing text while holding the marker fixed.
These are observations from one host with uncontrolled page cache and
background activity. No language-wide ranking follows.

The original timing bundle predates the paired summary renderer. To
regenerate the analysis from a local bundle use make pressure-export
RUN=<id> and inspect dist/BW-002/<id>/findings.json and report.md.
The raw logs remain local. A fresh run receives a new ID.
