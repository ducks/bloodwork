# Blood Pressure · BW-002

An investigation into compiler performance under sustained development workloads.

## What happened after one edit?

We ran the same four-module arithmetic project through Blood 0.0.23
(#304e45c1, store #ce5d0f30) and Rust 1.100.1 via Cargo 1.100.1. This was
a local x86_64 Linux pilot on an Intel Core i7-7700K. The project had a hub,
three consumers, four tests and two private transforms per module.
Generated source occupied 89 Blood lines and 92 Rust lines. The selected
inputs used seed 42. Timing included process startup. OS caches were uncontrolled.

These are medians of three fresh trials per row, in milliseconds. The startup
baseline and isolated edits are separate runs. No samples were discarded.

| Check | Blood | Cargo | Blood definitions rechecked in trial 1 |
|---|---:|---:|---:|
| Empty project store | 230.16 | 76.50 | 33 |
| First unchanged | 6.62 | 17.27 | 0 |
| Second unchanged | 6.62 | 17.77 | 0 |
| Touch only | 7.25 | 34.84 | 0 |
| Whitespace | 14.92 | 36.09 | 0 |
| Ordinary comment | 14.08 | 36.48 | 0 |
| Triple-slash comment | 428.76 | 37.81 | 1 |
| Private constant | 431.34 | 36.78 | 7 |
| Private multiplier | 24.52 | 37.23 | 5 |
| Public body | 25.66 | 36.92 | 5 |

The triple-slash edit took 416.97–438.56 ms in Blood and the ordinary
comment took 13.67–14.37 ms. The edits precede the same exported constant.
Both preserved the program output. A count of one rechecked definition
does little to explain the elapsed time. A useful follow-up would profile
these paths separately with the compiler's self-profiler. We have no evidence
yet that one particular compiler phase caused the difference.

A second contrast concerns private edits. Changing the multiplier took
23.92–27.84 ms. Changing the bias constant took 426.89–431.80 ms. Both
edits also updated dependent test expectations. Their timing does not isolate
constant folding. Reproduce with the commands below before drawing conclusions.

```sh
make pressure-baseline FLAGS="--iterations 3 --hardware workstation"
make pressure-paper-cut FLAGS="--iterations 3 --hardware workstation"
make pressure-demo
```

## Breadth run

The complete smoke matrix used one trial per cell. It spanned 4, 8 and 16
modules, 89–341 Blood lines and 92–356 Rust lines. The single coordinated
hub signature edit took 23.15 ms with Blood and 38.89 ms with Cargo. The
growth and topology series are pipeline checks. They cannot establish a trend
or answer the 100k versus 10k question.

After adding a test Blood ran one and reused four. Changing an assertion ran
one and reused three. Both drivers ran all four tests after the hub multiplier
edit. Both caught all four failing assertions in the mutant. The clean
reruns agreed by name and outcome on all eight comparisons. These four
interventions cannot rule out false negatives elsewhere.

The first observed type-mismatch marker arrived after 116.10 ms for Blood
and 41.97 ms for Cargo. The codes were type_mismatch and E0308. This is a
polling observation of buffered output. It measures no internal compiler phase.
A test-only priority regression on the extracted Soft Serve fixture yielded
556.17 ms and 203.01 ms total test feedback respectively. Both revisions also
passed independent history replay. The Rust fixture includes third-party
dependencies. Synthetic arithmetic timings cannot price this application edit.

## Evidence ledger

- Complete smoke 1798255698549943658-291504, 789 processes.
- Three baselines 1798255817449218589-315576, 99 processes.
- Three Paper Cut passes 1798255828844006470-317298, 294 processes.
- Fixture development 1798255336766513012-262002 failed on a duplicate Blood
  name and missing Rust import. The separate corrected check was
  1798255367312023295-265846. Other development checks were not pooled.
- An interrupted in-checkout cache configuration 1798255426690829642-269770
  recorded 160 rows including 17 unsuccessful observations. The compiler
  explicitly refused that location.
- A separate disk-backed run 1798255444714850874-273947 recorded 782 rows.
  Blood identified the home directory as a checkout during one Triage check.
  That job lost seven subsequent commands. Cause unresolved. We repeated
  the entire matrix under the default temporary filesystem. Do not pool
  across these filesystems or infer a compiler defect from this refusal.

Local bundles are under results/RUN_ID. The checkout had uncommitted changes.
Use the per-file hashes in metadata.json. The recorded Git HEAD alone cannot
reconstruct this pilot. Report and analysis code evolved during development.
All timings here concern the original measurements. Planned repeated campaigns
should start from a clean revision.

## Sustained local editing

Run 1798255861579204785-321616 had 610 successful process observations.
It retained the check store for 100 edits per driver. The repeated snapshots
were private multiplier, private constant, private multiplier and public
body. Each snapshot also undoes the previous one. The session therefore
contains transitions out of constant changes as well as into them.

| Prefix length | Blood check sum, ms | Cargo check sum, ms |
|---:|---:|---:|
| 10 | 2324.33 | 384.54 |
| 25 | 5652.74 | 951.19 |
| 50 | 11672.55 | 1903.89 |
| 100 | 23467.86 | 3808.92 |

The Blood check store grew from 78,524,416 to 81,612,800 allocated bytes.
Cargo started and ended at 167,936. These measurements concern check stores
on tmpfs. They omit the validation builds, loaded standard library and
toolchain installation. The first and last ten median check durations were
225.92 and 233.69 ms for Blood, 37.83 and 37.94 ms for Cargo. Ten-edit
windows contain different mixes of edits. The large middle value for Blood
can fall between distinct latency groups. Inspect individual transitions
before treating that median as a typical edit.

We observed 1,792 child processes across the four completed runs. Of these,
1,276 were check, build or test driver invocations, eight version probes and
508 executable checks. These counts exclude child processes internal to each
driver and the harness environment probes. No failed attempt is included in
these counts. See the separate development and interruption ledger above.

## Hypothesis review

| ID | Classification | Reason |
|---|---|---|
| H1 | inconclusive | E06 medians were below 75% of cold for both, only three repetitions |
| H2 | inconclusive | Five definitions reported for the single E09 trial and first E06 trial |
| H3 | not_evaluated | No matched-line cohorts |
| H4 | not_evaluated | No paired leaf and hub campaign |
| H5 | not_evaluated | Clean oracle cannot substitute for warm verdict-disabled control |
| H6 | inconclusive | Positive retained storage and faster unchanged checks, only three repetitions |
| H7 | not_evaluated | One sustained session, no periodic reset control |
| H8 | inconclusive | Only one paired diagnostic series |
| H9 | not_evaluated | No paired agent-policy intervention |
| H10 | inconclusive | Observed ordering changes across operations, below repetition threshold |

The most useful next experiment is a paired ordinary versus triple-slash
comment on the same constant with identical compiler configuration, followed
by a separate profiling pass. Preserve the distinction between observation
and explanation.

## Follow-up fixture checks

Independent of the four campaign bundles, E18 compiled and ran both generic
revisions (1798256107216536674-339258). E19 validated both build modes
(1798256108757023366-339511). A four-step modeled repair session reset the
check cache before edits two and four (1798256110082605982-338936).
Its one-second inference assumption was supplied solely to exercise the
calculator. These checks do not alter the hypothesis classifications.

## Matched comment follow-up

See COMMENTS.md for the one-byte control, paired differences and separate query profiles.

## Does rewriting an existing comment have the same effect?

Yes for the direction of the marker effect in this four-module Blood
fixture. The slowdown persisted even above an explicitly private constant.
Whether visibility changes its magnitude remains inconclusive.

The protocol in REVISIONS.md changed Adjustment A to Adjustment B. The
comment marker and visibility stayed fixed within each edit. All four
conditions used the same hub constant with the same internal consumers.
One warmup block preceded four measured blocks. Each condition occupied
each position once. These are end-to-end check times on one i7-7700K
Linux host with Nix Blood 0.0.23 (#1b505c10, store #ce5d0f30) and
Cargo 1.100.0 driving rustc 1.100.1.

| Tool | BIAS visibility | Ordinary median ms | Triple median ms | Median paired difference ms | Triple longer |
|---|---|---:|---:|---:|---:|
| Blood | private | 21.521 | 518.121 | +495.599 | 4/4 |
| Blood | public | 24.214 | 478.773 | +454.559 | 4/4 |
| Cargo | private | 52.549 | 57.094 | +4.443 | 3/4 |
| Cargo | public | 51.767 | 53.851 | +2.393 | 3/4 |

Compute each difference within a block before taking the median. In
Blood, the public minus private marker penalty was +82.31, −142.02,
+60.70 and −4.18 ms. That spread makes a visibility claim premature.
The corresponding Cargo values were +21.88, −15.02, −1.33 and −5.53 ms.
All observations were retained, including a 110 ms ordinary Cargo check
and a 740 ms triple-slash Blood check. Host activity and page caching
were uncontrolled. Visibility changes the declaration's spelling across
arms. We did not exercise external consumers of the public BIAS.

All eight measured ordinary Blood edits reported a seal hit and zero
definitions rechecked. All eight triple-slash edits missed the seal and
rechecked one definition. All reported zero rebuilds. Compiler-reported
median peak RSS was about 34 MiB for ordinary edits and 254 MiB for
triple-slash edits in each visibility condition.

A separate instrumented block reported checkout_edit for both ordinary
edits and full for both triple-slash edits. The import counter read
9.38 and 6.93 ms for ordinary private and public edits respectively,
and 360.96 and 380.71 ms for their triple-slash counterparts. As in
COMMENTS.md, the counter includes fallback work. This single profile
cannot identify which operation consumed the additional time.

### Evidence and replay

- Main run 1798261152251552651-627768 at e03f572 recorded 280 successful
  processes including 56 warmup records. Only 32 edited checks enter the table.
- Profile 1798261223449910423-649166 recorded 28 successful processes in
  a working tree containing the additional analysis and scheduling tests.
  Profile timings stay separate.
- Raw streams live in results/<id>/measurements.jsonl. The paired summaries
  were generated after the main run. See dist/BW-002/<id>/findings.json
  under revisions and the adjacent report.md. Both bundles verified locally.

```sh
make pressure-revisions TOPOLOGY=heart FLAGS="--iterations 4 --warmup 1"
make pressure-export
make pressure-revisions LANGUAGE=blood TOPOLOGY=heart FLAGS=--query-profile
make pressure-export
python3 scripts/validate-pressure.py
```

The next discriminating control is a documentation edit above a function
compared with the same edit above a constant. That would test whether
the observed admission route depends on declaration kind.
