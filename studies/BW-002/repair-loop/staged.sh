#!/usr/bin/env bash
# Exercise the same unit reorder from a staged-only and a checked baseline.
set -euo pipefail
compiler=${1:?absolute path to prepared compiler wrapper}
[[ $compiler = /* && -x $compiler ]]
out=$(mktemp -d "${TMPDIR:-/tmp}/bw-staged.XXXXXXXX")
echo "$out"
export BLOOD_OFFLINE=1 BLOOD_DAEMON=0 BLOOD_QUERY_PROFILE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
export BLOOD_CALLS=off BLOOD_THREADS=4 BLOOD_JOBS=4
unset BLOOD_DB
mkdir "$out/src"
cd "$out/src"
echo 'Package { name: "probe" }' > package.blood
cat > priority_tests.blood <<'SRC'
namespace probe
test "priority" { assert std.Ord.cmp(Mode.Fixed, Mode.Double) is .Less }
test "arithmetic" { assert 2u64 + 3 == 5 }
SRC
write_enum() {
    printf 'namespace probe\n@derive(std.Eq, std.Ord, Copy)\npub enum Mode { %s }\n' "$1" > mode.blood
}
run() {
    local name=$1 verb=$2 fail=$3 code=0
    sha256sum ./*.blood > "$out/$name.sha256"
    timeout 120 "$compiler" --json "$verb" > "$out/$name.json" 2> "$out/$name.log" || code=$?
    echo "$code" > "$out/$name.exit"
    [[ $code = "$fail" ]]
    jq -e --argjson fail "$fail" '.ok == ($fail == 0)' "$out/$name.json" >/dev/null
    if [[ $verb = test ]]; then
        jq -e --argjson fail "$fail" '
            .executed + .cached == 2 and .passed == 2 - $fail and .failed == $fail and
            any(.choices[]; .name == "probe.arithmetic" and .observation.stop == "Complete") and
            any(.choices[]; .name == "probe.priority" and
                (if $fail == 1 then .cached == false and .observation.stop == "Failed" and
                    (.observation.detail | contains("assert failed")) else .observation.stop == "Complete" end))
        ' "$out/$name.json" >/dev/null
    fi
    printf '%s ' "$name"
    grep '^admit verb=' "$out/$name.log" || echo 'no admission line'
    jq -c '[.generation,.head,.evaluated,.executed,.cached]' "$out/$name.json"
}
for mode in staged checked; do
    export BLOOD_CACHE_DIR="$out/$mode-cache"
    write_enum 'Fixed, Double'
    if [[ $mode = checked ]]; then run seal check 0; fi
    run "$mode-initial" test 0
    write_enum 'Double, Fixed'
    run "$mode-edit" test 1
    run "$mode-repeat" test 1
    cmp "$out/$mode-edit.sha256" "$out/$mode-repeat.sha256"
    jq -es '.[0].evaluated == .[1].evaluated' "$out/$mode-edit.json" "$out/$mode-repeat.json" >/dev/null
    write_enum 'Fixed, Double'
    run "$mode-restore" test 0
    cmp "$out/$mode-initial.sha256" "$out/$mode-restore.sha256"
done
export BLOOD_CACHE_DIR="$out/clean-cache"
write_enum 'Double, Fixed'
run clean test 1
# Store snapshot IDs may differ by history. Compare test dependency cones and verdicts.
cmp "$out/clean.sha256" "$out/staged-edit.sha256"
cmp "$out/clean.sha256" "$out/checked-edit.sha256"
jq -es 'map([.choices[] | [.name,.cone,.observation.stop]] | sort) | unique | length == 1'  "$out"/{staged-edit,staged-repeat,checked-edit,checked-repeat,clean}.json >/dev/null
