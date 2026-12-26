//! What an error says of the places that gave a pointer its types.

use super::*;

/// A type by its name, and how long it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Own(&'static str, u64);

impl Unit for Own {
    const COUNTS_TELL: bool = false;

    fn slots(&self) -> u64 {
        self.1
    }

    fn starts(&self, other: &Self) -> bool {
        other.0.starts_with(self.0)
    }

    fn shown(&self) -> String {
        self.0.into()
    }
}

fn says(vars: &mut Vars<Own>, function: &str, part: Part) {
    let function = function.into();
    vars.say(Some(Rc::new(Origin { function, part })));
}

fn target(unit: Own, vars: &[Var]) -> Target<Own> {
    let vars = vars.to_vec();
    Target { unit, vars }
}

#[test]
fn two_types_have_the_places_that_say_so() {
    let mut vars = Vars::default();
    let (a, b) = (vars.fresh(), vars.fresh());
    says(&mut vars, "c::f", Part::Parameter(1));
    vars.leads_to(a, target(Own("u32", 1), &[])).expect("one");
    says(&mut vars, "c::g", Part::Statement(4, Some(2)));
    vars.leads_to(b, target(Own("c::T", 2), &[])).expect("one");
    // Where the two meet is a third place, which the caller adds.
    says(&mut vars, "c::h", Part::Result);
    assert_eq!(
        vars.unify(a, b).expect_err("two types"),
        "a pointer leads to two types, c::T and u32: c::T comes from statement 4, which sets _2, of c::g, \
         and u32 comes from the parameter _1 of c::f"
    );
}

/// The one that is kept is that of the larger type, and a copy for another call has it too.
#[test]
fn a_type_keeps_its_place() {
    let mut vars = Vars::default();
    let (a, inner) = (vars.fresh(), vars.fresh());
    says(&mut vars, "c::f", Part::Local(3));
    vars.leads_to(a, target(Own("c", 1), &[])).expect("a start");
    says(&mut vars, "c::f", Part::Statement(0, None));
    vars.leads_to(a, target(Own("c::T", 2), &[inner]))
        .expect("the whole");
    // The same again says nothing new.
    says(&mut vars, "c::f", Part::Statement(1, None));
    let again = vars.fresh();
    vars.leads_to(a, target(Own("c::T", 2), &[again]))
        .expect("the same");
    let shown = |vars: &Vars<Own>, it| vars.latest(it).map(Origin::to_string);
    assert_eq!(shown(&vars, a).as_deref(), Some("statement 0 of c::f"));

    let copy = vars.copy(&[a])[0];
    assert!(!vars.are_same(a, copy));
    let error = vars.leads_to(copy, target(Own("u8", 1), &[]));
    let error = error.expect_err("two types");
    assert!(
        error
            .contains("c::T comes from statement 0 of c::f, and u8 comes from statement 1 of c::f"),
        "{error}"
    );

    // What an inner pointer leads to is news of the outer one.
    says(&mut vars, "c::g", Part::Result);
    vars.leads_to(inner, target(Own("u8", 1), &[]))
        .expect("the inner one");
    assert_eq!(shown(&vars, a).as_deref(), Some("the result of c::g"));
}

#[test]
fn nobody_has_to_say_where() {
    let mut vars = Vars::default();
    let var = vars.fresh();
    vars.leads_to(var, target(Own("u8", 1), &[])).expect("one");
    assert_eq!(vars.latest(var), None);
    let error = vars.leads_to(var, target(Own("u32", 1), &[]));
    assert_eq!(
        error.expect_err("two types"),
        "a pointer leads to two types, u8 and u32"
    );
}

#[test]
fn what_changes_after_all_is_settled_is_found() {
    let mut vars = Vars::default();
    let (same, changed) = (vars.fresh_static(), vars.fresh_static());
    vars.leads_to(same, target(Own("u8", 1), &[])).expect("one");
    vars.settle();
    assert_eq!(vars.unsettled(), None);
    says(&mut vars, "c::f", Part::Local(0));
    vars.leads_to(changed, target(Own("u8", 1), &[]))
        .expect("one");
    let found = vars.unsettled().expect("one has changed");
    assert!(vars.are_same(found, changed));
    assert_eq!(
        vars.latest(found).map(Origin::to_string).as_deref(),
        Some("the local _0 of c::f")
    );
}
