# Investigation log

Inspected the repository default branch at 96e70d8f67875c1a227fea91b5f91a2ad95b0e83.
For all runnable examples and API decisions we then selected the release tree
f3fc22cb0beab5bef698feaf274a7d472deb61af (v0.0.23). Source and binary
identities are different fields. The Linux x86-64 executable reports
blood 0.0.23 (#304e45c1, store vintage #ce5d0f30). Use the tag tree to
audit every path below.

https://github.com/anomalyco/blood/tree/96e70d8f67875c1a227fea91b5f91a2ad95b0e83
https://github.com/anomalyco/blood/tree/f3fc22cb0beab5bef698feaf274a7d472deb61af
https://github.com/anomalyco/blood/releases/tag/v0.0.23
https://blood-lang.org

## Installation and bootstrap

README.md and tools/install/install.sh describe a home installation.
The archive already contains blood, blood-dev, share and a sealed std-store.
We verified the Linux download against SHA256SUMS.txt. See nix/blood.nix
for hashes and the exact source archive. No installer is required.
The compiler is written in Blood. compiler/README.md maps syntax, check,
own, BIR, native dev backends, LLVM, link, query, store_v2 and drive.
The release seed manifest .github/release/seed.json names v0.0.22 and
platform hashes. tools/build-linux-compiler-release.sh and tools/k2-stage2.sh
cover seed, self-build and smoke gate. A development compiler target is
blood build --dev blood.drive.main -o compiler-out in a source checkout.
We built the standard store from source with the patched binary. Full
bootstrap and reproducible compiler binary comparison remain untested.

## Reading map for replication

- docs/guide/packages.md and workspace.blood define package roots,
  entrypoints, deps, test_deps, capabilities, grants and package.lock.
  A .Blood dependency can fetch the compiler tag. BW-005 copies pkg/verify
  locally with its original glob path, then tests only probe/main.blood.
  BLOOD_TOOLCHAIN=local and BLOOD_TOOLCHAIN_AUTO=0 suppress selection
  downloads. We also disable call recording and daemon opt-in.
- docs/compiler-workflow.md, compiler/drive_core/paths.blood and
  compiler/drive/cli/resolve.blood cover cache placement, store overrides
  and std discovery. v0.0.23 moves the default cache outside projects.
  v0.0.22 release notes also record enforcement of private field reads
  across packages. We did not run a historical comparison.
- docs/guide/effects.md, std/sys, std/sim and std/tasks_det_tests.blood
  show scoped service resolution, memory filesystems and virtual time.
  docs/guide/testing.md describes seeded Tape, shrinking and replay.
  pkg/verify/model.blood and break_gate_tests.blood distinguish Proved,
  Bounded and Violated. The assertions in BW-005 require specific verdicts.
- docs/guide/ownership.md, compiler/own/strict_tests.blood and
  compiler/check/refine_tests.blood show moves, exclusive access and
  static range checks. See .github/SECURITY.md for upstream caveats.
- docs/guide/concurrency.md warns that deterministic native forks can
  run inline. BW-006 explicitly selects VM fibers. docs/guide/ffi.md and
  docs/targets.md cover WASI and freestanding exports. examples/easyracer
  and examples/c-host illustrate larger integrations. Neither was benchmarked.
- editors/README.md lists TextMate, Neovim, Zed and Sublime support.
  compiler/lsp implements blood lsp over stdio with diagnostics, hover,
  definition, symbols and folding. Completion, rename and references are
  listed as absent. Editor integration remains untested. skills/blood/SKILL.md
  is the official agent guide. No skill was installed or used as model input.

## Relevant open reports at inspection

These describe upstream reports, not independently reproduced defects.
Issue 6579 concerns the sleep lint firing under simulated time. Issue
6577 concerns refined CLI fields. Issue 6522 proposes cache reuse across
worktrees. Our fixtures avoid relying on any of these behaviors.

https://github.com/anomalyco/blood/issues/6579
https://github.com/anomalyco/blood/issues/6577
https://github.com/anomalyco/blood/issues/6522
