{
  pkgs,
  lib,
  isLinux,
}:
{
  # `mir2llvm` writes text for just this LLVM, which has the version of rustc's own. `just llvm` and `just llvm-bench` use this shell.
  llvm =
    let
      llvm = pkgs.llvmPackages_23;
    in
    pkgs.mkShellNoCC {
      packages = [
        # Without the `cc` that would take the place of the other shell's.
        (pkgs.runCommand "llvm-tools" { } ''
          mkdir -p "$out/bin"
          ln -s ${llvm.clang}/bin/clang ${lib.getBin llvm.llvm}/bin/{dsymutil,opt,llc,llvm-ar,llvm-dlltool,llvm-dwarfdump,llvm-link,llvm-nm,llvm-objcopy,llvm-objdump,llvm-pdbutil,llvm-readobj,llvm-size,llvm-strip,llvm-symbolizer} "$out/bin"
          # They link for each target, and need nothing else of it.
          ln -s ${lib.getBin llvm.lld}/bin/{ld.lld,ld64.lld,lld-link} "$out/bin"
        '')
      ]
      ++ lib.optionals isLinux [ pkgs.perf ];
      # For another target than this host.
      MIR2LLVM_CLANG = "${lib.getBin llvm.clang-unwrapped}/bin/clang";
    };
}
