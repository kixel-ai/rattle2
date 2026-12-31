{
  pkgs,
  system,
  lib,
  isLinux,
  self,
  swole,
  nixpkgs,
}:

let
  llvm = pkgs.llvmPackages_23;
  llvmTools = pkgs.runCommand "llvm-tools" { } ''
    mkdir -p "$out/bin"
    ln -s ${llvm.clang}/bin/clang ${lib.getBin llvm.llvm}/bin/{dsymutil,opt,llc,llvm-ar,llvm-dlltool,llvm-dwarfdump,llvm-link,llvm-lto2,llvm-nm,llvm-objcopy,llvm-objdump,llvm-pdbutil,llvm-readobj,llvm-size,llvm-strip,llvm-symbolizer} "$out/bin"
    ln -s ${lib.getBin llvm.lld}/bin/{ld.lld,ld64.lld,lld-link,wasm-ld} "$out/bin"
  '';
in
{
  devShells =
    import ./nightly.nix { inherit pkgs; }
    // import ./bench.nix {
      inherit
        pkgs
        system
        lib
        isLinux
        swole
        ;
    }
    // import ./go.nix { inherit pkgs; }
    // import ./kotlin.nix { inherit pkgs; }
    // import ./llvm.nix { inherit pkgs lib isLinux; }
    // import ./packaging.nix { inherit pkgs lib isLinux; }
    // import ./tv.nix { inherit pkgs; }
    // import ./platforms.nix {
      inherit
        pkgs
        lib
        isLinux
        self
        system
        ;
    }
    // import ./android.nix {
      inherit
        pkgs
        nixpkgs
        self
        system
        ;
    }
    // import ./third-party.nix { inherit pkgs lib; };
  shell.packages =
    lib.optionals isLinux [
      pkgs.bubblewrap
      pkgs.zstd
    ]
    ++ lib.optionals (isLinux && pkgs.stdenv.hostPlatform.isAarch64) [
      pkgs.util-linux # linux32 probes for native AArch32.
    ]
    ++ lib.optionals (isLinux && pkgs.stdenv.hostPlatform.isx86_64) [
      # Only the two x86 ISA fallback tests need QEMU.
      (pkgs.runCommand "qemu-x86_64" { } ''
        mkdir -p "$out/bin"
        ln -s ${pkgs.qemu-user}/bin/qemu-x86_64 "$out/bin/qemu-x86_64"
      '')
    ]
    ++ lib.optionals (!isLinux) [
      pkgs.flock
      pkgs.gnutar
      pkgs.zstd
    ]
    ++ [
      llvmTools
      pkgs.nodejs_24
      pkgs.binaryen
      pkgs.cargo-semver-checks
      pkgs.bun
      (pkgs.runCommand "chromium-headless" { } ''
        mkdir -p "$out/bin"
        program=$(find ${pkgs.playwright-driver.components.chromium-headless-shell}/ -type f -perm -0100 -name '*headless*shell')
        test -x "$program"
        printf '#!%s\nexec "%s" "$@"\n' ${pkgs.runtimeShell} "$program" >"$out/bin/chromium-headless"
        chmod +x "$out/bin/chromium-headless"
      '')
      pkgs.python3
      pkgs.rsync
      pkgs.typescript
      pkgs.wasmtime
    ];
  # The cleared macOS bootstrap environment needs the library absent from the Nix SDK.
  shell.SNEK_ICONV_LIB = lib.optionalString (!isLinux) "${lib.getLib pkgs.libiconv}/lib";
  shell.MIR2LLVM_CLANG = "${lib.getBin llvm.clang-unwrapped}/bin/clang";
}
