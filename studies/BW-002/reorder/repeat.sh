#!/usr/bin/env bash
# Repeat a revision with and without an intervening check.
set -euo pipefail
compiler=${1:-$(command -v blood)}
[[ $compiler = /* && -x $compiler ]]
out=$(mktemp -d "${BW_LAB:-/tmp}/repeat.XXXXXXXX")
echo "$out"
mkdir "$out/src"
cp "$(dirname "$0")"/*.blood "$out/src/"
cd "$out/src"
export BLOOD_OFFLINE=1 BLOOD_DAEMON=0 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
export BLOOD_CALLS=off BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_QUERY_PROFILE=1
export BLOOD_CACHE_DIR="$out/cache"
unset BLOOD_DB
"$compiler" --version > "$out/version.txt"
run() {
    local step=$1 verb=$2
    local code=0 expected=0
    if [[ ( $mode == failing || $mode == body ) && $verb == test && $step != initial ]]; then expected=1; fi
    timeout 90 "$compiler" --json "$verb" > "$out/$step.json" 2> "$out/$step.log" || code=$?
    echo "$code" > "$out/$step.exit"
    [[ $code == "$expected" ]]
    if (( expected )); then
        jq -e '(.ok == false) and .failed == 1 and any(.choices[]; .name == "probe.red precedes blue" and .observation.stop == "Failed" and (.observation.detail | contains("assert failed")))' "$out/$step.json" >/dev/null
    else
        jq -e '.ok' "$out/$step.json" >/dev/null
    fi
    echo "$step"
    grep '^admit ' "$out/$step.log" || echo 'no admission line'
    if [[ $verb == test ]]; then
        jq -e --argjson failures "$expected" '.passed == 2 - $failures and .failed == $failures and .executed + .cached == 2' "$out/$step.json" >/dev/null
        jq -c '[.executed,.cached,.head,.evaluated]' "$out/$step.json"
    fi
}
mode=${2:-docs}
case $mode in
    body)
        run initial test
        sed -i "s/is .Less/is .Greater/" main.blood ;;
    docs)
        run initial test
        sed -i "s/Palette A/Palette B/" color.blood ;;
    reorder|failing)
        if [[ $mode == reorder ]]; then
            sed -i "s/assert red_first()/assert red_first() != (std.Ord.cmp(Color.Blue(1), Color.Red(9)) is .Less)/" order_tests.blood
        fi
        run initial test
        sed -i "s/Red(u64), Blue(u64)/Blue(u64), Red(u64)/" color.blood ;;
    *) exit 2 ;;
esac
sha256sum ./*.blood > "$out/hashes"
run edited test
run repeated test
run sync check
run after test
sha256sum --check "$out/hashes"
