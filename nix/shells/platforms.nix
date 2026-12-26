{
  pkgs,
  lib,
  isLinux,
  self,
  system,
}:
{
  # Also with Android's own loader and C library, which run on any Linux, so that `just platforms` needs neither its SDK nor an
  # emulator. AOSP publishes them as each device has them, under the licences of BSD and Apache.
  platforms = self.devShells.${system}.llvm.overrideAttrs {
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
}
