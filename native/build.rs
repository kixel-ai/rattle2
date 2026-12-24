//! Compiles the C half.

fn main() {
    println!("cargo::rerun-if-changed=src/udp.c");
    // Linux's UDP_SEGMENT and UDP_GRO, and Rattle's own programs, are only there.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        cc::Build::new()
            .file("src/udp.c")
            .flag("-std=gnu17")
            // The same code in every profile, as the tests are to see what Rattle calls.
            .opt_level(2)
            .extra_warnings(true)
            .warnings_into_errors(true)
            .compile("rattle2_udp");
    }
}
