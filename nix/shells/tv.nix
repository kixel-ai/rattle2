{ pkgs }:
{
  # The two solvers that `mir2llvm-tv` races against each other. `just ci` checks `mir2llvm`'s text in this shell.
  tv = pkgs.mkShellNoCC {
    packages = [
      pkgs.bitwuzla
      pkgs.z3
    ];
  };
}
