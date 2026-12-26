# Does reversing an enum invalidate an unchanged test?

Prediction before execution. In A, Red(9) sorts before Blue(1) because
derived ordering compares tags first. Reversing the declarations in B
should reverse that comparison. A fixed assertion for A should fail in
B, and pass again after restoring A. A documentation edit before the
reorder should preserve behavior. A separate arithmetic test controls
for unrelated invalidation. Compare warm test verdicts and executable
output against a fresh B in separate caches. Record selection counters
without guessing which cached results were used from elapsed time.

## Protocol

From the repository root in nix develop on x86_64 Linux, run

```sh
probe=studies/BW-002/reorder
export BW_LAB=$(mktemp -d "$HOME/bw-reorder.XXXXXXXX")
bash "$probe/run.sh"
bash "$probe/test-verifier.sh" "$BW_LAB"/reorder.*
bash "$probe/repeat.sh"
bash "$probe/repeat.sh" "$(command -v blood)" reorder
bash "$probe/repeat.sh" "$(command -v blood)" failing
```

Use an absolute BW_LAB outside any checkout. The default is /tmp.
Allow about 1 GiB of free space per compiler. Each script prints its
evidence directory. Keep the raw logs locally. To use a development
compiler, pass its absolute wrapper path as argument one, with its own
matching standard store as in ../enum-docs/CAMPAIGN.md.

Each step invokes test, check and build --dev against the same package
with three independent caches and separate output files. This keeps a
successful check from advancing the test workspace. Test execution uses
the default engine. Query profiling is on, the daemon is off and worker
settings are four. The fresh reversal uses three new caches at the same
source path. Source hashes, stdout, JSON verdicts, profiles and exit codes
are retained. Revalidate with python3 verify.py DIR from this folder.
The verifier checks the expected failing assertion by name, compares
check answers for identical revisions within each compiler and requires
the expected output independently of test verdicts. Missing admission
lines appear as null. Cache reuse comes from per-test cached flags and
aggregate counters. An observation can still say ran=1 on a cached result.

An initial setup inside Bloodwork failed with cache_inside_checkout.
A six-step release pilot used a shared executable path. The seven-step
protocol below adds the unchanged retry and distinct executable paths.
These probes measure correctness and routing only. No latency comparisons
are warranted. The fixed assertion is intentionally false after reversal.

## Observations

Blood 0.0.23 from the flake and both development builds of
65572218369cb110259629c04a216f6f2ea23d91 from ../enum-docs/README.md
were tested with the full standard library. The candidate uses enum.patch.
See std/meta/derive_tests.blood in the release for payload ordering cases.

| Revision | Definitions rechecked by check | Tests executed | Cached | Failed | Native stdout |
|---|---:|---:|---:|---:|---|
| Initial | 7 | 2 | 0 | 0 | red |
| Unchanged | 0 | 0 | 2 | 0 | red |
| Documentation only | 1 | 0 | 2 | 0 | red |
| Reverse variants | 4 | 1 | 1 | 1 | blue |
| Retry unchanged | 0 | 1 | 1 | 1 | blue |
| Restore documented order | 4 | 0 | 2 | 0 | red |
| Fresh reversed | 7 | 2 | 0 | 1 | blue |

The table held for all three compilers and a second release run. The
candidate used checkout_edit for the documentation edit in all three
verbs. The release and control used full. All three used full on the
reversal. Warm and fresh reversal agreed on the assertion failure, output
and check answers within each build. The unrelated arithmetic result
remained cached on warm reversal. No stale result was observed here.

The unchanged retry after failure is particularly interesting. Check
reported checkout_edit with zero edits. Test again reported full with
one edit. Its JSON head stayed at the initial value through the warm
sequence while evaluated followed the revisions. On restore the candidate
test used checkout_edit while check used full. Relative to the initial
source, restoration leaves only a documentation change. Relative to the
last successful check, it changes variant order. This is consistent with
different baselines. A profile line alone cannot establish the internal
cost of the repeated work.

## Passing controls added after observing the retry

repeat.sh holds one cache across test, edit, test, test, check, test.
With a documentation edit on the release and candidate, both tests were
cached after the edit. With a reorder on the release, a replacement test
checks that exactly one direction compares less. One test executed on
reorder and both were cached on the immediate repeat. In all three
controls that repeat emitted no admission line. The intervening check
reported one edit. The final test reported zero edits with head equal
to evaluated. The passing reorder uses a different assertion, so this
comparison cannot isolate the effect of a failing verdict alone.

## Same failing assertion before and after check

The failing mode on 0.0.23 reverses the original variants without a
preceding documentation edit. Both failing tests before check reported
full with one edit. In the same cache, check succeeded and the next
test reported checkout_edit with zero edits. All three test invocations
executed the same failing assertion and reused the arithmetic result.
Source hashes stayed identical. This separates admission from execution.
Measuring whether the extra check pays for itself across repeated failed
tests requires a timed comparison including that check's cost.
