# Keep this root limited to the runtime libraries seen by the sandbox. Do not add curl, git or Cargo here.
{
  pkgs,
  lib,
  isLinux,
}:
lib.optionalAttrs isLinux {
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
}
