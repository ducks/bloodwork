#!/usr/bin/env bash
# Keep test, check and build histories independent. No priming across verbs.
set -euo pipefail
verifier=$(realpath "$(dirname "$0")/verify.py")
compiler=${1:-$(command -v blood)}
[[ $compiler = /* && -x $compiler ]]
out=$(mktemp -d "${BW_LAB:-/tmp}/reorder.XXXXXXXX")
echo "$out"
mkdir "$out/src"
cp "$(dirname "$0")"/*.blood "$out/src/"
cd "$out/src"
export BLOOD_OFFLINE=1 BLOOD_DAEMON=0 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
export BLOOD_CALLS=off BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_QUERY_PROFILE=1
unset BLOOD_DB
"$compiler" --version > "$out/version.txt"
capture() {
    local verb=$1 code=0
    shift
    BLOOD_CACHE_DIR="$out/$history-$verb" timeout 90 "$compiler" "$@" \
        > "$dir/$verb.json" 2> "$dir/$verb.log" || code=$?
    echo "$code" > "$dir/$verb.exit"
    echo "$step $verb $code"
}
for step in initial noop docs reverse repeat restore fresh-reverse; do
    history=warm
    dir="$out/$step"
    mkdir "$dir"
    case "$step" in
        docs) sed -i 's/Palette A/Palette B/' color.blood ;;
        reverse|fresh-reverse) sed -i 's/Red(u64), Blue(u64)/Blue(u64), Red(u64)/' color.blood ;;
        restore) cp "$out/docs/color.blood" color.blood ;;
    esac
    if [[ $step = fresh-reverse ]]; then history=fresh; fi
    cp color.blood "$dir/"
    sha256sum ./*.blood > "$dir/sources.sha256"
    capture test --json test
    capture check --json check
    capture build --json build --dev -o "$dir/app"
    if [[ $(<"$dir/build.exit") = 0 ]]; then
        code=0
        timeout 10 "$dir/app" > "$dir/stdout" 2> "$dir/stderr" || code=$?
        echo "$code" > "$dir/run.exit"
    fi
done
python3 "$verifier" "$out" > "$out/summary.json"
jq -r '.[] | [.step,.paths.check.path,.rechecked,.executed,.cached,.failed,.output] | @tsv' "$out/summary.json"
