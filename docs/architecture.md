# Architecture

One Cargo workspace package keeps the command surface and lab helpers
together. The five schedulers share a protocol and no scheduling code.

| Component | Responsibility |
|---|---|
| src/main.rs | CLI options, root discovery, error exits |
| src/lab.rs | Process groups, diagnostics, streams, bundles and static reporting |
| src/experiments.rs | Manifest discovery and Blood fixture procedures |
| src/ice.rs | Rust calendar, generated inputs and differential execution |
| src/ice/replay.rs | Independent history validation and metrics |
| src/ice/model.rs | Abstract state-space exploration |
| workloads/icecream/blood | Native Blood JSON worker |
| workloads/icecream/go | Native Go JSON worker |
| workloads/icecream/python | Interpreted Python JSON worker |
| workloads/icecream/zig | Native Zig JSON worker |
| src/bench.rs | Suite selection and statistics |
| src/eval.rs | Simulated evaluator and public workspace |

The CLI emits JSON by default for research commands, with progress on
stderr. Human reports default to Markdown. Results list returns one ID
per line. Exit 0 denotes successful checks, 1 an unsuccessful observation
(including a blocked dependency) and 2 invocation or infrastructure errors.
See schemas/measurement.json. Blocked or skipped rows never count as passes.

The compiler executes in a temporary project or reads the fixed scheduler
source. Subprocess output goes to separate temporary files to avoid pipe
deadlocks. The supervisor uses a private process group, checks monotonic
deadlines and kills remaining group members. SIGINT and SIGTERM request
cleanup. SIGKILL or loss of disk space may leave an incomplete directory.
An incomplete run lacks a valid inventory and must not be analyzed.
