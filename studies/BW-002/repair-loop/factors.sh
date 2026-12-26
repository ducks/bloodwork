#!/usr/bin/env bash
set -euo pipefail
pair=${1:?absolute compiler pair directory}
[[ $pair = /* && -d $pair/tmp && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
export TMPDIR="${2:-$pair/tmp}" BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cli=target/debug/bloodwork
mkdir -p results
mode=${3:-factors}
case "$mode" in
    factors) cells=(4:4 96:96 4:96 96:4) ;;
    fanout) cells=(1:96 96:96 16:96 48:96) ;;
    *) echo "expected factors or fanout" >&2; exit 2 ;;
esac
out=$(mktemp -d "results/$mode.XXXXXXXX")
echo "$out"
sha256sum "$cli" > "$out/harness.sha256"
for arm in control candidate; do
    sha256sum < "$pair/$arm" > "$out/$arm.sha256"
done
if cmp -s "$out/control.sha256" "$out/candidate.sha256"; then exit 1; fi
sequence=()
for cell in "${cells[@]}"; do
    if (( ${#sequence[@]} % 4 == 0 )); then
        sequence+=("$cell:control" "$cell:candidate")
    else
        sequence+=("$cell:candidate" "$cell:control")
    fi
done
for i in 0 1 2 3 4 5 6 7 7 6 5 4 3 2 1 0; do
    IFS=: read -r modules groups arm <<< "${sequence[i]}"
    while [[ $(df -Pk "$out" | awk 'END {print $4}') -lt 262144 ]]; do echo "Waiting for result storage"; sleep 30; done
    echo "Starting $modules $groups $arm"
    size=$modules
    extra=()
    if [[ $mode == fanout ]]; then
        size=96
        extra=(--enum-users "$modules")
    fi
    [[ $(df -Pk "$TMPDIR" | awk 'END {print $4}') -gt 1048576 ]] || { echo "low scratch space" >&2; exit 1; }
    sha256sum -c "$out/harness.sha256"
    sha256sum < "$pair/$arm" | cmp - "$out/$arm.sha256"
    log=$(mktemp "$out/$modules-$groups-$arm.XXXXXXXX")
    PATH="$pair/$arm-bin:$PATH" "$cli" study run BW-002 --experiment repair-loop \
        --language blood --profile smoke --seed 42 --modules "$size" "${extra[@]}" --functions 4 \
        --test-groups "$groups" --timeout 120 --warmup 0 --iterations 1 --retries 50 > "$log"
    id=$(jq -er .id "$log")
    printf '%s %s %s %s\n' "$modules" "$groups" "$arm" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
