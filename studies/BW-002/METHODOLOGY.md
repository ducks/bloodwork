# Protocol 1

The unit of comparison is a logical program. Each generated package has one
entry point and N numbered modules. In Rust this is one Cargo binary crate
with unit tests. In Blood it is one package with qualified namespaces. N
excludes the entry module. Neither a namespace nor a file implies a separate
compiler process. Reported units count primary application targets. Cargo
also compiles a test harness. Compilation strategies and opt levels differ.

Each input record carries a seeded unsigned value. Private transforms multiply,
add and reduce modulo 65521. Products remain below 70 million even with edits.
Each module combines its own score and the direct suppliers' scores. The
main program sums all totals in index order and emits a decimal u64. The
generator evaluates the recurrence separately in Rust. All intermediate values
fit in u64 at the dimension limits. Inputs are embedded. Optimization may fold
constants. This is a compiler workload, never a runtime speed comparison.

## Graphs and edits

Edges point from consumer to supplier. Root means m0 and leaf means the last
module. Hub and low count direct consumers. A percentage target minimizes the
distance to the fraction of modules reachable on reverse edges including self.
A logical path can overestimate impact because score does not call total.
Model files include both transitive counts and direct adjacency.

| ID | Name | Lower-index suppliers |
|---|---|---|
| T01 | capillary | independent |
| T02 | artery | predecessor |
| T03 | circulation | binary parent |
| T04 | heart | m0 |
| T05 | branching | chains of four |
| T06 | diamond | two paths between successive joins |
| T07 | vascular | seeded sample of up to four |
| T08 | congestion | up to eight predecessors |

E00 is unchanged or restoration, E01 touches an unchanged file, E02 adds
whitespace, E03 an ordinary comment and E04 a triple-slash comment.
E21 matches E04 with the third slash replaced by a space. The comments
series alternates E21-first and E04-first starting with E21 after warmup.
This adds two jobs to the full matrix. Retain the original E03 for pilot
replay. Compare individual cells only across matching configurations.
The optional --query-profile enables BLOOD_QUERY_PROFILE=1 in Blood-only
runs. Keep instrumented and ordinary samples separate.
E05 changes private bias, E06 a multiplier, E07 a public body and E08 a
public offset. These update expected values in tests. E09 adds a zero
parameter and E10 a zero field with coordinated consumers. E11 and E12
add and remove the final module. E13 adds a test, E14 shifts both sides of
an assertion, E15 returns a string, E16 repairs it and E17 renames score.
E18 changes a generic identity function used by the selected module and
its consumers, introducing a local binding. Its baseline includes the generic.
E19 switches dev to release on unchanged source and checks both outputs.
E20 revisits a fixed multiplier edit. E18 and E19 require standalone selection
and were added after the main matrix. Mutant increments the public result without
updating expectations. Unknown and arity omit a binding and an argument.

Each isolated trial begins with fresh files. Session edits select deterministic
snapshots relative to A. Each transition undoes the preceding change before
applying the next, while the store persists. Repeated E15 is intentionally
identical. A branch return revisits A. Validation compiles and runs valid
snapshots outside the measured check store. Validation consumes real wall time,
may warm OS caches and is excluded from feedback sums.

## Operations and controls

Use a private TMPDIR outside any checkout. Blood 0.0.23 uses BLOOD_CACHE_DIR,
local toolchain selection, automatic selection off, no opted-in daemon and a
preinstalled std store. Cargo runs offline with distinct target/build directories,
inherited wrappers and flags removed. Provisioned Cargo sources, global config,
system linker, compiler installation, shared libraries and filesystem pages
remain uncontrolled. The generator has no third-party dependencies. No system
cache is cleared. Trial directory deletion reclaims private stores on exit.
Cold means an empty project store, even when Blood reports cold=false.

| Operation | Blood | Rust |
|---|---|---|
| Startup proxy | blood --version | cargo --version |
| Cold, unchanged and edited checks | blood --json check | cargo check --offline --message-format=json |
| Native dev and optimized | blood build --dev or --release | cargo build --offline with optional --release |
| Test compilation | unavailable separately | cargo test --offline --no-run |
| Combined feedback | blood --json test | cargo test --offline |
| Output validation | run native executable | run native executable |

Cold check, first unchanged (noop) and second unchanged (warm) share a store.
Debug and optimized baselines have separate stores. Tests have another store.
An edit after a different revision can include more work than an isolated edit.
Surgery warms Rust test compilation before total tests. Compare that sequence
with caution. No link, parse, discovery or internal phase time is inferred.
Triage compares incremental and fresh test names and outcomes, including a deliberate
behavioral failure. Inspect Blood choices and Rust test names in raw stdout.
Blood's passed count can include cached passes. A clean oracle verifies per-test
outcomes, not the independence of each cached verdict.

Soft Serve uses a copy of the Blood package and a standalone Rust binary
extracted from src/ice.rs with the original Cargo dependencies and lockfile.
We add the same failure-before-completion regression and independently replay
scenario 017 after both builds. The initial Rust dependency graph imposes
a cold cost absent from the arithmetic package. Never edit the canonical source.

## Analysis

Use a seeded ordering of languages in each pair. Warmups execute the same
sequence but are omitted from summaries. Wall nanoseconds span child spawn
through observed exit. wait4 records CPU and peak RSS including waited children
as accounted by the OS. RSS is not simultaneous process-tree memory.
Temporary output files are polled about every 0.5 ms. First relevant time
records the first visible matching token in stdout for a confirmed diagnostic.
Compiler buffering and polling delay are included. Null means unavailable.
The runner retains both streams. No subjective diagnostic grades.

Storage is sampled after each command. Apparent size counts filenames.
Allocated bytes count 512-byte blocks once per device/inode in the store.
Directory metadata, shared extents, compression and deduplication can distort
physical usage. Executables written outside the store count in workspace totals.
Limits on memory, files and disk stop subsequent work after observations.
They cannot prevent transient spikes. Timeouts kill process groups.
The runtime ceiling is checked at process boundaries. No system settings change.

Median averages the two central values. MAD is unscaled. Percentiles use
nearest rank, p99 requires 100 samples. Sample SD requires two. A per-trial
speedup divides cold duration by edited duration. Overhead subtracts the no-op
duration. Neither is a ratio of pooled medians. Compiler wait sums measured
post-edit feedback sequentially. Cycles per second use only feedback time.
No implicit inference estimates, token cost, energy savings, confirmatory
intervals or significance claims. Raw rows include warmups and failures.
A failed pair is excluded from paired analysis. Missing coverage is not a pass.

For 20 or more complete paired ratios in one cell we also report an
exploratory 95% percentile bootstrap interval of the median. Draw 1000
resamples of paired ratios with replacement, using the study seed. No
correction for multiple comparisons or serial dependence. Rust duration
divided by Blood duration is a per-pair time ratio, including the respective
drivers and differing policy defaults. Avoid interpreting ratios in isolation.

Optional --inference-ms N models N milliseconds of sequential inference per
edit in stress sessions. The modeled feedback fraction divides measured wait
by wait plus that assumption. It excludes other tool and orchestration costs
and assumes no overlap. The measured session series retains null inference.

## Existing comment controls

E22 through E25 change one byte of a pre-existing comment over BIAS.
See REVISIONS.md for the four starting states and contrasts. E00 in these
arms means the corresponding unedited state. Baseline measurement names
include the arm ID. The earlier insertion experiment and the new text
revisions differ in target, starting code and edit, so compare them
qualitatively. The full matrix now includes four additional jobs.
