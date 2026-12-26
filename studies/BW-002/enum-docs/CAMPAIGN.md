# Large enum documentation workload

Protocol set before timing. Test whether the guarded path reduces warm
check latency with the full standard library and 96 modules consuming
the enum. No prediction for cold or unchanged checks.

Use two development builds of 65572218369cb110259629c04a216f6f2ea23d91,
one with enum.patch. Each has a separate full standard store. Use the
standard BW-002 profile with explicit overrides in campaign.sh. Run in
control, candidate, candidate, control order. Each session starts fresh,
performs a cold and a no-op check, then makes six successive one-digit
documentation edits (0000 through 0006) in the hub. Run with query
profiling off. No additional warmups. At each revision the harness
also builds and executes the program using a separate validation store.

All 96 modules match the hub's Adjustment enum in the first transform.
Odd inputs get a bias of two and even inputs a bias of one. The Rust
generator computes the expected result independently. Keep unsuccessful
runs. Compare only complete sessions with identical sources, compiler
answers, diagnostics and validated outputs. Pair sessions 1 with 2 and
4 with 3, by edit index. Report per-session medians and the median of
paired control minus candidate check durations. Retain every sample.
Serial edits share state, so twelve pairs are not twelve independent
replications. The original minimal driver probe remains separate.

## Observations

Bloodwork revision 8e7ea09, Linux x86_64 on one i7-7700K. The compiler
and candidate SHA-256 values are the two development builds listed in
README.md. Each used a separate store built from 386 standard library files
and four workers. The generated package contained 10,951 source lines,
2,497 functions, 97 types, 96 tests and 95 module edges. The driver checked
2,882 definitions on the preliminary release check. Tests were generated
but the measured commands here were checks, builds and executable runs.

| Order | Local run | Cold ms | No-op ms | Median edited check ms | Median edited peak RSS MiB |
|---|---|---:|---:|---:|---:|
| Control | 1798263391406917489-837435 | 4450.81 | 23.07 | 3445.80 | 314.85 |
| Candidate | 1798263454955831431-845488 | 4839.32 | 24.80 | 121.86 | 85.19 |
| Candidate | 1798263479687845092-846538 | 4552.65 | 22.34 | 115.47 | 85.14 |
| Control | 1798263503062934464-847267 | 4345.03 | 24.22 | 3103.88 | 317.10 |

Over 12 edited checks per build, the pooled medians were 3217.99 and
118.96 ms (ratio of medians 27.05). The median paired saving was 3103.17 ms.
The candidate finished first in every matched edit. Peak RSS medians were
316.01 and 85.19 MiB. Both builds reported one rechecked definition per
edit. Cold and no-op timings showed no comparable improvement.

All 88 process observations passed. Each of the 28 executable validations
printed 4569826. All four result bundles passed integrity and export checks.
The initial analysis stopped on unequal roots hashes. The comparison was
corrected after measurement and rerun over unchanged raw observations.
With a mounted standard library, roots incorporates seal coverage, including
the upstream store key derived from the compiler image. The hashes differed
even for cold checks and repeated exactly within each build. The revised
analysis retains and compares roots within each binary. Across binaries it
requires matching source hashes, metrics, head, bindings, evaluated, answers,
diagnostics, causes, definition and recheck counts, and executable output.
No samples were removed.

Trace this through compiler/drive/qv2/evidence.blood (roots),
compiler/query/cache/verdict.blood (question_coverage),
compiler/drive/query_v2.blood (request.upstream) and
compiler/drive/std_sysroot/seal.blood (k2_row_key) at 65572218.

The effect concerns successive enum documentation edits in this synthetic
project on development builds. The experiment does not estimate the payoff
on an optimized release, real application edits, or variant changes.

## Reproduce

From the Nix shell, follow README.md to build the two binaries. Use a fresh
pair directory. The store builder expects the source checkout under pin.
Run the following from Bloodwork with lab set to the earlier build directory.

```sh
make build
pair="$lab/enum-pair"
mkdir -p "$pair/tmp"
ln -s "$lab/src" "$pair/pin"
ln -s "$lab/control" "$pair/control"
ln -s "$lab/candidate" "$pair/candidate"
bash studies/BW-002/backport/stores.sh "$pair"
bash studies/BW-002/enum-docs/campaign.sh "$pair"
```

The script prints a campaign directory with order.txt and paired.json.
The original local directory is results/enum-abba.zfD2ra5J. Each run has
its own results/<id>/measurements.jsonl. E26 is an opt-in Blood-only
workload. The default all-language matrix excludes it.

## Overlap check

On 2026-12-26 UTC an initial GitHub API snapshot covered 504 open PRs,
including drafts. Inspected changed files, paginating large changes,
and reviewed the three patches touching compiler/drive/session/edit.blood
(#478, #1304, #6295). A refresh covered 503 open PRs including seven
new ones. No matching implementation surfaced. Historical searches
included NonFnEdit, checkout_edit with enum, and enum with restage or
sidecar and docs. PR #6013 adds constants and structs. PR #6825 changes
scoped fallback handling. Neither adds this documentation-only guard.
The driver file at 506572091b07ea5dfd4540cc84b168b172967091 was identical
to the unpatched benchmark revision. This is a time-limited public search.
