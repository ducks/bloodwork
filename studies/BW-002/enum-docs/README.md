# Does changing enum documentation require a full import?

See CAMPAIGN.md for the larger full-library experiment and overlap check.

Prediction before the trial: a one-byte documentation change on an enum
takes the full path on both release 0.0.23 and upstream 65572218. A guard
that proves the edit changed only the top-level documentation could retain
the checkout path. Adding a variant must still invalidate an exhaustive
match in another file, even if the same edit changes the documentation.

Use a two-file workspace with a minimal std namespace. This is a driver
regression probe. Its timing cannot be compared with the full-library
four-module project. Capture query profiles and JSON diagnostics separately.

## Replay from the Bloodwork Nix shell

Use an absolute path outside any checkout with room for a compiler build
and several GiB of cache. Provision Git sources once. The detached checkout
is disposable. Preserve the logs in the printed evidence directories.

```sh
nix develop
probe="$PWD/studies/BW-002/enum-docs"
lab=$(mktemp -d "$HOME/enum-research.XXXXXXXX")
mkdir "$lab/tmp"
export TMPDIR="$lab/tmp" BLOOD_CACHE_DIR="$lab/cache"
export BLOOD_OFFLINE=1 BLOOD_DAEMON=0 BLOOD_THREADS=4 BLOOD_JOBS=4
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
unset BLOOD_DB
rev=65572218369cb110259629c04a216f6f2ea23d91
git init "$lab/src"
git -C "$lab/src" fetch --depth=1 https://github.com/anomalyco/blood "$rev"
git -C "$lab/src" checkout --detach "$rev"
bash "$probe/check.sh" "$(command -v blood)" full
cd "$lab/src"
blood build --dev blood.drive.main -o "$lab/control"
bash "$probe/check.sh" "$lab/control" full
git apply "$probe/enum.patch"
blood build --dev blood.drive.main -o "$lab/candidate"
bash "$probe/check.sh" "$lab/candidate" checkout_edit
```

The fixture needs no packaged standard store. Each run uses a new local
cache and compares the warm error with the same source in a separate
empty cache. It checks that both documentation revisions become visible,
that the missing Green arm is diagnosed in probe.read and that Green
disappears from the displayed members after repair.

## Why the guard is narrow

The existing gate in compiler/drive/session/edit.blood admits functions,
tests, constants and structs after its usual checks. Enum variant edits
can change the set of reserved names. Upstream explicitly tests their
fallback in compiler/drive/session/edit_tests.blood. The proposed change
keeps that behavior for a variant addition.

The guard requires identical resolved dependency slots. It decodes the
proposed definition, puts the previous top-level documentation into a
temporary copy, then re-encodes it using the existing query and store
codecs. The result must match the old indexed bytes exactly. The real
update retains the new documentation. Decode or encoding errors decline
the optimization. This extra work on enum changes may be measurable.

Source and patch context are from Blood, copyright 2026 Anomaly, MIT.
See ../backport/BLOOD-LICENSE.

https://github.com/anomalyco/blood/blob/65572218369cb110259629c04a216f6f2ea23d91/compiler/drive/session/edit.blood

## Results on the minimal workspace

Both the packaged Nix 0.0.23 and the unmodified upstream build logged
full for the two documentation changes. The table compares the two
development builds from 65572218. Each ran the sequence once. The clean
addition used a separate empty cache, then the repair resumed the warm
sequence. A failed addition does not establish a new successful baseline.

| Step | Control path | Candidate path | Definitions rechecked by each |
|---|---|---|---:|
| Initial check | full | full | 2 |
| One-byte documentation edit | full | checkout_edit | 1 |
| Longer documentation | full | checkout_edit | 1 |
| Add Green and edit docs | full | full | 2 |
| Clean check with Green | full | full | 2 |
| Restore original variants with new docs | full | checkout_edit | 1 |
| Reorder variants and edit docs | full | full | 2 |

All three binaries showed the revised documentation, reported
non_exhaustive_match for Green in probe.read on both checks, accepted
the repair and displayed the new order after a successful reorder.
The runs cover a plain two-variant enum. Derived implementations, payloads,
member documentation, other consumers and larger workspaces remain open.
This experiment shows a path change. It does not measure a speedup or
establish that re-encoding is worthwhile across real projects.

Both dev binaries printed the same version. Local executable SHA-256 values
identify these particular builds. Rebuilds can differ.

- Control b9cf998feccd1956b1791e8f2fbe6f07c8c9f36d8b10ab0b6f1abadaf6fefa6d
- Candidate b3284adba67ad30a96b1fc2c94611c39e02fdd4fd1f26603c54eefc6be15829d

From Bloodwork, pass the control and candidate evidence paths printed
by check.sh to compare.sh. It checks the input edits and the compiler's
head, bindings, evaluated, roots, answers, diagnostics, ok and rechecked
fields. All seven comparisons matched locally. Raw logs are local only.

```sh
bash studies/BW-002/enum-docs/compare.sh results/enum-docs-65572218/{control,candidate}
```

On the patched upstream checkout the packaged compiler also ran the
existing driver regression below. One test was selected, executed and
passed. The full compiler suite and performance on large projects remain
untested.

```sh
blood test -k "checkout_edit updates const and struct forms in place" compiler/drive/session/edit_tests.blood
```
