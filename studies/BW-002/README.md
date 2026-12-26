# BW-002 · Blood Pressure

An investigation into compiler performance under sustained development workloads.

What does a developer wait for after an edit? The study measures individual
commands and complete sequences. Results describe particular programs, machines
and toolchain versions. Start with REPRODUCTION.md and PROFILES.md. Read HYPOTHESES.md before
interpreting the numbers, METHODOLOGY.md for the controls and LIMITATIONS.md
before comparing results. claims.json and upstream-claims.md separate published
claims from independent measurements.

study.json is the public study definition. CLI experiments 008 and 010 are
earlier probes. The public identifier BW-002 is independent of CLI 002.
The generator, scheduling and analysis live under src/pressure. Storage and
process capture use the common lab module. All results use ordinary Bloodwork
bundles. No submission, publishing or model access is involved.

| Series | Make suffix | Protocol |
|---|---|---|
| A Resting Pressure | baseline | version, check, debug, release and test baselines |
| B The Paper Cut | paper-cut | seven isolated edits with fresh baselines |
| B follow-up | comments | one-byte marker control, see COMMENTS.md |
| B text revisions | revisions | existing comment text on private and public constants, see REVISIONS.md |
| C Open Heart Surgery | surgery | constants, signatures, records, modules and rename |
| D Hypertension | scaling | N, 2N, 4N with E06 then E09 |
| E Circulatory Problems | topology | eight logical graphs with E06 then E09 |
| F The Stress Test | stress | stored sequence of revisions |
| G Blood Loss | cache | repeated returns to the baseline and storage samples |
| H Triage | triage | incremental tests, isolated reruns and a behavioral mutant |
| I Emergency Room | diagnostics | wrong type, unknown identifier and missing argument |
| J Recovery Time | recovery | repeated rejection, repair, unchanged check and tests |
| K Second Opinion | soft-serve | paired priority regression on BW-001 |
| L The Cost of Waiting | cost | replay F and sum measured wait by prefix |

The smoke profile intentionally has very few samples per cell. Public findings
need an independent review of coverage, configuration and artifacts.

For the isolated compiler intervention on 0.0.23, see backport/README.md.
It is opt-in and does not change the default toolchain.

The enum-docs probe tests a separate documentation-only optimization
against upstream 65572218 and a missing-match regression. See
enum-docs/README.md for the local patch and its limits.

For a payload enum whose derived ordering changes under a variant
reorder, see reorder/README.md. This standalone correctness probe compares
native output, assertion failures and test reuse across edits and repair.

For the cost of retrying unchanged failures versus checking first,
see repair-loop/README.md. Use --experiment repair-loop --language blood.
