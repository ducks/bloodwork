#!/usr/bin/env bash
# Build two local research binaries. Never replace the packaged release.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
archive=${1:?supply the v0.0.23 source tarball}
dest=${2:?supply a new absolute output directory outside the checkout}
[[ $dest == /* && ! -e $dest ]]
digest=c60354962c04f70e8a442c07977edf244d5383e2d626469df023f9e4fc55b4f9
[[ $(sha256sum < "$archive") == "$digest  -" ]]
mkdir "$dest" "$dest/pin" "$dest/tmp"
tar xf "$archive" --strip-components=1 -C "$dest/pin"
cd "$dest/pin"
export BLOOD_CACHE_DIR="$dest/cache" TMPDIR="$dest/tmp"
export BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 BLOOD_CALLS=off
export BLOOD_DAEMON=0 BLOOD_JOBS=4 BLOOD_THREADS=4
unset BLOOD_DB
[[ $(blood --version) == "blood 0.0.23 "* ]]
blood build --dev blood.drive.main -o "$dest/control"
git apply "$here/constant.patch"
blood build --dev blood.drive.main -o "$dest/candidate"
bash "$here/stores.sh" "$dest"
