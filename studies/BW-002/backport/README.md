# Testing the constant fast path in Blood 0.0.23

Can a same-kind constant edit reuse the checkout without losing documentation,
cached caller diagnostics or executable updates? This is a local intervention
on a pinned release. Keep the ordinary Bloodwork compiler and historical
bundles unchanged.

## Source evidence

The release driver constructs a candidate definition. If the slots and
stored form are unchanged, it can continue. After checking that the old
and new declaration tags agree, it permits in-place updates only for
functions and tests. Other changed forms return NonFnEdit and fall through
to the slower import path. A documentation change can alter the stored
form without changing the executable value.

https://github.com/anomalyco/blood/blob/f3fc22cb0beab5bef698feaf274a7d472deb61af/compiler/drive/session/edit.blood#L775-L791

Upstream merged a broader change for constants and structs in PR 6013.
The dev checkout inspected here was 9a5ab528c79c7adf10c0842699e20349e67fe60a.
Bloodwork's narrow backport adds only Const to the existing same-tag
allowlist. It preserves checks for identity, visibility, trust, batch and
tag changes. A constant's contribution in MethodIndex.contribution depends
on its name and visibility. Do not extrapolate this reasoning to enums,
traits, impls or services. The patch contains context from Blood, copyright
2026 Anomaly, MIT.

https://github.com/anomalyco/blood/pull/6013

https://github.com/anomalyco/blood/blob/f3fc22cb0beab5bef698feaf274a7d472deb61af/compiler/query/ingest.blood#L269-L294

## Local reproduction on Linux x86-64

Use the Bloodwork Nix shell. Allow several GiB each of RAM and storage.
Choose a new directory outside Git and keep it until you have reviewed
the logs. The download is a provisioning step. The build script checks
the archive digest before unpacking. Reuse the archive offline if available.

```sh
nix develop
make build
lab=$(mktemp -d "$HOME/bw-local.XXXXXXXX")
rev=f3fc22cb0beab5bef698feaf274a7d472deb61af
curl --fail --location "https://codeload.github.com/anomalyco/blood/tar.gz/$rev" -o "$lab/src.tar.gz"
tools=studies/BW-002/backport
dest="$lab/build"
bash "$tools/build.sh" "$lab/src.tar.gz" "$dest"
export TMPDIR="$dest/tmp" BLOOD_THREADS=4 BLOOD_JOBS=4
for arm in control candidate; do
  route=full
  if [ "$arm" = candidate ]; then route=checkout_edit; fi
  EXPECT_ROUTE="$route" PATH="$dest/$arm-bin:$PATH" bash "$tools/check.sh"
  PATH="$dest/$arm-bin:$PATH" make pressure-revisions LANGUAGE=blood TOPOLOGY=heart FLAGS=--query-profile
done
```

Each binary gets its own standard store. The source build cache is shared
for the two build commands. Each test or measurement gets fresh project
storage. Both compilers report 0.0.23, so distinguish the binaries by their
fingerprints. The driver builds use --dev. These are instrumented runs,
unsuitable for comparison with optimized release timings. Inspect the
edited checks in each measurements.jsonl, especially stderr's admit line,
the JSON rechecked count, and executable validation outcomes.

## Local verification

On x86_64 Linux the release compiler in Nix (#1b505c10) built the control
(#abe8a928) and candidate (#0cb04137) with store vintage #ce5d0f30.
Each sealed its own 383-file standard store. The release compiler checked
the edited driver and lint completed with three needless_clone advisories
in an untouched helper. The control and candidate both passed check.sh.

The regression changes only the documentation first and confirms that
show --docs returns Revision B. The program still outputs 7. Updating
the value changes the executable output to 9. Changing the type to bool
must produce type_mismatch at probe.read in another file. Restoring u64
with a new value produces 11. Both binaries ran the nonzero test.
These checks exercise one caller. They do not establish correctness for
every supported declaration or replace upstream's full compiler tests.

The instrumented BW-002 runs used the same four-module heart, hub target,
seed 42, four workers and one block per binary. The control ran first.
Run IDs refer to local result bundles at Bloodwork revision 3fe719d.

- Control 1798261841534877992-732134
- Candidate 1798261886924530848-732908

To inspect a run, replace RUN with the ID printed by the harness.

```sh
target/debug/bloodwork results verify RUN
jq -r 'select(.operation=="check") | [.edit, .elapsed_ns, .rechecked_definitions, (.stderr|split("\n")[0])] | @tsv' results/RUN/measurements.jsonl
```

All 56 records passed validation and both bundles verified. The source
hashes before and after each operation matched between arms. The table
shows one elapsed check per cell, including launch and profiling.

| Edit | Control ms | Candidate ms | Definitions rechecked by each |
|---|---:|---:|---:|
| E22 private ordinary | 82.62 | 80.97 | 0 |
| E23 private triple slash | 2803.38 | 104.02 | 1 |
| E24 public ordinary | 81.32 | 93.74 | 0 |
| E25 public triple slash | 2790.63 | 100.14 | 1 |

Both triple-slash edits changed from full to checkout_edit. The control's
import counter was 2515.08 and 2516.74 ms respectively. The candidate
reported 53.80 and 52.91 ms. Ordinary edits stayed on checkout_edit.
The intervention removed the expensive fallback in this fixture while
preserving the recheck. Timing variability and order effects remain
unmeasured. Recheck the next official release before changing the pin.
