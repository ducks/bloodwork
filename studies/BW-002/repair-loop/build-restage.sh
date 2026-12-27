#!/usr/bin/env bash
# Build a comparison arm from the same upstream tree as build-pair.sh.
set -euo pipefail
repo=${1:?local Blood repository}
dest=${2:?fresh absolute directory outside the checkout}
pair=${3:?absolute development pair directory}
variant=${4:-restage}
[[ $variant = restage || $variant = ancestor || $variant = reuse ]]
base=1e9b6be604e488535a86fd21174e84b241bae628
[[ $dest = /* && ! -e $dest && ! -L $dest && $pair = /* && -x $pair/candidate-bin/blood ]]
probe=$(cd "$(dirname "$0")" && pwd)
mkdir "$dest"
mkdir "$dest"/{pin,tmp,candidate-bin}
git -C "$repo" archive "$base" | tar -x -C "$dest/pin"
export TMPDIR="$dest/tmp" BLOOD_CACHE_DIR="$dest/bootstrap"
export BLOOD_OFFLINE=1 BLOOD_TOOLCHAIN=local BLOOD_TOOLCHAIN_AUTO=0 BLOOD_DAEMON=0
export BLOOD_THREADS=4 BLOOD_JOBS=4 BLOOD_CALLS=off
unset BW_ANCESTOR BLOOD_DB BLOOD_QUERY_PROFILE BLOOD_TEST_PROFILE
cd "$dest/pin"
git apply "$probe/unit-permutation.patch"
git apply "$probe/restage.patch"
files=(compiler/drive/session/edit.blood compiler/drive/qv2/import.blood)
if [[ $variant != restage ]]; then
    git apply "$probe/$variant.patch"
    files+=(compiler/query/wave/engine.blood)
fi
blood check "${files[@]}"
if [[ $variant = reuse ]]; then
    git apply "$probe/reuse-tests.patch"
    blood test -k 'selected ancestor without workspace' compiler/query/cache/facts_tests.blood
fi
blood build --dev blood.drive.main -o "$dest/candidate"
cp "$pair/candidate-bin/blood" "$dest/candidate-bin/"
BLOOD_CC=$(command -v clang) BLOOD_STD_STORE=0 BLOOD_CACHE_DIR="$dest/cache" \
    "$dest/candidate" build --std-store "$dest/candidate-std"
"$dest/candidate-bin/blood" --version
blood test -k 'checkout_edit admits public unit variant permutations' compiler/drive/session/edit_tests.blood
blood test -k 'cold unfrozen blood test commits staged head' compiler/drive/qv2/staged_tests.blood
if [[ $variant != restage ]]; then
    blood test -k 'open_ancestor_cache matches facts' compiler/query/cache/facts_tests.blood
fi
