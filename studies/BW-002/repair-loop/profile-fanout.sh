#!/usr/bin/env bash
# Run separately from timings. Use the same build pair and scratch filesystem.
set -euo pipefail
pair=${1:?absolute compiler pair directory}
[[ $pair = /* && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
export TMPDIR="${2:-$pair/tmp}" BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cli=target/debug/bloodwork
out=$(mktemp -d results/fanout-profile.XXXXXXXX)
echo "$out"
for users in 1 16 48 96; do
    for arm in control candidate; do
        log="$out/$users-$arm.json"
        PATH="$pair/$arm-bin:$PATH" "$cli" study run BW-002 --experiment repair-loop \
            --language blood --profile smoke --seed 42 --modules 96 --functions 4 \
            --test-groups 96 --enum-users "$users" --timeout 120 --warmup 0 \
            --iterations 1 --retries 1 --query-profile > "$log"
        id=$(jq -er .id "$log")
        printf '%s %s %s\n' "$users" "$arm" "$id" | tee -a "$out/order.txt"
        "$cli" results verify "$id"
    done
done
