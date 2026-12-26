#!/usr/bin/env bash
# Run under a selected Blood toolchain, outside its source checkout.
set -euo pipefail
root=$(mktemp -d "${TMPDIR:-/tmp}/bw-const.XXXXXXXX")
echo "Regression logs: $root"
mkdir "$root/project"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_CALLS=off BLOOD_DAEMON=0
export BLOOD_CACHE_DIR="$root/cache"
unset BLOOD_DB
cd "$root/project"
blood --version
echo 'Package { name: "probe", entry: "probe.main" }' > package.blood
cat > main.blood <<'SRC'
namespace probe
fn read() -> u64 { probe.data.VALUE }
pub fn main() needs { std.sys.Stdio } fails { std.sys.IoError } {
    std.sys.Stdio.write_out(std.json.encode(read()))?
}
test "nonzero" { assert read() > 0 }
SRC
write_constant() {
    printf 'namespace probe.data\n/// Revision %s\npub const VALUE: %s = %s\n' "$1" "$2" "$3" > data.blood
}
check_revision() {
    BLOOD_QUERY_PROFILE=1 blood --json check > "$root/$1.json" 2> "$root/$1.log"
    jq -e '.ok == true' "$root/$1.json" >/dev/null
    grep '^admit verb=check' "$root/$1.log"
    blood build --dev -o app
    test "$(./app)" = "$2"
}
write_constant A u64 7
check_revision initial 7
write_constant B u64 7
check_revision docs 7
if [[ -n ${EXPECT_ROUTE:-} ]]; then
    grep -Fx "admit verb=check path=$EXPECT_ROUTE edits=1" "$root/docs.log"
fi
blood show probe.data.VALUE --docs > "$root/docs.txt"
grep -Fx "Revision B" "$root/docs.txt"
write_constant B u64 9
check_revision value 9
write_constant B bool true
if blood --json check > "$root/broken.json" 2> "$root/broken.log"; then
    echo "Stale success after incompatible change" >&2
    exit 1
fi
jq -e '.ok == false and any(.diagnostics[]; contains("type_mismatch") and contains("probe.read"))' "$root/broken.json" >/dev/null
write_constant C u64 11
check_revision repaired 11
blood test
