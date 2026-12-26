{
  stdenv,
  fetchurl,
  autoPatchelfHook,
  lib,
}:
let
  assets = {
    x86_64-linux = [
      "x86_64-linux"
      "f2887b12e6a53dd5c2b6649b99e39a4cbf242ee50f246e9cbd31baa32e80a835"
    ];
    aarch64-linux = [
      "aarch64-linux"
      "22f4ce82a6b31df2f9f62e27bb1f6ae08e88c4fc4455eb831306018945f701da"
    ];
    aarch64-darwin = [
      "aarch64-macos"
      "348617b17c3360b72c93d613b1fb1ee03034fcf8a7d9fb6dea0732723db6a569"
    ];
  };
  asset = assets.${stdenv.hostPlatform.system};
in
stdenv.mkDerivation rec {
  pname = "wasmtime";
  version = "36.0.23";
  src = fetchurl {
    url = "https://github.com/bytecodealliance/wasmtime/releases/download/v${version}/wasmtime-v${version}-${builtins.head asset}.tar.xz";
    sha256 = builtins.elemAt asset 1;
  };
  nativeBuildInputs = lib.optional stdenv.hostPlatform.isLinux autoPatchelfHook;
  buildInputs = [ stdenv.cc.cc.lib ];
  installPhase = "install -Dm755 wasmtime $out/bin/wasmtime";
}
