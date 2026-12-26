#!/usr/bin/env bash
# Run from the Bloodwork checkout inside nix develop after make build.
set -euo pipefail
pair=${1:?absolute path containing both compiler binaries and wrappers}
[[ $pair = /* && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
if cmp -s "$pair/control" "$pair/candidate"; then
    echo "Expected distinct binaries" >&2
    exit 1
fi
export BLOOD_OFFLINE=1 BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE
cli=$PWD/target/debug/bloodwork
opts=(BW-002 --experiment enum-docs --profile standard --language blood --modules 96
    --functions 24 --edits 6 --iterations 1 --warmup 0 --seed 42 --timeout 180)
"$cli" study plan "${opts[@]}"
mkdir -p results
out=$(mktemp -d results/enum-abba.XXXXXXXX)
echo "Campaign: $out"
for arm in control candidate candidate control; do
    digest=$(sha256sum < "$pair/$arm" | cut -d' ' -f1)
    echo "$arm $digest"
    PATH="$pair/$arm-bin:$PATH" "$cli" study run "${opts[@]}" > "$out/last.json"
    id=$(jq -er .id "$out/last.json")
    printf '%s %s %s\n' "$arm" "$digest" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
python3 studies/BW-002/enum-docs/summarize.py "$out/order.txt" | tee "$out/paired.json"
