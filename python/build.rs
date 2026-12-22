fn main() {
    println!("cargo::rerun-if-changed=src/spike.c");
    let mut build = cc::Build::new();
    // glibc warns about a build with no optimizations.
    build
        .file("src/spike.c")
        .opt_level(2)
        .warnings_into_errors(true);
    build.compile("rattle2_spike_c");
}
