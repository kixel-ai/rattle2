{
  pkgs,
  nixpkgs,
  self,
  system,
}:
let
  # Android's SDK with a system whose pages have 16 KiB. Whoever opens one of these shells accepts that SDK's licence.
  sdk =
    more:
    let
      own = import nixpkgs {
        inherit system;
        config = {
          allowUnfree = true;
          android_sdk.accept_license = true;
        };
      };
      made = own.androidenv.composeAndroidPackages (
        {
          platformVersions = [ "36" ];
          abiVersions = [ (if pkgs.stdenv.hostPlatform.isAarch64 then "arm64-v8a" else "x86_64") ];
          systemImageTypes = [ "google_apis_ps16k" ];
          includeEmulator = true;
          includeSystemImages = true;
        }
        // more
      );
    in
    "${made.androidsdk}/libexec/android-sdk";
in
{
  # Android's emulator, for `just android`, several GB of it.
  android = self.devShells.${system}.platforms.overrideAttrs {
    ANDROID_HOME = sdk { };
  };
}
