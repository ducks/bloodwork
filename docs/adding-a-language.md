# Adding a worker

Read workloads/icecream/SPEC.md. Consume exactly one validated JSON file
and emit one JSON History on stdout. Send diagnostics to stderr. Rust
types in src/ice.rs specify wire field names. Implement your own calendar,
assignment logic and ranks. Preserve the input order within event ties.
Test a stale generation and a same-time conflict first.

Add a pinned build in the environment, doctor entry and CLI selection.
Extend src/ice.rs and src/bench.rs with the build and invocation. Save
raw output, enforce timeouts and validate through replay before using any
sample. Test unavailable and invalid-output paths. Document toolchain,
linking, cache and semantic differences before comparing results.
