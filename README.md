# Bloodwork

An investigation into the computational cost of correctness.

Bloodwork is an open-source experimental laboratory for programming
languages, software verification, and AI-assisted software engineering.

Our first subject is Blood, an experimental systems programming language
with an unusually interesting collection of ideas around compilation,
testing, and correctness.

We want to find out which of those ideas survive contact with actual software.

Jake Goldsborough · Moist Research · MIT

## First run

From a clone of https://github.com/ducks/bloodwork on x86_64 Linux
with Nix flakes enabled, run these commands.

```sh
nix develop
make setup
make build
make doctor
make experiment ID=001
make icecream
make verify
make compare FLAGS="--generate 100 --seed 42"
```

The shell provides Blood, its standard store, verify, Rust, Go, Python, Zig,
Clang, LLD, Wasmtime and test tools. Provisioning needs network access. Make targets
then use locked, offline Cargo. The CLI runs from this checkout or its
subdirectories. For just the packaged CLI try `nix run . -- --help`.
`nix build` builds the Rust package. `nix flake check` also exercises Blood.

For ordinary glibc x86_64 Linux, use Rust 1.100.1 with rustfmt and Clippy,
GNU Make, Clang 16+, LLD including wasm-ld, binutils, curl, tar, xz, gzip,
sha256sum and Git. Install Go 1.23+, Python 3.10+ and Zig 0.17.1 for
five-way comparisons and CI.
Run `make setup` to provision .tools. Make adds it
to PATH. Use `export PATH="$PWD/.tools:$PATH"` for direct CLI use.
Full CI also needs ShellCheck and Python with jsonschema. See docs/nixos.md
for the patched compiler and docs/compatibility.md for CPU requirements.

```sh
export PATH="$PWD/target/debug:$PATH"
bloodwork experiments show 002
bloodwork workloads run icecream --language blood --trace \
  --scenario workloads/icecream/scenarios/017-simultaneous-failure-and-completion.json
bloodwork workloads run icecream --language rust
bloodwork workloads run icecream --language go --trace
bloodwork workloads compare icecream
make test-rust test-go test-python test-zig
make experiments
make eval-dry-run
```

## What happened to the order?

Operation Soft Serve is a discrete-event simulator. Failure and completion
can arrive together. A retry can finish while the timer from its previous
attempt is still armed. Rust, Blood, Go, Python and Zig each emit a
history. A separate observer checks every dispatch, timer, completion and percentile.
A zero-length queue can mean that every order is still in flight. Try
scenario 026. The default comparison requires all five workers.
Use `--language blood`, `--language go`, `--language python` or
`--language zig` to pair that worker with Rust. See [the worker guide](docs/operation-soft-serve.md).
Read workloads/icecream/SPEC.md before changing the policy.

## Experiments

All ten passed locally with Blood 0.0.23 on x86_64 Linux in Nix.
A pass concerns the question and bounds of the fixture. The current
upstream default branch can differ from this release.

| ID | Probe | Observation |
|---|---|---|
| 001 | New package, check, test, debug and release | Both print hello |
| 002 | Service injection | Disk and MemFs reader pass |
| 003 | Lease boundaries | Inclusive simultaneous expiry |
| 004 | Pagination | Seed 0 shrinks a failing case to one row |
| 005 | One worker | Two-step mutant witness, corrected model passes |
| 006 | Deterministic tasks | Race, join, timeout and cleanup pass on VM |
| 007 | Refinement | Invalid literal rejected, dynamic bounds tested |
| 008 | Incremental edits | One of two tests cached after a left-only edit |
| 009 | WASI preview 1 | Native and Wasmtime both print 42 |
| 010 | Diagnostics | Seven semantic rejections matched |

## Measure and inspect

```sh
make bench-smoke
make report
make bench FLAGS="--suite execution --warmup 1 --iterations 3"
id=$(target/release/bloodwork results list | tail -1)
target/release/bloodwork results verify "$id"
target/release/bloodwork report "$id" --format json
jq -c '{name,status,elapsed_ns}' "results/$id/measurements.jsonl"
```

Each run records its command and input hashes in metadata.json. Restore
the source revision, reproduce the environment, then use the command
in report.md. Use `--output DIR` consistently for a custom bundle root.
Run `make help` for packaging, lint, CI and the more expensive suites.

`make docker-build && make docker-test` runs Rust verification with
networking disabled. The multi-stage image contains the optimized
harness and input files. It omits Cargo, Blood, std-store, Wasmtime and
compiler measurement tools. Runtime uses an unprivileged user. Container
CPU scheduling and filesystems can change timing.

## Boundaries

Blood is pre-alpha. See docs/upstream.md for pinned sources and reported
ownership gaps. The harness targets Unix. Only x86_64 Linux was tested.
The implementation strategies differ, the metrics observer is shared,
and benchmarks include startup costs. Mock evaluations run no submitted
code. See docs/limitations.md, docs/benchmarks.md and docs/agent-evaluations.md.

Start contributions with CONTRIBUTING.md and docs/research-integrity.md.
Preview the static research site with `make preview` and open
http://127.0.0.1:8765/bloodwork/. See docs/pages.md for deployment.

## BW-002 · Blood Pressure

How much feedback time does a small edit cost? Generate paired Blood and
Rust programs, warm isolated stores, edit the same logical module and verify
the result. A complete smoke pass includes hundreds of processes. Try a
single paired edit first.

```sh
make pressure-plan
make pressure-demo
make pressure-report
make pressure-smoke
make pressure-export
```

See studies/BW-002/README.md for the series, studies/BW-002/FINDINGS.md for
the first observations and studies/BW-002/REPRODUCTION.md for budgets and
replay. Study accessions differ from CLI experiment IDs. The service
injection fixture remains experiment 002.
