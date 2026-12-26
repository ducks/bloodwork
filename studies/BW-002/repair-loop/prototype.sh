#!/usr/bin/env bash
# Run from Bloodwork after provisioning two dev binaries with matching std stores.
set -euo pipefail
pair=${1:?absolute path to compiler pair}
[[ $pair = /* && -d $pair/tmp && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
if cmp -s "$pair/control" "$pair/candidate"; then
    echo "identical binaries" >&2
    exit 1
fi
export TMPDIR="$pair/tmp" BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE
cli=target/debug/bloodwork
args=(BW-002 --experiment repair-loop --language blood --profile standard --seed 42
    --modules 96 --functions 24 --timeout 120 --warmup 0 --iterations 1 --query-profile)
mkdir -p results
out=$(mktemp -d results/repair-pair.XXXXXXXX)
echo "$out"
for arm in control candidate; do
    sha256sum < "$pair/$arm" > "$out/$arm.sha256"
    PATH="$pair/$arm-bin:$PATH" "$cli" study run "${args[@]}" > "$out/$arm.json"
    "$cli" results verify "$(jq -er .id "$out/$arm.json")"
done
python3 studies/BW-002/repair-loop/compare.py "$out" | tee "$out/comparison.json"
