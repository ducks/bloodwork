# Can a staged enum edit make the next retry cheap?

## Findings · 26 December 2026

Restaging removed the repeated query work. It also gave up some of the
candidate's first-failure advantage. In both orders the original candidate
used less cumulative CPU through retry two. Restaging first led on CPU
at retry three and on elapsed time at retries three and two respectively.

| Build | First CPU s | Mean retry CPU s | Total CPU s | Total elapsed s |
|---|---:|---:|---:|---:|
| Upstream | 7.974 / 7.780 | 1.422 / 1.438 | 12.241 / 12.095 | 9.181 / 9.033 |
| Candidate | 3.341 / 3.368 | 2.182 / 2.170 | 9.887 / 9.879 | 7.351 / 7.393 |
| Restaged | 5.151 / 4.824 | 1.415 / 1.475 | 9.395 / 9.248 | 6.949 / 6.885 |

Each cell gives forward / reverse order. Restaging saved 2.82 / 2.96 CPU
seconds on the first failure relative to upstream. Relative to the
candidate it spent 1.81 / 1.46 more CPU seconds initially and saved
767 / 696 CPU ms per unchanged retry. The small retry difference against
upstream changed sign. Totals include the first failure and three retries.

| Build | First path | First checks / producers | Retry edits | Retry checks / producers |
|---|---|---:|---:|---:|
| Upstream | full | 675 / 3,870 | 0 | 0 / 0 |
| Candidate | checkout_edit | 98 / 398 | 1 | 98 / 398 |
| Restaged | checkout_edit | 675 / 3,870 | 0 | 0 / 0 |

The separate profiles show why the admission path alone is insufficient.
Both patched builds admitted one edit via checkout_edit. Restaging produced
the same first-failure counts as upstream. The counters do not establish
which work consumed the extra time. Next, trace query reuse across the
staged commit to see which previously available products survive publication.

All nine bundles verified. The six timed sessions agreed on sources,
dependency cones and verdicts. All 18 timed retries reused 96 passes and
executed the failing priority assertion. Only upstream and restaging
advanced the staged head. The three profiles matched their corresponding
timed verdicts and reuse. The small fixture retained the checked head,
matched clean failing cones and passed after restoration. The function
edit stayed at generation one. Both targeted compiler tests passed.
Rename and addition controls fell back and duplicate variants failed loading.

Local evidence is in results/restage.XuCZY5dt under restage.json,
order.txt, the SHA256 files and guard, negative, test and build logs.
The original pair and harness hashes match FANOUT.md. This run used the
Bloodwork working tree atop eb96124, Blood 0.0.23 bootstrap #1b505c10,
Linux x86_64 on a shared i7-7700K, four workers, daemon off and tmpfs.
Two orders at one fanout cannot establish a general crossover. Retries
share state. Keep this campaign separate from the 50-retry studies.

## Protocol

Compare upstream 1e9b6be, the unit permutation candidate 3395c70 and
that candidate plus restage.patch. Use development builds only. The
third build marks a verified enum permutation during draft construction.
Only a single edit on the staged test path can use the new publication
branch. It requires a complete projection, a reusable staged catalog,
a writable store and a matching staged-only marker without a current
accepted seal. Publishing input state does not imply that tests passed.

Predict that the third build keeps the candidate's one-edit admission
on the first failure, then admits zero edits and produces zero checks
and producers on retry. Predict lower CPU on the first failure than
upstream and lower mean retry CPU than the candidate in both orders.
A changed verdict or dependency cone invalidates the comparison. A
function-body edit must leave generation one intact. A checked baseline
must retain its sealed head. Compare the failing enum test to clean import
and require restoration to pass.

Use the 96-user FANOUT workload with seed 42, 96 modules, four functions
per module, 96 arithmetic tests and one failing priority assertion after
the reorder. Run control, candidate, restage, then reverse the order.
Each timed session has its own cache, a passing setup test excluded from
totals, one failure and three unchanged retries. Report both orders
separately. Run three more sessions with profiling and one retry each.
Keep diagnostic times out of the comparison. This short experiment
does not estimate long-run crossover.

## Reproduction

Start in the Bloodwork Nix shell with a local Blood repository containing
the exact commit in UPSTREAM.md. Set repo to its absolute path and lab
to a fresh absolute scratch directory outside both checkouts. Use
sufficient space for three compilers and their separate stores. The
third arm uses the pair's wrapper script to locate its own adjacent
binary and standard store.

```bash
set -euo pipefail
cargo build --locked --offline
p=studies/BW-002/repair-loop
pair=$lab/pair
third=$lab/restage
bash "$p/build-pair.sh" "$repo" "$pair" dev
bash "$p/build-restage.sh" "$repo" "$third" "$pair"
export TMPDIR=$third/tmp
bash "$p/guard.sh" "$third/candidate" checkout_edit
bash "$p/restage-guard.sh" "$third/candidate-bin/blood" | tee "$lab/guards.log"
bash "$p/restage.sh" "$pair" "$third" "$TMPDIR" | tee "$lab/trials.log"
out=$(head -1 "$lab/trials.log")
python3 -B "$p/test_restage.py"
python3 -B "$p/restage.py" "$out" > "$out/restage.json"
```

Each order.txt entry maps to results/RUN/measurements.jsonl. The JSON
summary retains session costs and profiled counters separately. Positive
savings indicate lower cost for restaging. Only the retry savings divide
by three. Session retries are sums.
