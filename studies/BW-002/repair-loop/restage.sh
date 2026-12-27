#!/usr/bin/env bash
# Original three builds, optionally adding exact-coverage ancestor reuse.
set -euo pipefail
pair=${1:?original build pair}
third=${2:?restaged build directory}
export TMPDIR=${3:?scratch directory} BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_OFFLINE=1 BLOOD_DAEMON=0
unset BW_ANCESTOR BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cli=target/debug/bloodwork
mkdir -p results
study=restage
users=96
arms=(control candidate restage)
if (( $# >= 4 )); then
    study=reuse
    fourth=${4:?reuse build directory}
    users=${5:-96}
    [[ $users = 1 || $users = 96 ]]
    arms+=(reuse)
fi
out=$(mktemp -d "results/$study.XXXXXXXX")
echo "$out"
sha256sum "$cli" > "$out/harness.sha256"
sha256sum < "$pair/control" > "$out/control.sha256"
sha256sum < "$pair/candidate" > "$out/candidate.sha256"
sha256sum < "$third/candidate" > "$out/restage.sha256"
sha256sum "$(dirname "$0")"/{unit-permutation,restage}.patch > "$out/patches.sha256"
if [[ $study = reuse ]]; then
    sha256sum < "$fourth/candidate" > "$out/reuse.sha256"
    sha256sum "$(dirname "$0")"/reuse{,-tests}.patch >> "$out/patches.sha256"
fi
reverse=()
for arm in "${arms[@]}"; do reverse=("$arm" "${reverse[@]}"); done
i=0
for arm in "${arms[@]}" "${reverse[@]}" "${arms[@]}"; do
    case $arm in
        reuse) bin=$fourth/candidate-bin ;;
        restage) bin=$third/candidate-bin ;;
        *) bin=$pair/$arm-bin ;;
    esac
    [[ $bin = /* && -x $bin/blood ]]
    flags=(--retries 3)
    i=$((i + 1))
    if (( i > 2 * ${#arms[@]} )); then flags=(--retries 1 --query-profile); fi
    if [[ $study = reuse ]]; then
        printf "%s %s %s\n" "$i" "$arm" "$(cat /proc/loadavg)" >> "$out/load.txt"
    fi
    log="$out/$i-$arm.json"
    PATH="$bin:$PATH" "$cli" study run BW-002 --experiment repair-loop \
        --language blood --profile smoke --seed 42 --modules 96 --functions 4 \
        --test-groups 96 --enum-users "$users" --timeout 120 --warmup 0 \
        --iterations 1 "${flags[@]}" > "$log"
    id=$(jq -er .id "$log")
    printf '%s %s\n' "$arm" "$id" | tee -a "$out/order.txt"
    "$cli" results verify "$id"
done
