{
  pkgs,
  system,
  lib,
  isLinux,
  swole,
}:
{
  # `just bench` and `just rs-bench` use this shell.
  bench = pkgs.mkShell {
    packages = [
      (pkgs.rust-bin.fromRustupToolchainFile ../../rust-toolchain.toml)
      swole.packages.${system}.default
      pkgs.python3
      pkgs.valgrind
      pkgs.wasmtime
    ]
    ++ lib.optionals isLinux [ pkgs.perf ];
    # For native/bench/ring.c.
    env = lib.optionalAttrs isLinux {
      LIBURING_INCLUDE = "${pkgs.liburing.dev}/include";
      LIBURING_LIB = "${pkgs.liburing}/lib";
    };
  };
}
