//! What no whole translation gets to, as it finds what pointers lead to before it writes a function.

use super::*;
use crate::host;
use rattle_ir::parse::parse;

const PROGRAM: &str = "
    fn c::f(_0: usize, _1: non_null) -> non_null { term t0 = c::Pair let _2: u32
        _2 = load *(_1: u32) return _1 }
    fn c::g(_0: non_null) -> non_null { term t0 = c::Pair let _1: non_null
        store *(_0: t0).0.0 = 0:u8 _1 = address_of *(_0: t0).0.1 return _1 }
    fn \"heap::alloc::impl-Allocator-for-Heap::deallocate\"(_0: non_null, _1: non_null, _2: usize, _3: usize) -> unit {
        abort x }
    type c::Pair { variant(u8, u32) }
    type c::Two { variant(non_null, non_null) }";

fn with(run: impl FnOnce(&mut Emitter)) {
    let program = parse(PROGRAM).expect("MIR");
    let mut types = Types::new(&program);
    run(&mut Emitter::new(&mut types, false, false));
}

fn instance(path: &str) -> Instance {
    (path.into(), Vec::new())
}

#[test]
fn a_type_with_more_pointers_than_there_are() {
    with(|own| {
        let vars = [own.fresh().expect("one"), own.fresh().expect("one")];
        assert_eq!(first_of(&vars, 2).expect("both").1.len(), 0);
        assert_eq!(part_of(&vars, 1, 1).expect("the last"), &vars[1..]);
        for (start, count) in [
            (0, 3),
            (1, 2),
            (3, 0),
            (2, 1),
            (usize::MAX, 1),
            (1, usize::MAX),
        ] {
            let error = part_of(&vars, start, count).expect_err("too many");
            assert!(error.contains("pointers, and only"), "{error}");
        }

        // One that isn't translated from its MIR, and one that is.
        let path = format!("{HEAP}deallocate");
        for (path, enough) in [(&*path, 2), ("c::f", 1)] {
            let all: Vec<Var> = (0..enough).map(|_| own.fresh().expect("one")).collect();
            let error = own.body(&instance(path), &all[..enough - 1], None);
            let error = error.expect_err("one is missing");
            assert_eq!(
                error,
                format!("a type has 1 pointers, and only 0 are left of its value's")
            );
        }

        // What a host gives.
        let two = own.types.intern(Type::Named("c::Two".into(), Vec::new()));
        let nothing = (&[Expr::I32(0)][..], &Expr::I64(0));
        let error = host::build(own, two, &vars[..1], nothing).expect_err("one is missing");
        assert_eq!(
            error,
            "a type has 1 pointers, and only 0 are left of its value's"
        );
    });
}

/// The callers of a function have to know all that its body says of its pointers.
#[test]
fn a_pointer_that_the_callers_know_nothing_of() {
    with(|own| {
        let vars = [own.fresh().expect("one"), own.fresh().expect("one")];
        own.function(&instance("c::f"), &vars);
        assert_eq!(
            own.finish().expect_err("nothing known"),
            "in c::f: its callers don't know what one of its pointers leads to: one of its parameter _1, \
             as statement 0, which sets _2, of c::f says"
        );
    });
}

#[test]
fn an_address_that_nothing_knew_of() {
    with(|own| {
        let (_, _, vars) = own.scheme("c::g", &[]).expect("its pointers");
        own.taken.clear();
        own.takers.clear();
        own.function(&instance("c::g"), &vars);
        assert_eq!(
            own.finish().expect_err("a new address"),
            "in c::g: it takes an address that nothing knew of: that of field 0.1 of c::Pair, \
             which statement 1, which sets _1, of c::g takes"
        );
    });
}

#[test]
fn memory_that_changes_too_late() {
    with(|own| {
        let var = own.pointer(true).expect("one");
        own.statics.insert("c::KEPT".into(), var);
        own.vars.settle();
        own.finish().expect("nothing has changed");
        own.says(&"c::f".into(), Part::Statement(3, None));
        let byte = own.types.intern(Type::Int(Int::U8));
        own.leads_to(var, byte, &[]).expect("a type");
        assert_eq!(
            own.finish().expect_err("it has changed"),
            "what some memory holds changed while its functions were written: the static c::KEPT, \
             as statement 3 of c::f says"
        );
    });
}
