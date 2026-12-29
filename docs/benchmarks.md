# Benchmark protocol

`make bench-smoke` runs the four-order queue once per language without
warmup. `make bench` runs all suites with one warmup and five measured
iterations. Use FLAGS to override --language, --suite, --iterations,
--warmup, --seed, --timeout in seconds or --output. Smoke takes precedence
over iteration counts. Select cases in benchmarks/suites.json.

| Suite | Unit of work |
|---|---|
| compilation | Fresh and repeated hello check, debug build, optimized build and test. Third unchanged check is labeled noop |
| incremental | BW-008 with isolated edit trials |
| execution | Same JSON bytes per implementation, output through trace encoding |
| memory | Compiler-reported peak_rss_bytes on a fresh Blood check |
| binary-size | As-built optimized hello, ldd on Linux, strip a disposable artifact |
| verification | BW-005 and the separate Rust BFS |
| diagnostics | BW-010 including expected failures |

Run BW-009 for WASI sizes and gzip -n bytes. File sizes describe artifacts
as emitted. Blood can already strip output. Rust uses rustc directly with
-O for release. Its check emits metadata. Repeated rustc has no enabled
incremental cache. Blood uses --dev or --release, a sealed standard store
and an incremental query engine. Test invocation includes execution for
Blood. Rust test compilation and test execution have separate rows.
The graphs, checks, linking defaults and guarantees differ.

Cold means an empty temporary project build/cache area per profile.
Warm repeats use the same project and area. The toolchain, sysroot,
package sources and OS page cache persist. Nothing drops system caches.
For execution, tuple columns in suites.json mean label, order count,
drone count and failure injection. Queue cases specialize Soft Serve
with simultaneous unit-duration orders. Rust uses a heap, Blood performs
linear scans. Go uses a heap for events and scans accepted orders
for dispatch. Algorithms matter independently of language choice.

Go participates only in the execution suite. Use
`make bench FLAGS="--suite execution --language go"` to isolate it.
The harness runs `go build -trimpath -buildvcs=false` once with
CGO_ENABLED=0, GOTOOLCHAIN=local, GOPROXY=off, GOWORK=off and a fresh
GOCACHE under the run directory for temporary files. It disables
per-user Go settings and clears GOFLAGS. The pure Go executable uses
the standard Go runtime and default internal linking on Linux. Blood
uses its release compiler. Rust runs the current CLI as a subprocess,
so use the release harness for measurements.

The Python worker uses the locked interpreter with `-I -B -S`, no
external packages and no build or linking step. Each new process pays
for interpreter startup, imports and script compilation. Bytecode writes
are disabled. Python is available only in the execution suite.

Zig also participates only in execution. The setup step uses
`zig build-exe main.zig -O ReleaseSafe` with the default native linker
and no explicit libc dependency. Zig's global and local caches start
in separate empty directories for each run. Runtime checks remain on.
The worker allocates its calendar and trace in a process-lifetime arena.

Measurements use Instant around process creation through observed exit,
including launch, parsing, simulation, serialization and file output.
Polling at 500 microseconds limits resolution. Replay happens outside
that interval. The abstract Rust BFS uses an in-process timer. Execution
order rotates one place left per iteration through Rust, Blood, Go,
Python and Zig.
Even seeds start with Rust and odd seeds with Blood. Compilation suites
retain their two-language alternating order. The new execution order and
worker set make earlier two-, three- and four-worker execution
timings incompatible.
Setup builds are recorded separately and excluded from summaries. Failed, unvalidated and warmup
observations remain in JSONL and are excluded from timing summaries.
Only compare validated samples solving equivalent tasks. Report missing
languages and sample counts.

Summaries give count, min, max, mean, median (average central pair),
sample standard deviation (null for n=1), unscaled median absolute
deviation and nearest-rank p95. No trimming or confidence interval.
Independent runs and a sampling design are needed before inference.
CPU frequency, thermals, competing work, filesystem, kernel cache state,
virtualization and shared CI hosts can dominate differences. These tools
do not change governor settings or establish experimental control.
