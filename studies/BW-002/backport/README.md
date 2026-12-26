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
