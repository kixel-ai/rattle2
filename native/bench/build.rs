//! Compiles the ring, which only the benchmarks use. liburing comes with `nix develop .#bench`.

fn main() {
    println!("cargo::rerun-if-changed=ring.c");
    println!("cargo::rerun-if-changed=../src/udp.c");
    // The image has no ring, so its build has neither of these.
    let [Some(include), Some(lib)] = ["LIBURING_INCLUDE", "LIBURING_LIB"].map(|name| {
        println!("cargo::rerun-if-env-changed={name}");
        std::env::var(name).ok().filter(|it| !it.is_empty())
    }) else {
        return;
    };
    cc::Build::new()
        .file("ring.c")
        .flag("-std=gnu17")
        .include(include)
        .opt_level(2)
        .extra_warnings(true)
        .warnings_into_errors(true)
        .compile("rattle2_ring");
    println!("cargo::rustc-link-search=native={lib}");
    println!("cargo::rustc-link-lib=dylib=uring");
}
