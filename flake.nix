{
  description = "snek: experiments that compile Rattle's MIR to other languages";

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
      fmt = import ./nix/fmt.nix;
      perSystem =
        { pkgs, system, ... }:
        let
          inherit (pkgs) lib;
          # Rattle and its sandbox run only on Linux.
          inherit (pkgs.stdenv.hostPlatform) isLinux;
        in
        {
          packages = {
            snek = pkgs.callPackage ./snek/package.nix {
              version = self.shortRev or self.dirtyShortRev or "unknown";
            };
            pythons = import ./nix/pythons.nix { inherit pkgs; };
            # Which no shell has, as only `just snek-ffi-javascript` runs it.
            inherit (pkgs) deno;
          }
          # Named here so that Nix reads the file only to build one of them, and no shell depends on it.
          // lib.optionalAttrs isLinux {
            # Which only `just snek-ffi-python-tsan` runs.
            python-tsan = import ./nix/python-tsan.nix { inherit pkgs; };
            inherit (import ./nix/rattle-root.nix { inherit pkgs; }) rattle-root rattle-bootstrap-root;
          };
        }
        // import ./nix/shells/default.nix {
          inherit
            pkgs
            system
            lib
            isLinux
            self
            swole
            nixpkgs
            rust2
            ;
        };
    };
}
