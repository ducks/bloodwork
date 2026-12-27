# The Cost of Knowing Who Cares

## Findings · 26 December 2026

Increasing the number of modules had a larger effect on the patch's
retry penalty than increasing the number of tests. This held in both
orders at both levels of the other factor. With 96 modules, upstream
overtook the patch on cumulative CPU at retry seven in all four pairs,
whether the runner reused four passes or 96.

Each cell below shows round one / round two. The penalty is extra CPU
milliseconds per unchanged retry on the patched build. Crossover columns
show when upstream overtook the patch on cumulative cost, counting the
initial failure as retry zero. All leads held through retry 50.

| Modules | Arithmetic tests | Lines | Penalty (ms) | CPU crossover | Elapsed crossover |
|---:|---:|---:|---:|---:|---:|
| 4 | 4 | 247 | 301 / 365 | 25 / 11 | 35 / 11 |
| 4 | 96 | 431 | 382 / 390 | 10 / 11 | 11 / 11 |
| 96 | 4 | 3,283 | 691 / 685 | 7 / 7 | 8 / 8 |
| 96 | 96 | 3,467 | 705 / 714 | 7 / 7 | 8 / 8 |

### How much did each change add?

| Change from 4 to 96 | Held fixed | Round 1 (ms) | Round 2 (ms) |
|---|---|---:|---:|
| Modules | 4 tests | +390.5 | +320.4 |
| Modules | 96 tests | +323.1 | +324.0 |
| Tests | 4 modules | +81.5 | +24.8 |
| Tests | 96 modules | +14.2 | +28.3 |

The interaction changed sign between rounds (−67.4 and +3.5 ms).
These measurements give weak evidence about how the two effects combine.
The four-module, four-test crossover was especially variable. The first
failure saved 5.87 CPU seconds in round one and 3.72 in round two.
A larger initial saving and a smaller retry penalty delayed the first
round's crossover. Background load was higher near the start of the
campaign. Its contribution is unknown.

### What we verified

All 832 measured commands across 16 sessions matched expectations.
All 800 unchanged retries reused the arithmetic results and reran the
failing priority assertion. Only upstream advanced the saved head.
The audit compared source revisions, dependency cones and outcomes
within each combination. At fixed module count, changing the grouping
left all module files byte-identical. The only source edit after setup
was in m0.blood. Regeneration matched all 16 initial file inventories.
No sessions were excluded.

The larger module count also increases production code and distributes
the same calls over more distinct definitions. Splitting tests changes
the number of test declarations, source length and dependency sets.
We cannot identify a particular compiler phase from these timings.
There are only two pairs per combination on one shared Linux i7-7700K,
with variable load and nearly full swap. These results concern the
incremental cost difference between two development builds. They do
not estimate the absolute cost of adding a module or a test.

## Protocol before timing

The scaling study changed module and test counts together. Here we
cross 4 or 96 modules with 4 or 96 arithmetic tests. All four workloads
execute the same 96 score assertions on the first run. Input i (1–96)
uses module (i−1) modulo the module count. The same four scoring rules
repeat, so every input has the same expected answer in every cell.
The four-test suite puts 24 consecutive assertions in each test.
The 96-test suite uses one per test. A separate priority test always
runs and must be the sole failure after reordering. Grouping changes
test boundaries and each test's dependency set, even with coverage fixed.

We study the test-first crossover only. Each session starts with a fresh
cache and one excluded passing test command. Reverse the hub enum once,
then run the failing test command 51 times. Record all invocations.
Primary response: candidate minus upstream CPU per unchanged retry,
averaged over retries 1–50. Predict a larger increase from adding
modules at fixed test count than from splitting tests at fixed module
count. Report both conditional effects at both levels, their interaction,
and the first and sustained cumulative CPU and wall crossovers including
the first failure. A missing lead through 50 stays unobserved.

Use two rounds of adjacent compiler pairs. Reverse cell and compiler
order in round two. Alternate the starting arm within each round.
All comparisons use seed 42, four functions per module, fresh stores,
the same two development builds and the same harness binary. Do not
pool these results with SCALING.md. Here tests live in main.blood,
exercise score directly and use a fixed number of inputs. Previously
each module tested total once. Each size still changes the volume
of production code. This is a synthetic fixture on a shared host.

## Reproduction

Follow UPSTREAM.md to build the pair in dev mode. Start in the Bloodwork
root in nix develop with pair set to the absolute directory containing
the matched wrappers and stores. The timed campaign used a fresh private
directory on Linux tmpfs for project files and caches. Raw measurements
were written to disk. All 96 score assertions are grouped.
The priority test remains separate. Quick checks of the four combinations
ran before timing and their caches were discarded.

```bash
set -eo pipefail
cargo build --locked --offline
probe=studies/BW-002/repair-loop
scratch=$(mktemp -d /dev/shm/bw-factors.XXXXXXXX)
bash "$probe/factors.sh" "$pair" "$scratch"
# Set out to the printed results/factors.XXXXXXXX folder.
while read -r modules groups arm id; do
    target/debug/bloodwork results verify "$id"
done < "$out/order.txt"
python3 -B "$probe/factors.py" "$out" > "$out/factors.json"
python3 -B "$probe/test_factors.py"
```

To generate one ordered project for inspection without running a campaign,
use a fresh output directory and choose 4 or 96 for each dimension.

```bash
target/debug/bloodwork study generate BW-002 --experiment repair-loop \
    --language blood --modules 4 --functions 4 --test-groups 96 \
    --seed 42 --retries 50 --output "$(mktemp -d)"
```

We compare both builds within each cell and round. The extra retry CPU
cost is (patched minus upstream) summed over 50 unchanged retries, divided
by 50. Exclude the initial failure here. A positive module effect means
this penalty grew between 4 and 96 modules at fixed grouping. A positive
group effect means it grew between 4 and 96 arithmetic tests at fixed
module count. Interaction is the module effect with 96 tests minus that
with four. For the separate crossover measurements, include the initial
failure and exclude the successful priming test.

## Local evidence

Bloodwork started at 96feaf6 with this change in the working tree.
The builds are upstream 1e9b6be and candidate 3395c70 with separate
standard stores, daemon disabled and four workers. Raw observations
are in results/RUN/measurements.jsonl. Session IDs in execution order,
binary hashes and the combined summary are under results/factors.rKZBlzY1
in order.txt, the three .sha256 files and factors.json respectively.
The separate three-command preflight bundles were
1798313144746226593-2438042, 1798313181338332546-2440331,
1798313246574349571-2446098 and 1798313276081537504-2451935.
