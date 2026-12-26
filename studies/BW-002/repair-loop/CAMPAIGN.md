# Counterbalanced permutation trial

Protocol set before timing. Use the two development binaries from PROTOTYPE.md.
Run control, candidate, candidate, control sequentially with profiling off.
Each session runs two complete blocks of the four workflows. Every workflow
starts in a fresh directory and primes its own project cache with a passing
test invocation. No additional warmups. Pair sessions 1 and 2, then 4 and 3
by block index. Check all 136 commands including priming against the same
correctness criteria as the profiled prototype. Retain failures and decline
to summarize incomplete or mismatched pairs.

Primary measure is the sum of post-edit developer test durations per block.
Report median paired saving (control minus candidate) and median paired
ratio (control divided by candidate), plus all individual pairs. Secondary
measures are the other three workflow totals, peak process RSS and change
in allocated project cache bytes since priming. Include the check in the
defensive total. Separate setup costs and exclude instrumented observations.
Four paired blocks share two session pairs on one machine. No significance
tests or projection to release builds.

## Additional diagnostic

After the first control session the host's load average and CPU pressure
increased during the candidate session. As an exploratory diagnostic,
also inspect the sum of child user and system CPU time per workflow from
the existing measurements. This can exceed elapsed time under parallel
execution. It cannot correct the wall times for background load.

## Results

Blood 0.0.23 development builds on Linux x86_64, i7-7700K, four worker
settings. Control is the documentation-only fork. Candidate adds the
unit-variant permutation guard. See PROTOTYPE.md for the exact commit,
patch, executable digests and store setup. Each block has 96 modules,
10,955 lines and 97 tests. All 136 observations in the four completed
sessions passed validation and bundle integrity checks. Test outcomes,
cache reuse counts, source revisions, head and evaluated identities,
and check answers agreed across builds. Each unchanged red retry ran
the failing assertion and reused 96 passes. No profiling was enabled.

Times in seconds. Each build column is a median of four post-edit totals.
The next two columns summarize differences and ratios computed *within*
pairs before taking medians. Positive savings favor the candidate.

| Workflow | Control | Candidate | Paired saving | Paired ratio | Candidate faster |
|---|---:|---:|---:|---:|---:|
| Developer | 21.609 | 20.691 | 6.155 | 1.635 | 2/4 |
| Defensive | 18.181 | 25.144 | −8.200 | 0.682 | 1/4 |
| Scripted agent | 26.368 | 19.687 | 5.830 | 1.284 | 4/4 |
| Passing control | 12.289 | 4.452 | 7.957 | 2.838 | 3/4 |

Individual wall-time differences, control minus candidate in seconds

| Sessions and block | Developer | Defensive | Scripted agent | Passing control |
|---|---:|---:|---:|---:|
| 1 vs 2, first | −4.605 | −5.546 | 5.918 | 4.370 |
| 1 vs 2, second | 14.297 | −14.876 | 7.903 | 11.545 |
| 4 vs 3, first | 31.169 | 0.327 | 5.742 | 12.712 |
| 4 vs 3, second | −1.987 | −10.855 | 0.633 | −2.101 |

Resource medians, control / candidate. Peak RSS is the largest reported
command peak after priming. Cache growth uses allocated bytes, counting
hard links once, from the end of priming through the final test.

| Workflow | CPU seconds | Peak RSS MiB | Cache growth MiB |
|---|---:|---:|---:|
| Developer | 29.664 / 19.436 | 499.1 / 318.4 | 3.322 / 3.320 |
| Defensive | 25.302 / 22.016 | 385.5 / 290.2 | 55.088 / 55.090 |
| Scripted agent | 33.718 / 19.342 | 497.5 / 315.6 | 3.393 / 3.395 |
| Passing control | 14.697 / 8.624 | 495.7 / 315.9 | 3.320 / 3.320 |

The candidate used less CPU time and peak RSS in all 16 comparisons.
The primary wall-time result is inconclusive. The final control session
alone took 52.096 and 18.468 seconds for identical direct retry sequences.
The first half and second half each split the direct wins. Checking
first was slower on the candidate than on the control in three pairs.
The scripted repair sequence merits another trial on an idle machine.
It measures scripted compiler calls only. No inference ran.

## Interruption and reproduction

Session three exhausted the filesystem during the fifth command record.
The incomplete bundle 1798301857420443236-1713378 retains four complete
rows and a truncated JSON line. Its three completed post-edit developer
tests totaled 9.839 s. It has no complete matched block and is excluded
from the tables. After deleting disposable bootstrap caches outside the
trial stores we restarted session three from scratch with the same
binaries. Sessions one and two were retained. The interruption and
variable host pressure limit interpretation even with ABBA ordering.

Local completed run IDs in order

1. Control 1798301343421473131-1659643
2. Candidate 1798301598681188351-1685882
3. Candidate 1798301908059243739-1721975
4. Control 1798302215945365724-1767443

The local comparison is results/repair-abba.4tBtbttw/paired.json.
Each results/RUN/measurements.jsonl contains the raw observations.
Use the build instructions in PROTOTYPE.md through stores.sh, then run
from Bloodwork in the Nix shell with several GiB of free disk space.

```bash
probe=studies/BW-002/repair-loop
bash "$probe/campaign.sh" "$pair"
```

To reanalyze a completed campaign, substitute its printed directory below.

```bash
out=results/repair-abba.4tBtbttw
while read -r arm digest run; do
    target/debug/bloodwork results verify "$run" || exit 1
done < "$out/order.txt"
python3 -B "$probe/campaign.py" "$out" | cmp - "$out/paired.json"
python3 -B "$probe/test_campaign.py" "$out"
```
