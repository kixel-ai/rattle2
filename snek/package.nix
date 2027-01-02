# Bundle the pinned runner sources and the tools used by standalone snek.
{
  lib,
  makeRustPlatform,
  makeBinaryWrapper,
  pkg-config,
  zstd,
  rust-bin,
  binaryen,
  llvmPackages_23,
  curl,
  git,
  gnutar,
  gzip,
  python3,
  version,
  withLlvm ? true,
}:
let
  toolchain = (lib.importTOML ../rust-toolchain.toml).toolchain.channel;
  runtimeTools = lib.makeBinPath [
    curl
    git
    gnutar
    (if withLlvm then python3 else gzip)
  ];
  rust = rust-bin.stable.${toolchain}.minimal;
in
(makeRustPlatform {
  cargo = rust;
  rustc = rust;
}).buildRustPackage
  {
    pname = if withLlvm then "snek" else "snek-rs";
    inherit version;
    # Cargo reads the manifest of every member of the workspace, and wants the sources that it names.
    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [
        (lib.fileset.fileFilter (it: it.hasExt "rs" || it.name == "Cargo.toml") ../.)
        ../Cargo.lock
        ../mir2llvm
        ../mir2rs
        # Its hash is in `snek`, once there.
        (lib.fileset.maybeMissing ../mir2rs-rt)
        ../rattle-ir
        ../rattle-lower
        ../rattle/corpus/join
        ../rattle/cpython
        ../rattle/cpython_glue
        ../rattle/cpython_raw
        ../rattle/cpython_values
        ../rattle/ffi_free
        ../rattle/ffi_parked
        ../rattle/ffi_runtime
        ../rattle/history
        ../rattle/jni_raw
        ../rattle/interpret
        ../rattle/lines
        ../rattle/mirtext
        ../rattle/napi_raw
        ../rattle/napi_values
        ../rattle/hosted/pack.py
        ../rattle/hosted/compiler.py
        ../rattle/hosted/make.py
        ../rattle/hosted/src
        ../rattle/interpret.sh
        ../rattle/steps.py
        ../rattle/record
        ../rattle/sha256
        ../rattle/snek_key
        ../rattle/snek_ledger
        ../rattle/snek_plan
        ../rattle/snek_builds
        ../rattle/snek_schedule
        ../rattle/snek_standing
        ../rattle/snek_runner

        ../snek
        ../snek-ffi
        ../snek-release
        ../snek-ts
        ../snek.toml
      ];
    };
    cargoLock.lockFile = ../Cargo.lock;
    cargoBuildFlags = [
      "-p"
      "snek"
    ]
    ++ lib.optionals (!withLlvm) [
      "--no-default-features"
      "--features"
      "rs"
    ];
    env.SNEK_VERSION = version;
    # `just ci` tests it.
    doCheck = false;
    nativeBuildInputs = [
      makeBinaryWrapper
      pkg-config
    ];
    # Where nixpkgs has `zstd-sys` look.
    buildInputs = [ zstd ];
    # Pin just the LLVM and Binaryen commands. Keep the user's cc, ld and ar.
    postInstall =
      if withLlvm then
        ''
          tools="$out/libexec/snek-tools"
          mkdir -p "$tools"
          ln -s ${llvmPackages_23.clang}/bin/clang ${lib.getBin llvmPackages_23.llvm}/bin/{dsymutil,opt,llc,llvm-ar,llvm-dlltool,llvm-link,llvm-lto2,llvm-nm,llvm-objcopy,llvm-readobj,llvm-strip} "$tools"
          ln -s ${lib.getBin llvmPackages_23.lld}/bin/{ld.lld,ld64.lld,lld-link,wasm-ld} ${lib.getBin binaryen}/bin/wasm-opt "$tools"
          for tool in "$tools"/*; do
            [ -x "$tool" ] || { echo "error: no $(readlink "$tool")" >&2 && exit 1; }
          done
          wrapProgram "$out/bin/snek" \
            --set MIR2LLVM_CLANG ${lib.getBin llvmPackages_23.clang-unwrapped}/bin/clang \
            --prefix PATH : "$tools" \
            --suffix PATH : ${runtimeTools}
        ''
      else
        ''
          wrapProgram "$out/bin/snek" --suffix PATH : ${runtimeTools}
        '';
    meta = {
      description = "Checks and proves crates of Rattle, and translates what is proven";
      homepage = "https://github.com/kixel-ai/snek";
      license = with lib.licenses; [
        mit
        asl20
      ];
      mainProgram = "snek";
      platforms = lib.platforms.unix;
    };
  }
