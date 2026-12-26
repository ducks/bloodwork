#!/usr/bin/env bash
set -euo pipefail
cargo fetch --locked
if [[ -n ${BLOOD_VERIFY:-} ]] && command -v blood >/dev/null; then
    BLOOD_TOOLCHAIN=local blood --version
    exit
fi
if [[ -e .tools ]]; then
    [[ -x .tools/blood && -d .tools/verify && -x .tools/wasmtime ]] || { echo "Incomplete .tools installation" >&2; exit 1; }
    BLOOD_TOOLCHAIN=local .tools/blood --version
    exit
fi
[[ $(uname -sm) == "Linux x86_64" ]] || { echo "Use the Nix shell on this platform" >&2; exit 1; }
tmp=$(mktemp -d ./.setup.XXXXXXXX)
trap 'rm -rf "$tmp"' EXIT
fetch() {
    curl --fail --location --retry 2 --output "$tmp/archive" "$1"
    echo "$2  $tmp/archive" | sha256sum -c -
}
mkdir "$tmp/tools"
fetch https://github.com/anomalyco/blood/releases/download/v0.0.23/blood-0.0.23-linux-x86_64.tar.gz 22bc7b4896607dfc0d69dab91db54416b94367b81646e77d12054f682866ec9a
tar xzf "$tmp/archive" -C "$tmp/tools"
rev=f3fc22cb0beab5bef698feaf274a7d472deb61af
fetch "https://codeload.github.com/anomalyco/blood/tar.gz/$rev" c60354962c04f70e8a442c07977edf244d5383e2d626469df023f9e4fc55b4f9
tar xzf "$tmp/archive" -C "$tmp/tools" --strip-components=2 "blood-$rev/pkg/verify"
fetch https://github.com/bytecodealliance/wasmtime/releases/download/v36.0.23/wasmtime-v36.0.23-x86_64-linux.tar.xz f2887b12e6a53dd5c2b6649b99e39a4cbf242ee50f246e9cbd31baa32e80a835
tar xJf "$tmp/archive" -C "$tmp/tools" --strip-components=1 wasmtime-v36.0.23-x86_64-linux/wasmtime
BLOOD_TOOLCHAIN=local "$tmp/tools/blood" --version
mv "$tmp/tools" .tools
