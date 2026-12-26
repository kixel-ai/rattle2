{
  programs.taplo.enable = true;
  settings.formatter.shfmt.includes = [ ".githooks/*" ];
  settings.formatter.rustfmt = {
    # The Rattle that we keep in the style of rustfmt, as Rust shares it by `#[path]`. All other Rattle stays as it is, also
    # where Rust shares it.
    includes = [
      "rattle/moq_auth/src/cases.rt"
      "rattle/moq_auth/src/leases.rt"
      "rattle/moq_mux_core/src/cases.rt"
    ];
    # Copies of kodecs' own, to compare with it.
    excludes = [
      "generated/comb/tests/kodecs/comb.rs"
      "generated/h264_transform/benches/kodecs/kernels.rs"
      "generated/h264_transform/tests/kodecs/mod.rs"
    ];
  };
}
