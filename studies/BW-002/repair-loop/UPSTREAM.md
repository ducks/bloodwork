# Public unit enum reorders after #7034

A pure reorder preserves the names in the catalog. It can still change
derived ordering. Can the driver update the definition in place and
rerun the affected test without a full import?

Base https://github.com/anomalyco/blood/commit/1e9b6be604e488535a86fd21174e84b241bae628

Local compiler commit `3395c7012c1fbbc1437e21bdf4a36c5f37718b05`.
The portable diff is unit-permutation.patch. ISSUE.md contains a minimal
Bash reproducer. This candidate is independent of the documentation
change in https://github.com/anomalyco/blood/issues/7021 and builds on
the checkout path extended in https://github.com/anomalyco/blood/pull/6825.

## Admission evidence

Development builds on x86_64 Linux, using separate standard stores.
Each cell gives the query profile path and edit count on the first
failing test invocation and the unchanged retry.

| Setup | Upstream | Patched |
|---|---|---|
| Successful test | full 1 → checkout_edit 0 | checkout_edit 1 → checkout_edit 1 |
| Successful check then test | full 1 → full 1 | checkout_edit 1 → checkout_edit 1 |

In the first row upstream advances the staged head after fallback.
See https://github.com/anomalyco/blood/pull/7034. Avoiding fallback also
foregoes that advance. Reapplying one edit on every retry could cost
more than the upstream zero-edit retry. Measure that separately. The
second row isolates the remaining repeated full import.

Both compilers detected the changed priority, preserved the arithmetic
pass and passed again after restoration. Clean and warm test dependency
cones and verdicts agreed. Snapshot identities can depend on store
history, so staged.sh checks stable evaluated identity within retries.
The native regression checks accepted keys, images and indexes against
clean import. Renames and additions still fell back and produced the
same diagnostics as clean checks. Duplicate names failed during loading.

The guard checks unique public fieldless variants without attributes
on a non-generic enum. It compares hydrated definitions after normalizing
order, checks resolved slots and compares indexed forms after restoring
the old canonical bytes and stems in a temporary copy. The update uses
the actual edited order. Review should focus on order-sensitive catalog
consumers and the extra cost of verifying the guard.

## Rebuild on a quiet Linux host

Start at the Bloodwork root. Allow ample scratch space for two builds,
stores and caches (budget at least 20 GiB). The fetch provisions source.
The build uses the shell's pinned bootstrap. Use a fresh pair directory
each time. Select dev instead of release for a development build.

```bash
nix develop
set -euo pipefail
cargo build --locked --offline
probe="$PWD/studies/BW-002/repair-loop"
lab=$(mktemp -d "$HOME/bw-upstream.XXXXXXXX")
repo="$lab/blood"
pair="$lab/release"
git init "$repo"
git -C "$repo" fetch --depth=1 https://github.com/anomalyco/blood 1e9b6be604e488535a86fd21174e84b241bae628
bash "$probe/build-pair.sh" "$repo" "$pair" release
export TMPDIR="$pair/tmp"
bash "$probe/guard.sh" "$pair/control" full
bash "$probe/guard.sh" "$pair/candidate" checkout_edit
for arm in control candidate; do
    bash "$probe/staged.sh" "$pair/$arm-bin/blood" | tee "$pair/$arm-admission.txt"
done
bash "$probe/campaign.sh" "$pair" checked | tee "$pair/campaign.log"
out=$(head -1 "$pair/campaign.log")
python3 -B "$probe/test_campaign.py" "$out"
```

The checked campaign uses 96 modules, 24 functions per module, seed 42,
four workers and four sessions in control/candidate/candidate/control order.
Each session contains two blocks covering developer, defensive, agent and
passing control workflows. Of 168 commands, 64 are setup checks and tests.
Exclude both setup commands from post-edit costs. Keep the raw bundles,
order.txt, paired.json, revision.txt and admission logs. Compare paired
total CPU, maximum process RSS and elapsed time per workflow. Include
regressions. Four pairs per workflow support exploratory observations only.

The historical test-first audit assumes a stationary head. Use checked
for this revision. A test-first comparison across #7034 needs a separate
audit permitting different head histories while verifying identical
outcomes. Do not pool the earlier prototype's timing data with this
candidate. Development probes establish behavior only. The release
build recipe and full checked timing campaign await a quiet machine.
