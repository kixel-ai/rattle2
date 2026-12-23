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
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      quest,
      rust2,
    }:
    quest.lib.mkFlake {
      inherit self nixpkgs;
      # Only rust-toolchain.toml's components.
      rust.extensions = [ ];
      perSystem =
        { pkgs, system, ... }:
        let
          inherit (pkgs) lib;
          # Rattle and its sandbox run only on Linux. `just ci` needs neither.
          inherit (pkgs.stdenv.hostPlatform) isLinux;
        in
        {
          # The /usr that rattle/sandbox.sh shows to Rattle, which expects an ordinary Linux.
          packages = lib.optionalAttrs isLinux {
            rattle-root =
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
                # Bazelisk's package has a sha256sum of its own, which would hide coreutils'.
                extraBuildCommands = "ln -s ${pkgs.bazelisk}/bin/bazelisk $out/usr/bin/bazel";
              }).fhsenv;
          };
          # Miri checks a translation for undefined behavior and leaks. `just miri` uses this shell.
          devShells.nightly = pkgs.mkShell {
            packages = [
              (pkgs.rust-bin.nightly."2026-11-22".minimal.override {
                extensions = [
                  "miri"
                  "rust-src"
                ];
              })
            ];
          };
          shell.packages = lib.optionals isLinux [ pkgs.bubblewrap ] ++ [
            pkgs.python3
            pkgs.wasmtime
            rust2.packages.${system}.ffi
          ];
        };
    };
}
