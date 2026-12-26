#!/usr/bin/env bash
# Compare the two evidence directories printed by check.sh.
set -euo pipefail
control=${1:?control evidence directory}
candidate=${2:?candidate evidence directory}
if cmp -s "$control/compiler.sha256" "$candidate/compiler.sha256"; then
    echo "Expected different compiler binaries" >&2
    exit 1
fi
for step in initial docs longer add clean-add repair reorder; do
    cmp "$control/$step.blood" "$candidate/$step.blood"
    jq -es '
        def observed: [.head,.bindings,.evaluated,.roots,.answers,.diagnostics,.ok,.rechecked];
        length == 2 and (.[0] | observed | all(. != null)) and
        ((.[0] | observed) == (.[1] | observed))
    ' "$control/$step.json" "$candidate/$step.json" >/dev/null
    echo "$step matched"
done
