{
  description = "rattle2: experiments that compile Rattle's MIR to other languages";

  # Kixel Quest's binary cache.
  nixConfig = {
    extra-substituters = [ "https://nix.kixel.quest" ];
    extra-trusted-public-keys = [ "nix.kixel.quest-2:VxG5pPqlpBKsAoH+pudaBvTehL5DRBbkMtblKZnK8qY=" ];
  };

  inputs = {
    # quest's nixpkgs, so every repository's dev shell gets the same C compiler and mbx shares builds across them.
    nixpkgs.follows = "quest/nixpkgs";
    quest.url = "github:kixel-ai/quest";
    # The last commit whose generated crates build with a published rust2-std.
    rust2 = {
      url = "github:kixel-ai/rust2/23b1338a7c8dbd3648b9ee6bea9a92f4d5d10273";
      inputs.quest.follows = "quest";
      inputs.flake-utils.follows = "quest/flake-utils";
      inputs.rust-overlay.follows = "quest/rust-overlay";
      inputs.swole.follows = "swole";
    };
    # The release of the `swole` that root Cargo.toml has, which has to match. Its Valgrind assertion follows quest/nixpkgs.
    swole = {
      url = "github:kixel-ai/swole/59ad9a247c05bc5c10a766123898c0309d977a58";
      inputs.quest.follows = "quest";
      inputs.flake-utils.follows = "quest/flake-utils";
      inputs.rust-overlay.follows = "quest/rust-overlay";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      quest,
      rust2,
      swole,
    }:
    quest.lib.mkFlake {
      inherit self nixpkgs;
      # Only rust-toolchain.toml's components.
      rust.extensions = [ ];
      # What `just fix` formats, and `just ci` wants formatted.
      fmt = {
        programs.taplo.enable = true;
        settings.formatter.shfmt.includes = [ ".githooks/*" ];
        settings.formatter.rustfmt = {
          # The Rattle that we keep in the style of rustfmt, as Rust shares it by `#[path]`. All other Rattle stays as it is, also
          # where Rust shares it.
          includes = [
            "rattle/moq_auth/src/cases.rt"
            "rattle/moq_auth/src/leases.rt"
            "rattle/moq_mux_core/src/cases.rt"
          ];
          # Copies of kodecs' own, to compare with it.
          excludes = [
            "generated/comb/tests/kodecs/comb.rs"
            "generated/h264_transform/benches/kodecs/kernels.rs"
            "generated/h264_transform/tests/kodecs/mod.rs"
          ];
        };
      };
      perSystem =
        { pkgs, system, ... }:
        let
          inherit (pkgs) lib;
          # Rattle and its sandbox run only on Linux, and `just ci` uses them only on x86-64.
          inherit (pkgs.stdenv.hostPlatform) isLinux;
        in
        {
          packages = {
            # `snek` for any repository, which on x86-64 Linux comes with the /usr that Rattle runs on.
            snek = pkgs.callPackage ./snek/package.nix {
              version = self.shortRev or self.dirtyShortRev or "unknown";
              rattle-root = if system == "x86_64-linux" then self.packages.${system}.rattle-root else null;
            };
            # What `snek-ffi/python/test.sh` tests an extension with, apart from the dev shell, so that no change to them builds that
            # anew: the oldest CPython that `abi3` is for, the newest, the one without a GIL, and what checks a stub.
            pythons = pkgs.linkFarm "pythons" {
              oldest = pkgs.python311;
              newest = pkgs.python315;
              free-threaded = pkgs.python315FreeThreading;
              typed = pkgs.python3.withPackages (it: [ it.mypy ]);
            };
          }
          // lib.optionalAttrs isLinux {
            # The /usr that Rattle's sandboxes show, as Rattle expects an ordinary Linux. The key of each proof has its path, so it
            # has only what steps run, and nothing whose own build takes `curl`, `git` or Cargo: an update of those would make
            # every proof stale. That rules out `buildFHSEnv`, whose builder is in Rust, and which adds `shadow`, and the
            # full `util-linux`. `snek` has this flake in it, to have Nix build that.
            rattle-root =
              let
                usr = pkgs.buildEnv {
                  name = "rattle-usr";
                  paths = with pkgs; [
                    bash
                    coreutils
                    diffutils
                    findutils
                    gawk
                    gcc
                    glibc.bin
                    glibc.out
                    gnugrep
                    gnused
                    gnutar
                    gzip
                    python3
                    stdenv.cc.cc.lib
                    util-linuxMinimal
                    util-linuxMinimal.lib
                    which
                    zlib
                  ];
                  pathsToLink = [
                    "/bin"
                    "/include"
                    "/lib"
                    "/libexec"
                  ];
                };
              in
              pkgs.runCommandLocal "rattle-root" { } ''
                mkdir -p "$out/usr"
                ln -s ${usr}/{bin,include,lib,libexec} "$out/usr"
                ln -s lib "$out/usr/lib64"
              '';
            # What `rattle/sandbox.sh --build` shows instead, with what it takes to download Rattle's dependencies and build it.
            rattle-bootstrap-root =
              (pkgs.buildFHSEnv {
                name = "rattle";
                targetPkgs =
                  pkgs: with pkgs; [
                    bash
                    cacert
                    coreutils
                    curl
                    diffutils
                    file
                    findutils
                    gawk
                    gcc
                    git
                    gnugrep
                    gnused
                    gnutar
                    gzip
                    patch
                    python3
                    rustup
                    stdenv.cc.cc.lib
                    unzip
                    util-linux
                    which
                    xz
                    zip
                    zlib
                  ];
              }).fhsenv;
          };
          # Miri checks a translation for undefined behavior and leaks. `just miri` uses this shell.
          devShells.nightly = pkgs.mkShell {
            packages = [
              pkgs.cargo-nextest
              (pkgs.rust-bin.nightly."2026-11-22".minimal.override {
                extensions = [
                  "miri"
                  "rust-src"
                ];
              })
            ];
          };
          # `just bench` and `just rs-bench` use this shell.
          devShells.bench = pkgs.mkShell {
            packages = [
              (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
              swole.packages.${system}.default
              pkgs.python3
              pkgs.valgrind
              pkgs.wasmtime
            ]
            ++ lib.optionals isLinux [ pkgs.perf ];
            # For native/bench/ring.c.
            env = lib.optionalAttrs isLinux {
              LIBURING_INCLUDE = "${pkgs.liburing.dev}/include";
              LIBURING_LIB = "${pkgs.liburing}/lib";
            };
          };
          # What `snek ffi --lang go` writes is tested in this shell.
          devShells.go = pkgs.mkShell { packages = [ pkgs.go ]; };
          devShells.swift = pkgs.mkShell { packages = [ pkgs.swift ]; };
          # `mir2llvm` writes text for just this LLVM, which has the version of rustc's own. `just llvm` and `just llvm-bench` use this shell.
          devShells.llvm =
            let
              llvm = pkgs.llvmPackages_23;
            in
            pkgs.mkShellNoCC {
              packages = [
                # Without the `cc` that would take the place of the other shell's.
                (pkgs.runCommand "llvm-tools" { } ''
                  mkdir -p "$out/bin"
                  ln -s ${llvm.clang}/bin/clang ${lib.getBin llvm.llvm}/bin/{dsymutil,opt,llc,llvm-ar,llvm-dlltool,llvm-dwarfdump,llvm-link,llvm-nm,llvm-objcopy,llvm-objdump,llvm-pdbutil,llvm-readobj,llvm-size,llvm-strip,llvm-symbolizer} "$out/bin"
                  # They link for each target, and need nothing else of it.
                  ln -s ${lib.getBin llvm.lld}/bin/{ld.lld,ld64.lld,lld-link} "$out/bin"
                '')
              ]
              ++ lib.optionals isLinux [ pkgs.perf ];
              # For another target than this host.
              MIR2LLVM_CLANG = "${lib.getBin llvm.clang-unwrapped}/bin/clang";
            };
          # The two solvers that `mir2llvm-tv` races against each other. `just ci` checks `mir2llvm`'s text in this shell.
          devShells.tv = pkgs.mkShellNoCC {
            packages = [
              pkgs.bitwuzla
              pkgs.z3
            ];
          };
          # Also with Android's own loader and C library, which run on any Linux, so that `just platforms` needs neither its SDK nor an
          # emulator. AOSP publishes them as each device has them, under the licences of BSD and Apache.
          devShells.platforms = self.devShells.${system}.llvm.overrideAttrs {
            MIR2LLVM_ANDROID =
              let
                apex =
                  arch: hash:
                  pkgs.fetchurl {
                    name = "com.android.runtime-${arch}.apex";
                    url = "https://android.googlesource.com/platform/prebuilts/runtime/+/070571b455076f77a01c7b07154a15e545d2b428/mainline/runtime/apex/com.android.runtime-${arch}.apex?format=TEXT";
                    postFetch = ''
                      base64 -d "$out" >"$TMPDIR/apex"
                      mv "$TMPDIR/apex" "$out"
                    '';
                    inherit hash;
                  };
              in
              pkgs.runCommand "android-runtime"
                {
                  nativeBuildInputs = [
                    pkgs.e2fsprogs
                    pkgs.unzip
                  ];
                  arm64 = apex "arm64" "sha256-g78NziSXKNrkgUm4DSi0gRXFStrZWjUhINWKasZp0fw=";
                  x86_64 = apex "x86_64" "sha256-Eckb4eHx/hmveQoMOm+dtujjbQq3TkA6q7O4G74xvdk=";
                }
                ''
                  for arch in arm64 x86_64; do
                    unzip -q "''${!arch}" apex_payload.img
                    mkdir -p "$out/$arch"
                    for file in bin/linker64 lib64/ld-android.so lib64/bionic/{libc,libdl,libdl_android,libm}.so; do
                      debugfs 2>/dev/null -R "dump /$file $out/$arch/''${file##*/}" apex_payload.img
                      test -s "$out/$arch/''${file##*/}"
                    done
                    chmod +x "$out/$arch/linker64"
                    rm apex_payload.img
                  done
                '';
          };
          # Android's emulator with a system whose pages have 16 KiB, for `just android`. It is the one shell with
          # something of Android's SDK, several GB of it, and whoever opens it accepts that SDK's licence.
          devShells.android =
            let
              own = import nixpkgs {
                inherit system;
                config = {
                  allowUnfree = true;
                  android_sdk.accept_license = true;
                };
              };
              sdk =
                (own.androidenv.composeAndroidPackages {
                  platformVersions = [ "36" ];
                  abiVersions = [ (if pkgs.stdenv.hostPlatform.isAarch64 then "arm64-v8a" else "x86_64") ];
                  systemImageTypes = [ "google_apis_ps16k" ];
                  includeEmulator = true;
                  includeSystemImages = true;
                }).androidsdk;
            in
            self.devShells.${system}.platforms.overrideAttrs {
              ANDROID_HOME = "${sdk}/libexec/android-sdk";
            };
          # What the third-party programs' own tests need: `just third-party-tests` uses this shell. They ask for exactly
          # this OpenSSL, and some stop at any other before they check much.
          devShells.third-party =
            let
              openssl = pkgs.openssl_3_5.overrideAttrs {
                version = "3.5.5";
                src = pkgs.fetchurl {
                  url = "https://github.com/openssl/openssl/releases/download/openssl-3.5.5/openssl-3.5.5.tar.gz";
                  hash = "sha256-soyRUyqLZaH5g7TCi3SIF05KAQCOKc6Oab14nyi8Kok=";
                };
              };
            in
            pkgs.mkShell {
              packages = [
                openssl
                (pkgs.python3.withPackages (it: [ it.cryptography ]))
              ];
              OPENSSL_LIB = "${lib.getLib openssl}/lib";
            };
          shell.packages =
            lib.optionals isLinux [
              pkgs.bubblewrap
              pkgs.qemu-user
              pkgs.zstd
            ]
            # Linux has it in util-linux.
            ++ lib.optionals (!isLinux) [ pkgs.flock ]
            ++ [
              # Runs and checks the TypeScript that rust2 writes.
              pkgs.nodejs_24
              # snek js uses the wasm-opt pinned by flake.lock.
              pkgs.binaryen
              # Runs WebAssembly GC tests and bundles benchmark inputs.
              pkgs.bun
              (pkgs.runCommand "chromium-headless" { } ''
                mkdir -p "$out/bin"
                program=$(find ${pkgs.playwright-driver.components.chromium-headless-shell}/ -type f -perm -0100 -name '*headless*shell')
                test -x "$program"
                # On a Mac it looks for its files beside the name that it was started by, so a link won't do.
                printf '#!%s\nexec "%s" "$@"\n' ${pkgs.runtimeShell} "$program" >"$out/bin/chromium-headless"
                chmod +x "$out/bin/chromium-headless"
              '')
              pkgs.python3
              pkgs.rsync
              pkgs.typescript
              pkgs.wasmtime
              rust2.packages.${system}.ffi
            ];
        };
    };
}
