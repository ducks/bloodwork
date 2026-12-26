#!/usr/bin/env bash
# Replay an existing validated run and mutate only copies of the observations.
set -euo pipefail
verify=$(dirname "$0")/verify.py
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
for step in initial noop docs reverse repeat restore fresh-reverse; do
    mkdir "$work/$step"
    cp "$1/$step"/{*.exit,*.json,*.log,stdout,sources.sha256} "$work/$step/"
done
python3 "$verify" "$work" >/dev/null
reject() {
    if python3 "$verify" "$work" > /dev/null 2>"$work/error"; then
        echo "incorrectly accepted $1" >&2
        exit 1
    fi
    grep -q 'ValueError: ' "$work/error"
}
echo red > "$work/reverse/stdout"
reject stale-output
cp "$1/reverse/stdout" "$work/reverse/"
jq '.choices[].observation.detail = "wrong assertion"' "$1/reverse/test.json" > "$work/reverse/test.json"
reject wrong-failure
cp "$1/reverse/test.json" "$work/reverse/"
echo 124 > "$work/reverse/test.exit"
reject timeout
