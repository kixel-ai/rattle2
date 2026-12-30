//! Which types can't change through a `&`, where the answer is that nobody knows. `mir2rs/tests/unwind.rs` has the library's.

use rattle_ir::types::{Type, Types};
use rattle_ir::unwind::RefUnwindSafety;

/// Whether these types of `c` can't, asked in this order.
fn found(mir: &str, interface: &str, names: &[&str]) -> Vec<bool> {
    let package = rattle_fixtures::package("c", interface, mir).expect("a package");
    let mut types = Types::new(&package.program);
    let mut safety = RefUnwindSafety::new(&package.interface);
    let mut holds = |name: &&str| {
        let id = types.intern(Type::Named(format!("c::{name}"), Vec::new()));
        safety.holds(&mut types, id)
    };
    names.iter().map(&mut holds).collect()
}

#[test]
fn a_type_that_holds_itself_is_refused_whichever_is_asked_first() {
    let mir = "type c::A { term t0 = c::B variant(u8) variant(t0) }
        type c::B { term t0 = c::A variant(t0) }
        type c::User { term t0 = c::B variant(t0) }
        type c::Beside { variant(u8) }";
    for names in [["A", "B", "User"], ["User", "B", "A"], ["B", "User", "A"]] {
        assert_eq!(found(mir, "", &names), [false; 3], "{names:?}");
    }
    assert_eq!(found(mir, "", &["Beside"]), [true]);
}

#[test]
fn what_is_not_in_the_program_is_refused() {
    let mir = "type c::T { term t0 = c::Missing variant(t0) }";
    assert_eq!(found(mir, "", &["T", "Missing"]), [false; 2]);
}

/// Each holds one of a larger type, so no type is there twice.
#[test]
fn a_type_that_nests_without_end_is_refused() {
    let mir = "type c::Grows<t0> { term t1 = c::Grows<t0> term t2 = c::Wrap<t0> term t3 = c::Grows<t2> variant(t3) }
        type c::Wrap<t0> { variant(t0) }
        type c::T { term t0 = u8 term t1 = c::Grows<t0> variant(t1) }";
    assert_eq!(found(mir, "", &["T"]), [false]);
}

#[test]
fn an_invariant_on_a_number_is_refused_in_any_field() {
    let mir = "type c::Claims { variant(usize) }
        type c::User { term t0 = c::Claims term t1 = [t0; 2] variant(t1) }";
    let interface = |owns: &str| format!("public_type c::Claims {{\n{owns}\n}}\n");
    let names = ["User", "Claims"];
    assert_eq!(found(mir, &interface("owns"), &names), [false; 2]);
    assert_eq!(found(mir, &interface(""), &names), [true; 2]);
}
