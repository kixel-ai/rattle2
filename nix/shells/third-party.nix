{ pkgs, lib }:
{
  # What the third-party programs' own tests need: `just third-party-tests` uses this shell. They ask for exactly
  # this OpenSSL, and some stop at any other before they check much.
  third-party =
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
}
