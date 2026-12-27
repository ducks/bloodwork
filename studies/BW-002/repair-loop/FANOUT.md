# Which modules use the edited enum?

## Findings · 26 December 2026

The number of modules using the edited definition mattered even when
the project stayed the same size. Going from one user to 96 increased
the patch's CPU penalty per unchanged retry by 699 ms in round one
and 308 ms in round two. A substantial penalty remained with one user.
This experiment cannot apportion that remainder between project size,
fixed overhead and work specific to that user.

All 800 unchanged retries reused 96 passing arithmetic tests and ran
the one failing priority assertion. On the first failure, both builds
reran exactly the arithmetic tests for the selected users, plus priority.
The changed test dependency hashes matched the predicted names in all
16 timed sessions. The test results alone hide a difference in compiler work.

| Enum users | First failure cached passes | Retry checks upstream / patch | Patch retry producers | Extra CPU ms per retry, rounds 1 / 2 |
|---:|---:|---:|---:|---:|
| 1 | 95 | 0 / 3 | 18 | 665 / 407 |
| 16 | 80 | 0 / 18 | 78 | 482 / 501 |
| 48 | 48 | 0 / 50 | 206 | 807 / 563 |
| 96 | 0 | 0 / 98 | 398 | 1,364 / 715 |

In separate profiles upstream took the full path with 675 checks on
the first failure, then admitted zero edits and produced zero checks
and zero producers on retry. The patch took checkout_edit both times,
reporting one edit even on the unchanged retry. Checks equaled users
plus two on both invocations at all four settings. Blood increments
this counter for a new Check product accepted into a query wave.
It does not identify the extra two products, count recompiled modules
or tell us how much time those products consumed.

https://github.com/anomalyco/blood/blob/1e9b6be604e488535a86fd21174e84b241bae628/compiler/query/wave.blood#L1088

| Users | First failure CPU saved by patch (s) | Upstream overtakes on CPU (retry) | Upstream overtakes on elapsed time (retry) |
|---:|---:|---:|---:|
| 1 | 5.25 / 4.84 | 5 / 12 | 2 / 11 |
| 16 | 5.06 / 4.64 | 11 / 10 | 10 / 10 |
| 48 | 3.52 / 5.06 | 3 / 10 | 2 / 10 |
| 96 | 2.74 / 4.62 | 2 / 7 | 0 / 8 |

Each cell gives round one / round two. Zero means upstream already led
at the initial failure. All leads held through retry 50. In the quieter
second round upstream averaged 1.46–1.50 CPU seconds per retry across
settings while the patch rose from 1.88 to 2.18 seconds. Round one
was noisier, with a larger penalty at one user than at 16. The shared
host's one-minute load average exceeded 20 during that round. Two
orders support the endpoint prediction here but cannot establish a
linear time cost. Repeated attempts share state within a session.

## Local evidence

We used development builds of upstream
1e9b6be604e488535a86fd21174e84b241bae628 and patch
3395c7012c1fbbc1437e21bdf4a36c5f37718b05 on a Linux x86_64
Core i7-7700K, four workers and tmpfs. Results apply to this pair
and workload. Each seed-42 tree had 3,469 source lines, 98 types
and 93,187 bytes across project files. Regeneration matched the
setup hashes in all 16 sessions. Bloodwork used the changes in this
study atop 93c0a6e. Keep these observations separate from FACTORS.md.

- results/fanout.SDJYEqX1/fanout.json contains both timing rounds.
- results/fanout-profile.dvviEldZ/profile.json contains eight profiles.
- Each order.txt indexes results/RUN/measurements.jsonl. The separate
  exploratory runs 1798319233599161077-2547311 and
  1798319244313930473-2550386 informed the predictions below and
  contribute no samples to either table.

## Protocol before timing

The earlier grouped study found a larger retry penalty with 96 modules
than with four. Here every project has 96 arithmetic modules, 96 separate
score tests, one additional ordering assertion, 95 module edges and a
single package. Module zero defines two public enums with the same
derives and fieldless variants. We reorder Adjustment and leave
Allocation untouched. Both names are ten bytes. Each score uses one
enum, so the number of enum references stays constant.

Count the hub itself as one user. Module i reads Adjustment if
(i × 37) mod 96 is below the selected count, otherwise Allocation.
These nested sets range from one local user and zero external users
to 96 users including 95 external ones. The priority assertion always
uses Adjustment. All arithmetic inputs and expected answers are fixed.
The unchanged module graph is a control. The number of direct users of
one definition is the treatment.

Candidate-only preflight profiles at 1 and 96 users showed 3 and 98
checks on the unchanged retry, respectively, with 96 cached passes in
both. After seeing these counts, predict that the candidate's extra
CPU time per retry relative to upstream grows between 1 and 96 users
in both compiler orders. Also test whether the unchanged retry reports
users + 2 checks at intermediate sizes. The profile observation is
exploratory. Keep profiles out of timing.

Repeat the test-first, four-worker protocol of FACTORS.md, at 1, 96,
16 and 48 users, reversing the sequence and compiler order in round two.
The primary response excludes the first failure. Compare cumulative
CPU and elapsed crossovers including the first failure separately.
Record all 50 retries, including slow commands. Verify that each
changed arithmetic dependency cone corresponds to the predicted set.

## Reproduction

Provision the pair of development builds using UPSTREAM.md, with
build-pair.sh in dev mode. In the Bloodwork Nix shell, set pair to the
absolute path of that build directory. The optional third argument
fanout in factors.sh changes the first order.txt field from module count
to the number of direct users. Each row then gives test groups, arm and
run ID. These commands collect 832 timed invocations and 24 separate
instrumented observations.

```bash
set -eo pipefail
cargo build --locked --offline
p=studies/BW-002/repair-loop
scratch=$(mktemp -d /dev/shm/bw-fanout.XXXXXXXX)
dest=$(mktemp -d results/dependencies.XXXXXXXX)
bash "$p/factors.sh" "$pair" "$scratch" fanout | tee "$dest/timing.log"
timed=$(head -1 "$dest/timing.log")
python3 -B "$p/factors.py" "$timed" --fanout > "$timed/fanout.json"
bash "$p/profile-fanout.sh" "$pair" "$scratch" | tee "$dest/profile.log"
profiles=$(head -1 "$dest/profile.log")
python3 -B "$p/profile_fanout.py" "$profiles" "$timed" > "$profiles/profile.json"
```

We run one passing test command, reverse the variants once and run
the broken suite 51 times without repairs. A positive retry penalty
means the patch used more CPU. For each pair, subtract upstream user
plus system time from patched user plus system time on unchanged retries
only and divide by 50. For crossover, include the initial failure but
exclude setup. The first round measures 1, 96, 16, 48 in that order,
alternating which compiler goes first. Round two reverses the sequence.
Profiles are separate sessions with one retry. The verifier compares
source, compiler, verdicts, cached flags and cone hashes with the timed
sessions before reading the profile counters.

The source generator and audit compute the same user sets independently.
To inspect one source tree use the following command.

```bash
target/debug/bloodwork study generate BW-002 --experiment repair-loop \
    --language blood --modules 96 --functions 4 --test-groups 96 \
    --enum-users 16 --seed 42 --retries 50 --output "$(mktemp -d)"
```
