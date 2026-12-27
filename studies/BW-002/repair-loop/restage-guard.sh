#!/usr/bin/env bash
# Companion to the generation-one assertion in Blood's qv2/staged_tests.blood.
set -euo pipefail
probe=$(cd "$(dirname "$0")" && pwd)
compiler=${1:?absolute compiler wrapper}
[[ $compiler = /* && -x $compiler ]]
out=$(mktemp -d "${TMPDIR:?}/bw-body.XXXXXXXX")
echo "$out"
export BLOOD_CACHE_DIR="$out/cache" BLOOD_DAEMON=0 BLOOD_QUERY_PROFILE=1 BLOOD_OFFLINE=1
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_CALLS=off BLOOD_THREADS=4 BLOOD_JOBS=4
unset BLOOD_DB
mkdir "$out/src"
cd "$out/src"
echo 'Package { name: "app" }' > package.blood
printf 'namespace app\ntest "body" { assert val() == 1u64 }\n' > helper_tests.blood
for step in initial edit repeat repair; do
    want=0
    case "$step" in edit|repeat) want=1 ;; esac
    if [[ $step != repeat ]]; then
        printf 'namespace app\npub fn val() -> u64 { %su64 }\n' "$((1+want))" > helper.blood
    fi
    code=0
    timeout 120 "$compiler" --json test > "$out/$step.json" 2> "$out/$step.log" || code=$?
    [[ $code = "$want" ]]
    jq -e --argjson want "$want" '.failed == $want and .passed == 1-$want and
        (.choices | length) == 1 and (.choices[0].name == "app.body") and
        ($want == 0 or (.executed == 1 and (.choices[0].observation.detail | contains("assert failed"))))' "$out/$step.json" >/dev/null
    jq -c '[.generation,.head,.evaluated]' "$out/$step.json"
done
jq -es 'all(.[]; .generation == 1) and
    (map(.head) | unique | length == 1) and
    .[0].head == .[0].evaluated and .[1].evaluated != .[0].head and
    .[1].evaluated == .[2].evaluated and .[3].evaluated == .[0].head' \
    "$out"/{initial,edit,repeat,repair}.json

# Check both staged-only and previously checked enum histories against a clean import.
bash "$probe/staged.sh" "$compiler" | tee "$out/enum.log"
enum=$(head -1 "$out/enum.log")
jq -es '.[0].head != .[1].head and .[1].head == .[1].evaluated and
    .[1].head == .[2].head and .[1].generation == .[2].generation' \
    "$enum"/{staged-initial,staged-edit,staged-repeat}.json
jq -es '(map(.head) | unique | length == 1) and .[1].head != .[1].evaluated' \
    "$enum"/{seal,checked-edit,checked-repeat,checked-restore}.json
grep -q '^admit verb=test path=checkout_edit edits=1$' "$enum/staged-edit.log"
grep -q '^admit verb=test path=checkout_edit edits=0$' "$enum/staged-repeat.log"
