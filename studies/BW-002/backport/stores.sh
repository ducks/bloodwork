#!/usr/bin/env bash
set -euo pipefail
dest=${1:?supply an absolute build directory}
cd "$dest/pin"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_CALLS=off BLOOD_OFFLINE=1
BLOOD_CC=$(command -v clang)
export BLOOD_CC BLOOD_DAEMON=0 TMPDIR="$dest/tmp"
unset BLOOD_DB
for arm in control candidate; do
    mkdir "$dest/$arm-bin"
    export BLOOD_CACHE_DIR="$dest/$arm-cache"
    BLOOD_STD_STORE=0 "$dest/$arm" build --std-store "$dest/$arm-std"
    cat > "$dest/$arm-bin/blood" <<'WRAP'
#!/usr/bin/env bash
set -eu
bin=$(cd "$(dirname "$0")" && pwd)
arm=${bin%-bin}
export BLOOD_STD_STORE="$arm-std"
BLOOD_CC=$(command -v clang)
export BLOOD_CC BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0
exec "$arm" "$@"
WRAP
    chmod +x "$dest/$arm-bin/blood"
    "$dest/$arm-bin/blood" --version
done
