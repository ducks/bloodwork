# Which part of a failed run can Blood reuse?

The previous trial combined a red test with a structural edit. To separate
those factors, keep the assertion, operands, starting store and expected
failure fixed. Either invert the direction of the comparison inside the
function or reverse the two payload variants. Test twice before running
check, then test once more. Run in fresh caches in the Bloodwork Nix shell.

```bash
export BW_LAB=$(mktemp -d "$HOME/bw-admission.XXXXXXXX")
export TMPDIR="$BW_LAB"
for mode in body failing; do
    bash studies/BW-002/reorder/repeat.sh "$(command -v blood)" "$mode"
done
```

On packaged Blood 0.0.23 (#1b505c10) the body edit used checkout_edit
with one edit twice. The payload reorder used full with one edit twice.
Both kept the original head, executed one failing test and reused the
other pass on both attempts. After check, both reported checkout_edit
with zero edits and reran the failure. A red test alone is insufficient
to explain a full import. One pending edit can be cheap to stage.

## Source trace

Prototype base d576b902ae36e786a70b759f84cece96115b9843 contains the
documentation guard from issue 7021 on 0862056099fed0d158868b3374e963ac311f0301.
Consult the following paths at that fork revision.

https://github.com/ducks/blood/tree/d576b902ae36e786a70b759f84cece96115b9843/compiler/drive

* test_run/replay.blood invalidates run replay on verdict failure.
  Individual valid passing observations can still survive.
* test_run/exec/entry.blood opens the test store with ephemeral
  authority on ordinary writable runs. It captures the pre-edit pin
  and keeps staged-only heads separate from accepted reachability.
* session/edit.blood admits and stages the checkout. Its initial
  staged publication path requires a cold workspace. The warm edit
  path evaluates against the existing base. checkout_edit_build_draft
  rejects enum changes outside the docs guard with NonFnEdit. A miss
  tries the library overlay before falling back to full staging.
* ../ingest/frozen_bind.blood collects variant names as reserved members.
  ../ingest/stage_v3/names.blood reasserts those claims. Renames and
  additions can change name resolution even with the same definition ID.

## Local intervention

permutation.patch reuses the established checkout and draft machinery.
It changes no replay, execution, store publication or cache permissions.
It re-evaluates the pending edit on every attempt. There is no persistent
snapshot of a failed run.

For a public unit-variant permutation the guard requires the same bound
slots, unique names, identical sets, no payloads or variant attributes
and no new generic parameters. It restores the previous variant list in
a temporary decoded copy and compares encoded definitions. It also
compares the enclosing indexed bytes after substituting the old form,
including sidecar and bucket checks. The actual UpdateDef uses the new
order. Derived ordering and matching must see the changed tags.
The earlier payload fixture is intentionally outside this guard.

The guard is exploratory. Normalized definition equality does not
establish that every catalog user treats ordering identically. Test
other derive outputs, cross-package name conflicts, removal, explicit
representations, scoped tests, read-only stores and longer mixed edit
histories before considering upstream use. A general cache of failed
preparation would require separate authority and invalidation analysis.

## Rebuild

Use an absolute scratch directory with room for a compiler checkout,
object cache and two standard stores. Provision the fork once. Keep
compiler builds and study caches outside the source trees.

```bash
nix develop
cargo build --offline
probe="$PWD/studies/BW-002/repair-loop"
pair=$(mktemp -d "$HOME/bw-permutation.XXXXXXXX")
mkdir "$pair/tmp"
git init "$pair/pin"
git -C "$pair/pin" fetch --depth=1 https://github.com/ducks/blood d576b902ae36e786a70b759f84cece96115b9843
git -C "$pair/pin" checkout --detach FETCH_HEAD
export TMPDIR="$pair/tmp" BLOOD_CACHE_DIR="$pair/bootstrap-cache"
export BLOOD_OFFLINE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
export BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_DAEMON=0
unset BLOOD_DB
(
  cd "$pair/pin"
  blood build --dev blood.drive.main -o "$pair/control"
  git apply "$probe/permutation.patch"
  blood check compiler/drive/session/edit.blood
  blood build --dev blood.drive.main -o "$pair/candidate"
  blood test -k "checkout_edit admits enum documentation" compiler/drive/session/edit_tests.blood
)
bash "$probe/guard.sh" "$pair/control" full
bash "$probe/guard.sh" "$pair/candidate" checkout_edit
bash studies/BW-002/backport/stores.sh "$pair"
bash "$probe/prototype.sh" "$pair"
```

The local control was the earlier build from the fork. The native test
extension was written after the candidate binary was built. It exercises
the patched sources under the packaged compiler. Both local binaries
use their own sealed standard store in the large experiment.

The first control probe assumed every failure would emit an admission
line. The duplicate name was rejected during loading instead. The
corrected probe checks the load diagnostic explicitly. Compare warm
versus clean answers on success and diagnostics on failure.

Run one instrumented 96-module block per binary, control first.
Require identical source hashes, test outcomes, execution and cache
counts, check answers, head and evaluated identities across both builds.
Check that the original head persists during repeated failures, and that
the priority test actually executes each time. Keep missing admission
lines unknown. Treat timing only as descriptive. This single ordered
pair cannot estimate a reliable speedup. The earlier release measurements
are a separate population.

Patch context from Blood, copyright 2026 Anomaly, MIT.
See ../backport/BLOOD-LICENSE.

## Findings on Linux x86_64

The focused native regression executed once and passed. The warm reordered
store image and indexes matched a clean import. The driver check and lint
completed successfully with lint advice. Both small probes agreed with
clean checks on the six revisions. The control used full for the reorder
and restoration, the prototype used checkout_edit. Both used full on the
rename and addition. Both rejected the duplicate variant at load.

The two instrumented development builds produced 34 validated command
observations. Totals sum elapsed_ns after the priming test. RSS is the
maximum command peak after priming, in MiB. See README.md for the four
workflow definitions and machine constraints.

| Workflow | Control s | Candidate s | Control RSS | Candidate RSS |
|---|---:|---:|---:|---:|
| Developer | 23.079 | 9.180 | 503.55 | 321.59 |
| Defensive | 14.466 | 9.573 | 389.87 | 293.27 |
| Scripted agent | 19.830 | 10.433 | 498.95 | 319.25 |
| Passing control | 7.535 | 4.229 | 497.32 | 319.91 |

The direct failure sequence went from 7.993, 7.837 and 7.249 seconds
to 3.977, 2.587 and 2.616 seconds. Both compilers ran 97 tests after
the edit, then one failing test per retry with 96 cached passes.
The candidate reported checkout_edit with one pending edit each time.
Both retained the original head and evaluated the same changed revision.
The explicit check advanced the head in both defensive workflows.
On the candidate it cost slightly more in total than three direct attempts
in this block. The scripted wrong fix still failed, the repair passed,
and the passing control reused all tests on unchanged repeats.

The important result is that this class of edit can avoid full import
even on the first failure. The candidate still pays for reapplying the
edit and running the test. One control-first pair on a shared machine
with profiling enabled cannot distinguish a stable effect size from
ordering, page cache and host load. Run counterbalanced unprofiled blocks
before quoting a performance estimate.

Local evidence

* Control run 1798300976911360153-1638879, binary SHA-256 107c8d45b6668d6c6704e4be6dc64ebdc92c421910a105f92e1791fd3f06bf6c
* Candidate run 1798301083531359080-1649731, binary SHA-256 96501c806f46832e16b0bb28c9f7bc9c4ed409205d8d9895e0cd530d7553928f
* results/repair-pair.ljSx87Ip/comparison.json

Both result bundles passed integrity verification. To check that the
comparison rejects altered exit status, source revision and evaluated
identity, pass the printed campaign directory to the mutation check.

```bash
python3 -B studies/BW-002/repair-loop/test_compare.py results/repair-pair.ljSx87Ip
```

See CAMPAIGN.md for the counterbalanced, unprofiled follow-up and the interrupted session.
