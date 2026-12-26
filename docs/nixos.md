# Nix packaging notes

Enable nix-command and flakes. With them disabled, prefix commands as in
`nix --extra-experimental-features 'nix-command flakes' develop`.
Run make setup in the shell for the offline Cargo workflow. The default
Nix build vendors Cargo.lock separately and needs no setup step.

We found no suitable Blood compiler entry in pkgs/by-name/bl at the
locked nixpkgs revision or flake in the release tree. The package takes
the official fixed-output archive and keeps the skill data and license
beside the binary. Linux uses autoPatchelfHook with the compiler runtime.
On x86_64 this changed the compiler fingerprint to #1b505c10 in our build.
The old std-store then produced "standard library backing refused".
To reproduce, patch the release interpreter and run blood test in a new
package with the original store. The remedy is a second derivation
running BLOOD_STD_STORE=0 blood build --std-store from the fixed source
tree **after** patching. The wrapper sets BLOOD_STD_STORE. Installed
files stay read-only. The caller owns the mutable cache.

A less obvious problem appeared on a non-NixOS Linux host. Without
BLOOD_CC the development shell produced a PIE with no PT_INTERP. ldd
listed libc, but ./app and native tests died on signal 11. Reproduce
with the inner compiler, BLOOD_STD_STORE set and BLOOD_CC unset, then
blood build -o app in experiments/001-hello-world and readelf -l app.
Explicit wrapped Nix Clang restored PT_INTERP. For wasm32 the same
wrapper injected -fzero-call-used-regs=used-gpr, which Clang rejected.
The outer wrapper selects unwrapped Clang for wasm32 arguments. wasm-ld
comes from LLD. BW-009 targets wasm32-wasip1, imports WASI stdio and
runs on Wasmtime. A browser would need WASI bindings or another ABI.

The local Wasmtime source build exceeded temporary disk capacity.
nix/wasmtime.nix pins the official 36.0.23 archive. Budget several GiB
of temporary space for provisioning. Experiments create separate
temporary checkout and cache directories. Setting TMPDIR inside the
repository may break direct scheduler builds. No nix-ld, GPU stack,
privilege change or write to /usr/local is needed by this packaging.

Only x86_64-linux was exercised, on Manjaro with Nix. A pure NixOS boot,
Darwin SDK behavior, ARM CPU baselines and cross builds remain unverified.
No gate here asserts bit-identical native executables across hosts.
