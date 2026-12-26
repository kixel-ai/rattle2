{
  pkgs,
  system,
  lib,
  isLinux,
  self,
  swole,
  nixpkgs,
  rust2,
}:
{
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
}
