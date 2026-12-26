#!/usr/bin/env bash
# Provision a fresh scratch directory from a local checkout of anomalyco/blood.
set -euo pipefail
repo=${1:?local Blood repository containing the pinned upstream commit}
pair=${2:?new absolute path outside the repository}
mode=${3:-release}
base=1e9b6be604e488535a86fd21174e84b241bae628
[[ $pair = /* && ! -e $pair && ! -L $pair ]]
flags=()
case $mode in
    release) ;;
    dev) flags+=(--dev) ;;
    *) echo "select dev or release" >&2; exit 2 ;;
esac
git -C "$repo" cat-file -e "$base^{commit}"
probe=$(cd "$(dirname "$0")" && pwd)
mkdir "$pair"
mkdir "$pair"/{tmp,pin}
git -C "$repo" archive "$base" | tar -x -C "$pair/pin"
export TMPDIR="$pair/tmp" BLOOD_CACHE_DIR="$pair/bootstrap-cache"
export BLOOD_OFFLINE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_DAEMON=0
export BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_CALLS=off
unset BLOOD_DB BLOOD_QUERY_PROFILE
printf '%s\n' "$base" "$mode" > "$pair/revision.txt"
blood --version >> "$pair/revision.txt"
sha256sum < "$probe/unit-permutation.patch" >> "$pair/revision.txt"
(
    cd "$pair/pin"
    blood build "${flags[@]}" blood.drive.main -o "$pair/control"
    git apply --check "$probe/unit-permutation.patch"
    git apply "$probe/unit-permutation.patch"
    blood check compiler/drive/session/edit.blood compiler/drive/session/edit_tests.blood
    blood build "${flags[@]}" blood.drive.main -o "$pair/candidate"
    blood test -k "checkout_edit admits public unit variant permutations" compiler/drive/session/edit_tests.blood
)
bash "$probe/../backport/stores.sh" "$pair"
