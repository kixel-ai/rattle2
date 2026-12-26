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
    // import ./llvm.nix { inherit pkgs lib isLinux; }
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
      pkgs.qemu-user
      pkgs.zstd
    ]
    ++ lib.optionals (!isLinux) [ pkgs.flock ]
    ++ [
      pkgs.nodejs_24
      pkgs.binaryen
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
      rust2.packages.${system}.ffi
    ];
}
