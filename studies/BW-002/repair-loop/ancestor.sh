#!/usr/bin/env bash
# Paired diagnostic sessions. Use one compiler and a separate cache for each run.
set -euo pipefail
build=${1:?absolute diagnostic build directory}
[[ $build = /* && -x $build/candidate-bin/blood ]]
export TMPDIR=${2:-$build/tmp} BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
export PATH="$build/candidate-bin:$PATH"
unset BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cli=target/debug/bloodwork
p=$(dirname "$0")
mkdir -p results
out=$(mktemp -d results/ancestor.XXXXXXXX)
echo "$out"
sha256sum "$cli" "$build/candidate" "$p"/{unit-permutation,restage,ancestor}.patch > "$out/inputs.sha256"
for cell in 96-off 96-on 1-on 1-off; do
    users=${cell%-*}
    mode=${cell#*-}
    BW_ANCESTOR=$mode "$cli" study run BW-002 --experiment repair-loop \
        --language blood --profile smoke --seed 42 --modules 96 --functions 4 \
        --test-groups 96 --enum-users "$users" --timeout 120 --warmup 0 \
        --iterations 1 --retries 1 --query-profile > "$out/$cell.json"
    id=$(jq -er .id "$out/$cell.json")
    printf '%s %s %s\n' "$users" "$mode" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
