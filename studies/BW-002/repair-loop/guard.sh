#!/usr/bin/env bash
# Exercise the isolated prototype on a minimal checkout without a mounted std.
set -euo pipefail
compiler=${1:?absolute compiler path}
expected=${2:?full or checkout_edit}
[[ $compiler = /* && ( $expected == full || $expected == checkout_edit ) ]]
out=$(mktemp -d "${TMPDIR:-/tmp}/bw-permutation.XXXXXXXX")
echo "$out"
mkdir -p "$out/src"/{probe,std}
cd "$out/src"
export BLOOD_OFFLINE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_STD_STORE=0
export BLOOD_DAEMON=0 BLOOD_QUERY_PROFILE=1 BLOOD_CALLS=off
unset BLOOD_DB
echo 'Workspace { members: ["std", "probe"] }' >workspace.blood
echo 'Package { name: "std", trust: .Std }' >std/package.blood
echo 'namespace std' >std/empty.blood
echo 'Package { name: "probe" }' >probe/package.blood
echo 'namespace probe
pub fn read(c: Color) -> u64 {
    match c {
        .Red => 1
        .Blue => 2
    }
}' > probe/read.blood
trial() {
    local step=$1 variants=$2 path=$3 exit=$4 rc=0
    printf 'namespace probe\npub enum Color { %s }\n' "$variants" >probe/color.blood
    cp probe/color.blood "$out/$step.blood"
    for cache in warm "$step-clean"; do
        rc=0
        BLOOD_CACHE_DIR="$out/$cache" timeout 60 "$compiler" --json check >"$out/$step-$cache.json" 2>"$out/$step-$cache.log" || rc=$?
        echo "$rc" > "$out/$step-$cache.exit"
        [[ $rc == "$exit" ]]
        jq -e --argjson rc "$rc" '.ok == ($rc == 0)' "$out/$step-$cache.json" >/dev/null
    done
    if [[ $step == duplicate ]]; then
        jq -e '.stage=="load" and any(.diagnostics[];contains("duplicate enum variant"))' "$out/$step-warm.json" >/dev/null
    else
        grep '^admit verb=check' "$out/$step-warm.log"
    fi
    if [[ $path != initial && $step != duplicate ]]; then grep -q "^admit verb=check path=$path " "$out/$step-warm.log"; fi
    jq -es '.[0].diagnostics == .[1].diagnostics and (if .[0].ok then .[0].answers == .[1].answers else (.[0].diagnostics|length)>0 end)' \
        "$out/$step-warm.json" "$out/$step-$step-clean.json" >/dev/null
}
trial initial 'Red, Blue' initial 0
trial reorder 'Blue, Red' "$expected" 0
trial rename 'Blue, Green' full 1
trial add 'Blue, Red, Green' full 1
trial duplicate 'Blue, Blue' load 1
trial restore 'Red, Blue' "$expected" 0
