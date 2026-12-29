{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs =
    { self, nixpkgs }:
    let
      each =
        f:
        nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ] (
          system: f nixpkgs.legacyPackages.${system} self.packages.${system}
        );
    in
    {
      packages = each (
        p: _: {
          blood = p.callPackage ./nix/blood.nix { };
          wasmtime = p.callPackage ./nix/wasmtime.nix { };
          default = p.rustPlatform.buildRustPackage {
            pname = "bloodwork";
            version = "0.1.0";
            src = self;
            cargoLock.lockFile = ./Cargo.lock;
          };
        }
      );
      checks = each (
        p: a: {
          inherit (a) default;
          wasi = p.runCommand "blood-wasi-linker" { nativeBuildInputs = [ a.blood ]; } ''
            export HOME=$TMPDIR BLOOD_CACHE_DIR=$TMPDIR/cache
            # Blood searches versioned host linkers before an unversioned wasm-ld.
            mkdir bin probe
            ln -s ${p.coreutils}/bin/false bin/wasm-ld-18
            export PATH="$PWD/bin:$PATH"
            cp ${./experiments/009-webassembly}/*.blood probe/
            cd probe
            blood build --release --target wasm32-wasip1 -o sum.wasm
            test -s sum.wasm
            cp sum.wasm "$out"
          '';
          hello = p.runCommand "blood-smoke" { nativeBuildInputs = [ a.blood ]; } ''
            export HOME=$TMPDIR BLOOD_CACHE_DIR=$TMPDIR/cache
            blood new smoke
            cd smoke
            blood test
            blood run >$out
            grep 'hello from smoke' $out
          '';
        }
      );
      devShells = each (
        p: a: {
          default = p.mkShell {
            BLOOD_VERIFY = "${a.blood}/verify";
            packages = with p; [
              a.blood
              rustc
              cargo
              go
              zig
              rustfmt
              clippy
              clang
              llvm
              lld
              a.wasmtime
              gnumake
              git
              jq
              hyperfine
              shellcheck
              nixfmt
              gzip
              binutils
              (python3.withPackages (ps: [ ps.jsonschema ]))
            ];
          };
        }
      );
    };
}
