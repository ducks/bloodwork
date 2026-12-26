#!/usr/bin/env bash
# Exercise checkout admission with a tiny source-only standard namespace.
set -euo pipefail
compiler=${1:?absolute path to Blood}
expected=${2:?expected documentation path (full or checkout_edit)}
[[ $compiler = /* && ( $expected = full || $expected = checkout_edit ) ]]
work=$(mktemp -d "${TMPDIR:-/tmp}/bw-enum.XXXXXXXX")
echo "Evidence: $work"
mkdir -p "$work/src"/{std,probe}
cd "$work/src"
export BLOOD_OFFLINE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_DAEMON=0 BLOOD_CALLS=off
export BLOOD_STD_STORE=0 BLOOD_QUERY_PROFILE=1 BLOOD_CACHE_DIR="$work/cache"
unset BLOOD_DB
"$compiler" --version | tee "$work/version.txt"
sha256sum < "$compiler" > "$work/compiler.sha256"
echo 'Workspace { members: ["std", "probe"] }' > workspace.blood
echo 'Package { name: "std", trust: .Std }' > std/package.blood
echo 'namespace std' > std/empty.blood
echo 'Package { name: "probe" }' > probe/package.blood
cat >probe/read.blood <<'SRC'
namespace probe
pub fn read(value: Color) -> u64 {
    match value {
        .Red => 1
        .Blue => 2
    }
}
SRC
check() {
    local step=$1 doc=$2 variants=$3
    printf 'namespace probe\n/// %s\npub enum Color { %s }\n' "$doc" "$variants" > probe/color.blood
    cp probe/color.blood "$work/$step.blood"
    local code=0
    timeout 60 "$compiler" --json check >"$work/$step.json" 2>"$work/$step.log" || code=$?
    echo "$step exit=$code"
    grep '^admit verb=check' "$work/$step.log"
    if [[ $step = add || $step = clean-add ]]; then
        [[ $code = 1 ]]
        jq -e '.ok == false and any(.diagnostics[]; contains("non_exhaustive_match") and contains("probe.read") and contains("Green"))' "$work/$step.json" >/dev/null
    else
        [[ $code = 0 ]]
        jq -e '.ok == true' "$work/$step.json" >/dev/null
    fi
}
check initial 'Colors A' 'Red, Blue'
check docs 'Colors B' 'Red, Blue'
grep -q "^admit verb=check path=$expected edits=1$" "$work/docs.log"
"$compiler" show probe.Color --docs >"$work/show.txt" 2>"$work/show.log"
grep -Fx 'Colors B' "$work/show.txt"
check longer 'An expanded color palette' 'Red, Blue'
grep -q "^admit verb=check path=$expected edits=1$" "$work/longer.log"
"$compiler" show probe.Color --docs >"$work/longer.txt" 2>"$work/longer-show.log"
grep -Fx 'An expanded color palette' "$work/longer.txt"
check add 'Colors C' 'Red, Blue, Green'
grep -q '^admit verb=check path=full ' "$work/add.log"
BLOOD_CACHE_DIR="$work/fresh" check clean-add 'Colors C' 'Red, Blue, Green'
diff -u <(jq -c .diagnostics "$work/add.json") <(jq -c .diagnostics "$work/clean-add.json")
check repair 'Colors D' 'Red, Blue'
"$compiler" show probe.Color --docs >"$work/repaired.txt" 2>"$work/repair-show.log"
grep -Fx 'Colors D' "$work/repaired.txt"
if grep -q 'Green' "$work/repaired.txt"; then
    echo "Stale variant after repair" >&2
    exit 1
fi
check reorder 'Colors E' 'Blue, Red'
grep -q '^admit verb=check path=full edits=1$' "$work/reorder.log"
jq -e -s '.[0].head != .[1].head and .[1].rechecked >= 1' "$work/repair.json" "$work/reorder.json" >/dev/null
"$compiler" show probe.Color >"$work/reorder.txt" 2>"$work/reorder-show.log"
grep -Eq 'Color.*Blue.*Red' "$work/reorder.txt"
