# Does checking first pay for itself on a repeated failing revision?

After a four-module instrumented pilot, predict that checking first costs
more for the first failure but pays back within three identical attempts.
Primary outcome is paired developer minus defensive elapsed time, including
the check, after one, two and three tests. Report every pair and medians.
Use four fresh blocks in balanced order on the 96-module graph, then one
separate instrumented block for admission. No pooling between runs.
Each session starts with one passing test invocation to populate its own
cache. Exclude this setup from post-edit totals. No additional warmups.

## Replay

From the repository root in nix develop, with dependencies provisioned,
choose a temporary root outside the checkout. On this host /tmp had
less than 1 GiB free, so we used disk-backed scratch space.

```bash
export TMPDIR=$(mktemp -d "$HOME/repair-lab.XXXXXXXX")
export BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1
cargo build --offline
cli=target/debug/bloodwork
args=(BW-002 --experiment repair-loop --language blood --profile standard
      --seed 42 --modules 96 --functions 24 --timeout 120 --warmup 0)
"$cli" study plan "${args[@]}" --iterations 4
"$cli" study run "${args[@]}" --iterations 4 > "$TMPDIR/timed.json"
id=$(jq -er .id "$TMPDIR/timed.json")
"$cli" results verify "$id"
"$cli" study compare BW-002 --run-id "$id" | jq .repair_loop
"$cli" study export BW-002 --run-id "$id"
"$cli" study run "${args[@]}" --iterations 1 --query-profile
```

Inspect results/RUN/measurements.jsonl for raw streams and the profiled
run's admit lines. The exported report and findings are under dist/BW-002/RUN.
Use --profile smoke without the module, function and iteration overrides
for a short trial. The four workflows run as an opt-in group. Each block
rotates the order developer, defensive, control, agent by one position in
the list developer, defensive, agent, control. No concurrent trials.

## Fixture and correctness

The existing E26 heart graph supplies 96 arithmetic tests and a shared
Adjustment enum. This variant adds derived ordering, a priority function
and a 97th test. The test asserts that Fixed takes priority over Double.
The initial implementation compares tags using Less. Reversing the
declaration order changes this comparison but preserves the named matches
used by the arithmetic. The generated project has 10,955 lines, 2,498
functions, 97 types and 95 graph edges in one package. This is a new
workload, incompatible with earlier enum documentation timings.

* Developer reverses the variants and runs test three times.
* Defensive makes the identical edit, then runs check once and test three times.
* Scripted agent reverses the variants, tries Equal, then fixes the
  comparison with Greater. Each revision receives one test invocation.
* Passing control applies the reorder and Greater together before three tests.

Every invocation uses Blood's JSON interface. The harness requires the
named assertion to fail on the broken revisions, every arithmetic test to
pass, matching exit status and consistent cached and executed counts.
Pairs require matching source hashes and per-test outcomes. The check
validates the program's types while the priority assertion remains false.
The scripted sequence measures compiler and test time only. No inference
or user behavior was measured.

## Observed results

Linux x86_64, i7-7700K, Blood 0.0.23 (#1b505c10), standard store
#ce5d0f30, daemon off. Each workflow uses one fresh project cache per
block. These are local observations on a shared desktop with little
free disk and occupied swap. OS page cache and clock rates were uncontrolled.

| Post-edit workflow | Median total ms | Median maximum RSS MiB | Median cache growth MiB |
|---|---:|---:|---:|
| Developer | 3795.95 | 447.36 | 5.32 |
| Defensive | 3360.81 | 332.61 | 64.82 |
| Scripted agent | 3731.33 | 446.60 | 5.45 |
| Passing control | 1800.33 | 444.81 | 5.32 |

RSS is the maximum process peak per session after priming. Growth is
allocated project cache bytes at the end minus bytes after priming.
Totals sum subprocess wall time. They exclude harness work between calls.

| Direct minus check-first ms | One test | Two tests | Three tests |
|---|---:|---:|---:|
| Block 1 | -742.11 | -144.78 | 480.47 |
| Block 2 | -1085.18 | -518.61 | 54.31 |
| Block 3 | -534.26 | 136.34 | 799.45 |
| Block 4 | -815.36 | -222.07 | 389.81 |
| Median paired saving | -778.73 | -183.43 | 435.14 |

Checking first delayed every first failure. By the third test it saved
time in all four blocks. The gain varied widely. These observations do
not justify always checking first, particularly when the next action is
a source edit. The scripted agent lacks a paired check-first arm.

Both failure workflows executed 97 tests on the first post-edit run and
one on each retry, reusing the other 96. Both scripted fixes also reran
only the priority test. Passing control retries reused all 97 results.

In the separate profiled block, direct retries reported full with one edit.
The test head stayed at the original revision while evaluated changed.
Checking first advanced the head. Subsequent tests reported checkout_edit
with zero edits. The passing control retries emitted no admission line.
The release documents invalidation of whole-run replay on failure in
compiler/drive/test_run/replay.blood at f3fc22cb0beab5bef698feaf274a7d472deb61af.
This explains why a failed suite cannot use the same shortcut as a clean
pass. It leaves open whether the driver can reuse preparation safely
while rerunning every owed test. The experiment does not establish that
automatically advancing the accepted head would be safe.

Local bundle IDs on a working tree based on 01353b3

* Four-module profiled pilot 1798271010427517769-1209557
* Timed 1798271035056307833-1214851
* Instrumented 1798271130030011266-1227938

The same executable ran all three. Analysis and regression tests were
being added during the campaign, so the instrumented bundle's working
tree inventory includes edits absent from that executable. Use the timed
bundle's source inventory for the original runner. The paired report
was added after timing and regenerated from raw observations. The original
runner assigned the hub's theoretical impact to unchanged retries too.
Use changes and revision for those rows. Current runs omit that estimate
when the revision is unchanged. No timing or validation criteria changed.

See PROTOTYPE.md for the function-body control, driver investigation and
local candidate that reuses checkout state for a narrow class of enum edits.

See UPSTREAM.md for the standalone patch against upstream after #7034,
the checked-baseline reproducer and the release campaign instructions.

See HISTORY.md for the four-module follow-up comparing unchanged
retries after test-first and check-first setup on the same upstream base.

REMEMBERING.md follows the same failure for 50 unchanged retries and
reports when upstream overtook the patch on CPU and elapsed time.

SCALING.md repeats the crossover study with 4, 16, 48 and 96 modules.

FACTORS.md varies module count and test grouping independently while
keeping all 96 arithmetic assertions and their expected values fixed.

[FANOUT.md](FANOUT.md) varies the number of enum users at a fixed project size and compares query counters with test reuse.

[RESTAGE.md](RESTAGE.md) tests whether publishing a staged enum reorder removes repeated query work.

[ANCESTOR.md](ANCESTOR.md) traces why restaging increases first-failure checks and tests reuse of the previous test cache.

[REUSE.md](REUSE.md) tests exact-coverage reuse against invalid cache inputs and compares four development builds.

[PREPUB.md](PREPUB.md) specifies the clean replication, mirrored blocks and adapted Soft Serve transfer test.
