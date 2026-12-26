{
  pkgs,
  nixpkgs,
  self,
  system,
}:
{
  # Android's emulator with a system whose pages have 16 KiB, for `just android`. It is the one shell with
  # something of Android's SDK, several GB of it, and whoever opens it accepts that SDK's licence.
  android =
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
}
