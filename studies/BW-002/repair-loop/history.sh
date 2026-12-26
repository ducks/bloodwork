#!/usr/bin/env bash
# Run from Bloodwork in nix develop with the pair built by build-pair.sh.
set -euo pipefail
pair=${1:?absolute compiler pair directory}
[[ $pair = /* && -d $pair/tmp && -x $pair/control-bin/blood && -x $pair/candidate-bin/blood ]]
export TMPDIR="$pair/tmp" BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
modules=${3:-4}
cli=target/debug/bloodwork
args=(BW-002 --experiment repair-loop --language blood --profile smoke --seed 42
    --modules "$modules" --functions 4 --timeout 120 --warmup 0 --iterations 1)
mkdir -p results
name=history
if [[ -n ${2:-} ]]; then
    args+=(--retries "$2")
    name=retries
fi
out=$(mktemp -d "results/$name.XXXXXXXX")
echo "$out"
sha256sum "$cli" > "$out/harness.sha256"
for arm in control candidate; do
    sha256sum < "$pair/$arm" > "$out/$arm.sha256"
done
if cmp -s "$out/control.sha256" "$out/candidate.sha256"; then exit 1; fi
# Each setup reverses compiler order in the second half.
for trial in control-test candidate-test candidate-checked control-checked \
             control-checked candidate-checked candidate-test control-test; do
    arm=${trial%-*}
    extra=()
    if [[ $trial == *-checked ]]; then extra+=(--prime-check); fi
    [[ $(df -Pk "$TMPDIR" | awk 'END {print $4}') -gt 1048576 ]] || { echo "low scratch space" >&2; exit 1; }
    sha256sum -c "$out/harness.sha256"
    sha256sum < "$pair/$arm" | cmp - "$out/$arm.sha256"
    echo "$trial"
    log=$(mktemp "$out/$trial.XXXXXXXX")
    PATH="$pair/$arm-bin:$PATH" "$cli" study run "${args[@]}" "${extra[@]}" > "$log"
    id=$(jq -er .id "$log")
    printf '%s %s\n' "$trial" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
