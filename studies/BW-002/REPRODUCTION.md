# Running BW-002

Use x86_64 Linux with Nix flakes, or the Rust and glibc instructions in README.md.
Provision once with network access. Keep TMPDIR writable, outside any Git checkout,
and allow at least 2 GiB free for ordinary runs, plus room for Cargo and bundles.

```sh
nix develop
make setup
make doctor
make build
export PATH="$PWD/target/debug:$PATH"
make pressure-plan
make pressure-demo
make pressure-smoke
make pressure-report
make pressure-export
python3 scripts/validate-pressure.py
```

The profile tuple in study.json is modules, transforms per module, repetitions,
excluded warmups and session length. Smoke defaults to 4, 2, 1, 0, 10.
Standard, extended and publication increase these dimensions. Explicitly budget
a publication campaign by experiment. Profile names confer no quality guarantee.
Extreme and enormous cases need explicit resource overrides. Plan before running.
The work estimate counts planned child processes including verification programs.
It excludes environment probes and internal compiler subprocesses.

```sh
bloodwork study show BW-002
bloodwork study plan BW-002 --profile standard --experiment stress-test
bloodwork study plan BW-002 --project-size large --experiment paper-cut
make pressure-generate TOPOLOGY=heart FLAGS="--modules 100"
cat results/pressure-generated/model.json
dot -Tsvg results/pressure-generated/graph.dot -o dist/heart.svg
make pressure-clean FLAGS=--dry-run
make pressure-clean
make pressure-baseline FLAGS="--iterations 3 --warmup 1"
make pressure-paper-cut LANGUAGE=blood FLAGS="--target leaf"
make pressure-surgery LANGUAGE=rust FLAGS="--parallelism 2"
make pressure-scaling PROFILE=medium FLAGS="--dry-run"
make pressure-topology TOPOLOGY=diamond
make pressure-cache
make pressure-stress EDITS=100 SEED=42 FLAGS="--session agent"
make pressure-triage FLAGS="--target leaf"
make pressure-soft-serve
bloodwork study run BW-002 --edit E15 --target root
bloodwork study generate BW-002 --language blood --edit E15
```

Use --modules and --functions for dimensions, --topology for T01–T08 names,
--target root, leaf, middle, hub, low, random or 25%, and --session local,
feature, maintenance, agent or refactor. Use --edits 10 through 5000 as needed.
For exact repetition read plan.json and restore the checkout and provisioned
tools. Set TMPDIR to the same filesystem type. Use a logical --hardware label.
Cargo -j is available via --parallelism. Blood keeps its own defaults.
--max-runtime and --timeout are seconds. --max-disk and --max-memory are MiB.
--max-files, --max-modules and --max-edges count objects. Allow for the extra
module during surgery. Memory and storage caps are advisory after command exit.
Ctrl-C requests termination and a partial bundle. Generation uses a marked
pressure-generated directory under the output root. Cleanup leaves runs intact.

```sh
id=$(bloodwork study report BW-002 --json | jq -r .id)
bloodwork results verify "$id"
bloodwork study report BW-002 --run-id "$id"
bloodwork study compare BW-002 --run-id "$id"
bloodwork study export BW-002 --run-id "$id"
bloodwork study reproduce BW-002 --run-id "$id"
```

Reproduction creates a new run from the saved settings under the current
checkout. Compare metadata.json inputs and environment.json between runs.
Use --output DIR consistently to change the bundle root. Exports go under
dist/BW-002/RUN_ID. Existing exports must match or be moved deliberately.
The export omits raw logs and argv. Raw measurements remain local.
The public measurements array is an ordered timeline keyed by pair, language,
step and workload. Join workloads.json by hash. Graph edges give theoretical
impact. Only compiler counters describe observed work. Session prefixes live
in findings.json. Figures include matching JSON, descriptive medians, units
and counts. Long session figures subsample displayed pairs only. A missing
figure means insufficient comparable coverage. Inspect results before sharing.

Use `--manifest studies/BW-002/heart.json` on plan, run or generate to supply
the five logical inputs instead of individual dimensions. The resolved seed,
topology and sizes are recorded in plan.json. Generated model.json additionally
includes derived graph fields. It is a result artifact.

Optional controls added after the full smoke pass can be run independently.

```sh
bloodwork study run BW-002 --edit E18
bloodwork study run BW-002 --edit E19
make pressure-stress EDITS=4 FLAGS="--session agent --reset-every 2 --inference-ms 1000"
```

Reset removes only the check store immediately before each multiple of the
specified edit interval. It leaves the separate test and validation stores
intact. The time assumption in the example is illustrative. Compare a second
run with the same settings and no reset. Do not mix these sessions with the
default persistent-store timeline.

The initial campaign predates automatic in-bundle copies of the protocol.
pilot/ preserves the corresponding methodology and claim inventory, verified
against the recorded SHA-256 input hashes. The exporter checks these hashes
before copying either current or historical research notes. A file absent
from the original inventory is omitted.
