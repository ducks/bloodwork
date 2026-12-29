# Reading a delivery history

The CLI validates each scenario against workloads/icecream/SPEC.md.
Rust uses a heap and an ordered set. Blood scans its calendar and
acceptance vector. Go uses a heap ordered by time, priority and
insertion index, then scans orders in acceptance order for dispatch.
Python uses separate heaps for events and waiting orders, retaining
the original acceptance position on retries. Zig stores events in a
priority queue and waiting positions in a 2,000-bit set. The first set
bit identifies the earliest waiting order. Each worker computes its
own ranks and records ignored events.

The independent observer in src/ice/replay.rs scans outstanding
obligations, reconstructs generation, ownership and terminal state,
checks the next permitted record and verifies conservation and ranks.
It computes the public metrics for all five engines. Comparing them
cannot detect shared observer errors.

## Running the workers

The locked shell provides Go 1.27.5, Python 3.14.11 and Zig 0.17.1
on x86_64 Linux. These three workers use only their standard libraries.
Each worker reads one validated scenario file, writes one History to
stdout and sends diagnostics to stderr.

```sh
nix develop
make build
make test-go test-python test-zig
target/debug/bloodwork workloads run icecream --language zig --trace
make compare FLAGS="--language python --generate 100 --seed 42"
make compare FLAGS="--generate 100 --seed 42"
```

The first comparison pairs Python with Rust. Substitute `go`, `zig` or
`blood` to select another pair. The second requires all five workers.
Each comparison repeats each worker and checks all normalized outputs.
A missing tool leaves a blocked observation and fails the comparison.
The bundle retains process streams in measurements.jsonl and validated
results in `result-<index>-<language>.json`. A reproducible semantic mismatch can
produce `reduced-<index>-<language>.json` for the affected worker.
Use `bloodwork results verify ID` to audit the bundle.

## Test the intuition

- In 001 the drone delivers at 3. Its timer fires stale at 5. In 006
  extra drones cannot shorten that same order.
- In 003 the simultaneous order IDs begin with 8, 2, 1. FIFO dispatches
  8 first. In 028 drone 2 finishes before drone 1.
- Compare 005 and 004. Four equal jobs finish at 12 or 6 respectively.
  Last timers put the throughput denominators at 14 and 8 ms. Both
  numerators are 4000. Explicit stale work affects this definition.
- In 017 failure wins at 3. Recovery permits generation 2. Old completion
  and both timers are stale. In 018 completion wins the timeout tie.
- In 026 the queue is empty at 1 but both orders are in flight. In 016
  the second order leaves by cancellation. Inspect the verify rows for
  the change from an all-queued baseline to queued, active, completed,
  cancelled, failed and lost. A nonzero residual invalidates the run.

The generator advances a 64-bit wrapping LCG with multiplier
6364136223846793005 and increment 1442695040888963407. It takes the
upper 32 bits modulo each bound. Case i starts at seed+i with i mod 3
drones, six orders and optional failures. The saved case files are the
preferred reproduction input. The committed burst has 100 submissions
at time zero with durations cycling 1 through 5.

## Bounded safety

BW-005 encodes two job states as decimal digits, initially 00. Digits
0,1,2,3,4,5 denote ready, active, retryable, active again, done, exhausted.
An idle worker may take either eligible job. Success ends it, failure
advances to retry or exhaustion. Terminal digits have no outgoing move.
Active implies the only worker by construction. The mutant removes the
worker guard. The witness adds 1 then 10 to reach 11. The test requires
a two-step trace for double ownership and a Proved verdict for the fix.
Deadlock checking is disabled because terminal states have no successor.

The Rust BFS starts with three accepted jobs, durations 2,1,1 ms, two
idle drones and two attempts per order. Each tick fills idle slots in
order, advances active work, and nondeterministically fails zero or one
busy drone before delivery, at most twice in total. Recovery is immediate
at the next tick. State keys include attempts, terminal flags, owners,
remaining times and failures. Every unfinished unowned job is pending.
The explorer checks exclusive assignment, terminal exclusion, attempt
limits and progress. It has no cut-off and returns statistics only after
frontier exhaustion. A crash or resource interruption is inconclusive.
No cancellations, duplicates, delayed notifications or timeouts are
modeled. Eventual delivery additionally needs fair service, advancing
time and enough successful attempts. No general liveness theorem follows.
