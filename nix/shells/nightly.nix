{ pkgs }:
{
  # Miri checks a translation for undefined behavior and leaks. `just miri` uses this shell.
  nightly = pkgs.mkShell {
    packages = [
      pkgs.cargo-nextest
      (pkgs.rust-bin.nightly."2026-11-22".minimal.override {
        extensions = [
          "miri"
          "rust-src"
        ];
      })
    ];
  };
}
