# Avoid full import for a pure permutation of public unit enum variants

Could checkout_edit handle reordering the same fieldless enum variants?
The tag order is significant to derived Ord, so the edited definition
must still invalidate consumers. The reserved member names stay the same.

## Reproduction

I tested a local development build of 1e9b6be604e488535a86fd21174e84b241bae628
on x86_64 Linux, using a matching standard store. Run in Bash with that
compiler on PATH. The first check before testing matters.

```bash
set -eu
lab=$(mktemp -d)
mkdir "$lab/src"
cd "$lab/src"
export BLOOD_CACHE_DIR="$lab/cache" BLOOD_DAEMON=0 BLOOD_QUERY_PROFILE=1
unset BLOOD_DB
echo 'Package { name: "probe" }' > package.blood
cat > priority_tests.blood <<'SRC'
namespace probe
test "priority" { assert std.Ord.cmp(Mode.Fixed, Mode.Double) is .Less }
test "arithmetic" { assert 2u64 + 3 == 5 }
SRC
write_enum() {
    printf 'namespace probe\n@derive(std.Eq, std.Ord, Copy)\npub enum Mode { %s }\n' "$1" > mode.blood
}
write_enum 'Fixed, Double'
blood --json check > "$lab/seal.json"
blood --json test > "$lab/initial.json"
write_enum 'Double, Fixed'
for step in edit repeat; do
    status=0
    blood --json test > "$lab/$step.json" 2> "$lab/$step.log" || status=$?
    test "$status" = 1
    grep '^admit verb=test' "$lab/$step.log"
    jq '{head,evaluated,executed,cached,failed}' "$lab/$step.json"
done
write_enum 'Fixed, Double'
blood --json test > "$lab/restore.json"
```

## Observations

Both red invocations reported full with one edit. Each ran the priority
test, correctly detected the failure and reused the arithmetic pass.
Removing the initial check and starting from an empty cache changes the
second red invocation to checkout_edit with zero edits. That distinction
agrees with the staged-only head advancement introduced in #7034.

## Possible approach

I tested a local prototype with the same reproducer. Both red invocations
reported checkout_edit with one edit. Each still ran and failed priority,
reused arithmetic and passed after restoration. These are path observations.
The elapsed-time and memory effects remain open.

Admit only a verified permutation. Require identical resolved slots,
the same unique public unit names and unchanged metadata, with no
payloads, generics or variant attributes. Normalize a temporary copy to
the prior order for comparison, then apply the actual new form with
UpdateDef. Retain fallback on any uncertainty. This is separate from
the documentation-only change in #7021.

The goal is to avoid rebuilding the catalog while keeping tag-dependent
results correct. I would be interested in any catalog consumers that
depend on the declaration order of reserved names. There is a tradeoff
on a staged-only head because avoiding fallback can also avoid the
one-time advance introduced by #7034.

Prototype and regression test on my fork

https://github.com/ducks/blood/commit/3395c7012c1fbbc1437e21bdf4a36c5f37718b05

Codex assisted with the investigation, prototype, tests and issue draft.
