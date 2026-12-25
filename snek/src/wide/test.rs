use super::*;
use rattle_ir::parse::parse;

const TEXT: &str = "\
# Functions by crate, and whether its theorem has them
     12 core any
      1 core word

# Those that hold only at 64 bits
word core::num-usize-impl-Step-for-usize-greatest

# 32 bits, with the library as it is
nothing here
";

fn program(library: &str, own: &str) -> Program {
    let mir = format!(
        r#"fn "core::num::usize::impl-Step-for-usize::greatest"() -> usize {{ return {library}:usize }}
           fn core::least() -> usize {{ return 0:usize }}
           fn c::f() -> usize {{ return {own}:usize }}"#
    );
    parse(&mir).expect("MIR")
}

#[test]
fn what_a_program_has() {
    let catalog = Catalog::read(TEXT).expect("a catalog");
    let most = u64::MAX.to_string();
    let found = catalog
        .check(&program(&most, "4294967295"))
        .expect("the catalog's");
    let first = "c: 3 functions, 2 of the library, 1 only for 64 bits\n  core::num::usize::impl-Step-for-usize::greatest\n";
    assert_eq!(found.text("c"), first);
    let found = catalog
        .check(&program(&most, "4294967296"))
        .expect("the catalog's");
    let second = "c: 3 functions, 2 of the library, 2 only for 64 bits\n  c::f\n  core::num::usize::impl-Step-for-usize::greatest\n";
    assert_eq!(found.text("c"), second);

    // Another library than the catalog's, either way.
    let error = catalog.check(&program("1", "0")).err().expect("it differs");
    assert!(
        error
            .to_string()
            .contains("and its MIR says that it doesn't need 64 bits"),
        "{error}"
    );
    let own = TEXT.replace("greatest\n", "least\n");
    let catalog = Catalog::read(&own).expect("a catalog");
    let error = catalog
        .check(&program(&most, "0"))
        .err()
        .expect("it differs");
    assert!(
        error
            .to_string()
            .contains("and its MIR says that it needs 64 bits"),
        "{error}"
    );
}

#[test]
fn a_catalog_without_a_section() {
    let error = Catalog::read("# Something else\n")
        .err()
        .expect("no sections");
    assert!(
        error
            .to_string()
            .contains("the catalog has no `# Functions by crate"),
        "{error}"
    );
}
