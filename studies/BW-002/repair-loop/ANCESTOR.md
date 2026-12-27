# Does the staged advance strand the test query cache?

## Findings · 26 December 2026

The old test query cache survived the staged advance. The ordinary
lookup found the generation-one seal at generation two but attached
no parent. The exact pin had changed and the older-cache lookup
required a workspace borrow directory, absent after test-only setup.
Letting the existing exact-coverage ancestor check run in this case
restored proof reads and reduced first-failure checks at both fanouts.

| Enum users | Probe | Attached older cache | Proof reads | Checks | Producers | Cached passes |
|---:|---|---|---:|---:|---:|---:|
| 96 | off | no | 0 | 675 | 3,870 | 0 |
| 96 | on | yes | 10,982 | 98 | 397 | 0 |
| 1 | off | no | 0 | 675 | 3,872 | 95 |
| 1 | on | yes | 12,111 | 3 | 17 | 95 |

All four edits took checkout_edit with one edit and advanced the
staged head. All four retries attached generation two directly,
admitted zero edits, produced zero checks and producers, reused
96 passes and executed the failing priority assertion. The off/on
pairs matched on source revisions, head and evaluated snapshots,
cone hashes, verdicts and cache flags. Even the one-user case retained
compatible query coverage despite reusing 95 test passes on the edit.

The 98 and 3 checks match the earlier permutation candidate's counts.
Producer counts were one lower at both endpoints. The probe establishes
the cause of the extra checks in these runs. It does not show the
elapsed cost or establish that broader ancestor reuse is safe. Before
timing, test mismatched coverage, mixed seals, missing deltas and an
unrelated broken edit. Keep the diagnostic change out of normal builds.

## Local evidence

All four profile bundles verified (12 commands). See
results/ancestor.QZOOHkYj/ancestor.json, order.txt and inputs.sha256.
Each ID maps to results/RUN/measurements.jsonl. Inspect stderr for
bw-parent, query and replay. The small function-body and enum guards
passed including restoration, checked-head stability and clean failure
comparison. The first attempt stopped on cache_inside_checkout at
the clean reference under /tmp. See guard-incomplete.log, clean.json
and clean.exit. The complete rerun used /dev/shm. See guard.log.
The targeted upstream open_ancestor_cache test passed. See test.log.

Linux x86_64, four workers, daemon off, Bloodwork atop eb96124,
Blood 0.0.23 bootstrap #1b505c10. The diagnostic development build used
the restaged source from RESTAGE.md with only ancestor.patch added.
One instrumented session per cell. Keep these separate from timing.

## Protocol before running the probe

RESTAGE.md observed 98 checks for the permutation candidate and 675
for restaging. Both admitted one checkout edit. The candidate read
19,771 proofs and restaging read none. Test whether the old test
cohort seal is still present but no longer eligible as an exact parent.

Build one diagnostic compiler atop restage.patch. Run it twice per
fanout with fresh caches. BW_ANCESTOR=off records the existing decision.
With on, when the workspace borrow directory is absent, try the existing
open_ancestor_cache with cross-root reuse disabled for an older seal
at the committed head. Retain the ordinary scope, snapshot, library and
delta checks. Trace the surviving parent immediately before seed_std.
No timings from these profiles enter the timing study.

Use the 96-module FANOUT fixture, four workers, seed 42, test-first
setup, one reorder and one unchanged retry. Run 96 users off then on,
then one user on then off. Predict that both 96-user edits open a
generation-one seal at generation two. Off should attach no parent and
produce 675 checks. On should retain an ancestor, read proofs and
return toward 98 checks. Both retries should use generation two
directly. One user tests whether narrower test selection limits reuse.
Treat disagreement on source, passing tests, named failure, cones,
cached flags or store history as a failed comparison.

## Reproduction

In the Bloodwork Nix shell follow RESTAGE.md to provision the original
development pair. Use a fresh third directory. The ancestor option adds
the diagnostic patch after the permutation and restaging patches.
Use a scratch directory outside both checkouts.

```bash
set -euo pipefail
cargo build --locked --offline
p=studies/BW-002/repair-loop
probe=$lab/ancestor
bash "$p/build-restage.sh" "$repo" "$probe" "$pair" ancestor
export TMPDIR=$(mktemp -d /dev/shm/bw-parent.XXXXXXXX)
BW_ANCESTOR=on bash "$p/restage-guard.sh" "$probe/candidate-bin/blood"
bash "$p/ancestor.sh" "$probe" "$TMPDIR" | tee "$lab/ancestor.log"
out=$(head -1 "$lab/ancestor.log")
python3 -B "$p/ancestor.py" "$out" > "$out/ancestor.json"
```

## Reading the pinned compiler

Paths refer to Blood 1e9b6be plus the patches above. In
compiler/drive/test_run/exec/run.blood, k2_execute supplies borrow_dir
when the workspace has a sealed HEAD. A test-only project can have a
cohort HEAD under k2-tests/bundle without a workspace seal.
In compiler/query/cache/verdict.blood, admits_parent requires seal.pin
to match the requested pin. In compiler/query/wave/engine.blood,
run_query_resident uses the durable owner to choose this pin.
attach_selected_parent normally gates the older-seal path on borrow_dir.
open_ancestor_cache with false requires identical coverage and an unmixed
seal. It checks the stored snapshot and can load its delta. The wave
can still discard that parent before seed_std, including for a missing
delta, a library change or a wide edit. The diagnostic prints the parent
after those decisions. In compiler/query/cache/std_proofs.blood, seed_std
returns immediately when a parent survived.
