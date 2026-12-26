#!/usr/bin/env bash
# Four sessions in ABBA order, two complete blocks per session.
set -euo pipefail
pair=${1:?absolute path to compiler pair}
[[ $pair = /* && -d $pair/tmp && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
if cmp -s "$pair/control" "$pair/candidate"; then
    echo "identical binaries" >&2
    exit 1
fi
export TMPDIR="$pair/tmp" BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cli=target/debug/bloodwork
args=(BW-002 --experiment repair-loop --language blood --profile standard --seed 42
    --modules 96 --functions 24 --timeout 120 --warmup 0 --iterations 2)
case ${2:-test} in
    checked) args+=(--prime-check) ;;
    test) ;;
    *) echo "select test or checked" >&2; exit 2 ;;
esac
mkdir -p results
out=$(mktemp -d results/repair-abba.XXXXXXXX)
echo "$out"
"$cli" study plan "${args[@]}" > "$out/plan.json"
sha256sum "$cli" > "$out/harness.sha256"
for arm in control candidate candidate control; do
    [[ $(df -Pk "$TMPDIR" | awk 'END {print $4}') -gt 786432 ]] || { echo "low scratch space" >&2; exit 1; }
    sha256sum -c "$out/harness.sha256"
    sha=$(sha256sum < "$pair/$arm" | cut -d' ' -f1)
    echo "Starting $arm $sha"
    PATH="$pair/$arm-bin:$PATH" "$cli" study run "${args[@]}" > "$out/current.json"
    id=$(jq -er .id "$out/current.json")
    printf '%s %s %s\n' "$arm" "$sha" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
python3 -B studies/BW-002/repair-loop/campaign.py "$out" | tee "$out/paired.json"
