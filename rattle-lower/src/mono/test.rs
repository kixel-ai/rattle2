//! What of a program is lowered, and what each call, constant and table there leads to.

use super::*;
use rattle_ir::parse::parse;
use rattle_ir::syntax::Rvalue;
use rattle_ir::types::{Type, Types};

/// Lowers the program from `c::f` on, and gives that function's unit to `test`.
fn lowered(mir: &str, request: Request, test: impl FnOnce(&LoweredUnit, MonoFuncId)) {
    let program = parse(mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
    let entries = [("c::f".to_string(), Vec::new())];
    let request = Request {
        entries: &entries,
        ..request
    };
    let unit = lower(Types::new(&program), ExportSchema::default(), &request);
    let id = unit.program.function("c::f", &[]).expect("c::f");
    assert_eq!(id.index(), 0);
    test(&unit, id);
}

/// What each call in a function's own statements leads to.
fn calls(unit: &LoweredUnit, id: MonoFuncId) -> Vec<Result<CallTarget>> {
    let own = &unit.program[id];
    let mut all = Vec::new();
    rattle_ir::marks::walk(own.source.body.as_ref().expect("a body"), &mut |it| {
        if let Statement::Call(_, callee, _)
        | Statement::Assign(_, Rvalue::FunctionPointer(callee)) = it
        {
            all.push(own.scope.call(callee));
        }
    });
    all
}

fn direct(target: &Result<CallTarget>) -> MonoFuncId {
    match target {
        Ok(CallTarget::Direct(it)) => *it,
        it => panic!("{it:?} isn't a function"),
    }
}

/// A generic function is there once for each of its arguments, whoever asks for it, and one that nothing asks for isn't.
#[test]
fn a_function_for_each_type() {
    let mir = "
        fn c::f(_0: u32) -> u32 { term t0 = u32 term t1 = bool let _1: u32
            _1 = call c::size<t0>() _1 = call c::size<t1>() _1 = call c::size<t0>() return _1 }
        fn c::size<t0>() -> u32 { let _0: usize _0 = size_of t0 return 0:u32 }
        fn c::unused() -> u32 { return 0:u32 }";
    lowered(mir, Request::default(), |unit, id| {
        let calls: Vec<usize> = calls(unit, id)
            .iter()
            .map(|it| direct(it).index())
            .collect();
        assert_eq!(calls, [1, 2, 1]);
        assert_eq!(unit.program.functions().count(), 3);
        let types = &unit.program.types;
        let arguments = |at| types.names(&unit.program[MonoFuncId(at)].arguments);
        assert_eq!([arguments(1), arguments(2)], ["<u32>", "<bool>"]);
        let error = unit.program.function("c::unused", &[]).expect_err("unused");
        assert_eq!(error, "nothing that was lowered asks for c::unused");
        let error = unit.program.function("c::gone", &[]).expect_err("gone");
        assert_eq!(error, "the function c::gone isn't in the input");
    });
}

const TABLES: &str = r#"
    impl "c::First" { trait c::Step term t0 = u32 part t0 method c::first }
    impl "c::Second" { trait c::Step term t0 = u8 part t0 method c::second }
    fn c::second() -> u32 { return 2:u32 }"#;

/// `c::first` is only in a table, and has the first look at the second one. So the dispatch is read again after that.
#[test]
fn a_table_that_only_a_method_makes() {
    let mir = format!(
        r#"fn c::f() -> u32 {{ term t0 = impl "c::First" let _0: raw_pointer let _1: u32
               _0 = table_pointer t0 _1 = call method table(_0).c::Step.0() return _1 }}
           fn c::first() -> u32 {{ term t0 = impl "c::Second" let _0: raw_pointer _0 = table_pointer t0 return 1:u32 }}
           {TABLES}"#
    );
    lowered(&mir, Request::default(), |unit, id| {
        let [Ok(CallTarget::Dispatch(dispatch))] = calls(unit, id)[..] else {
            panic!("{:?}", calls(unit, id));
        };
        let arms = unit.program[dispatch].arms.as_ref().expect("its arms");
        let arms: Vec<_> = arms
            .iter()
            .map(|(table, arm)| match arm {
                DispatchArm::Function(it) => (table.index(), unit.program[*it].path),
                it => panic!("{it:?}"),
            })
            .collect();
        assert_eq!(arms, [(0, "c::first"), (1, "c::second")]);
        // Each item is there once, however often it was read.
        let mut items = unit.program.items.clone();
        items.dedup();
        assert_eq!(items.len(), 4);
        assert_eq!(items, unit.program.items);
    });
}

/// An opened body has a scope for each table, with that table's types.
#[test]
fn a_witness_that_is_opened() {
    let mir = format!(
        r#"fn c::f() -> u32 {{ term t0 = impl "c::First" term t1 = impl "c::Second" let _0: raw_pointer let _1: u32
               _0 = table_pointer t0 _0 = table_pointer t1
               with_witness _0: c::Step as t2 {{ term t3 = part t2.0 let _2: t3 _1 = call method t2.c::Step.0() }}
               return _1 }}
           fn c::first() -> u32 {{ return 1:u32 }}
           {TABLES}"#
    );
    lowered(&mir, Request::default(), |unit, id| {
        let own = &unit.program[id];
        let body = own.source.body.as_ref().expect("a body");
        let opened = body.iter().find_map(|it| match it {
            Statement::WithWitness(it) => Some(it),
            _ => None,
        });
        let opened = opened.expect("a `with_witness`");
        let arms = own.scope.arms(opened).expect("its arms");
        let Some(Statement::Call(_, callee, _)) = opened.body.first() else {
            panic!("{:?}", opened.body);
        };
        let types = &unit.program.types;
        let found = arms.iter().map(|arm| {
            let ty = arm.scope.locals[2].clone().expect("a type");
            let called = direct(&arm.scope.call(callee));
            (types.name(ty), unit.program[called].path)
        });
        let found: Vec<_> = found.collect();
        assert_eq!(
            found,
            [("u32".into(), "c::first"), ("u8".into(), "c::second")]
        );
        // Around it, nothing says which table it is.
        assert!(own.scope.call(callee).is_err());
    });
}

/// Where a function comes from is said once, whatever its MIR is.
#[test]
fn kinds() {
    let heap = "heap::alloc::impl-Allocator-for-Heap::";
    let paths = [
        "c::g".to_string(),
        format!("{heap}allocate"),
        format!("{heap}shrink"),
        "heap::alloc::kept::has".into(),
        "c::extern-now".into(),
        "global::extern-heap".into(),
    ];
    let mut mir = String::from("fn c::f() -> u32 { let _0: u32 ");
    for it in &paths {
        mir += &format!("_0 = call \"{it}\"() ");
    }
    mir += "return _0 }\n";
    for it in &paths {
        mir += &format!("fn \"{it}\"() -> u32 {{ return 0:u32 }}\n");
    }
    let kinds = |request: Request| {
        let mut kinds = Vec::new();
        lowered(&mir, request, |unit, _| {
            let kind = |it: &String| {
                unit.program
                    .function(it, &[])
                    .map(|it| unit.program[it].kind.clone())
            };
            kinds = paths.iter().map(|it| kind(it).expect(it)).collect();
        });
        kinds
    };
    let refused = FuncKind::Refused("no translation for the allocator's `shrink`".into());
    let own = kinds(Request {
        hooks: &[RuntimeHook::HasKept],
        ..Request::default()
    });
    assert_eq!(
        own,
        [
            FuncKind::Body,
            FuncKind::Heap(HeapOp::Allocate),
            refused.clone(),
            FuncKind::Hook(RuntimeHook::HasKept),
            FuncKind::Declared,
            FuncKind::Body,
        ]
    );
    // An interpreter runs the model, and a backend without a runtime translates what it has.
    let own = kinds(Request {
        extern_policy: super::ExternPolicy::AllowModelsForTesting,
        ..Request::default()
    });
    assert_eq!(own[3..5], [FuncKind::Body, FuncKind::Body]);
}

/// What can't be followed is an error where it is, and nowhere else. Code that nothing leads to asks for nothing.
#[test]
fn errors_stay_where_they_are() {
    let mir = "
        fn c::f(_0: u32) -> u32 { let _1: u32 let _2: bool
            _1 = call c::gone(_0) _1 = call c::g(_0, _0) _1 = call c::g(_0)
            block { exit 0 _1 = call c::dead(_0) }
            return _1 }
        fn c::g(_0: u32) -> u32 { return _0 }
        fn c::dead(_0: u32) -> u32 { return _0 }";
    lowered(mir, Request::default(), |unit, id| {
        let [gone, other, own, dead] = &calls(unit, id)[..] else {
            panic!("{:?}", calls(unit, id));
        };
        let error = |it: &Result<CallTarget>| it.clone().expect_err("an error");
        assert_eq!(error(gone), "the function c::gone isn't in the input");
        assert_eq!(error(other), "a call of c::g has other arguments");
        assert_eq!(unit.program[direct(own)].path, "c::g");
        assert_eq!(error(dead), "a call that nothing gets to");
        assert!(unit.program.function("c::dead", &[]).is_err());
    });
}

/// Rattle shares one body between all types, and a copy for each would never end.
#[test]
fn endless_types() {
    let mir = "
        fn c::f() -> u32 { term t0 = u8 let _0: u32 _0 = call c::g<t0>() return _0 }
        fn c::g<t0>() -> u32 { term t1 = c::One<t0> let _0: u32 _0 = call c::g<t1>() return _0 }
        type c::One<t0> { variant(t0) }";
    lowered(mir, Request::default(), |unit, _| {
        let last = unit.program.functions().last().expect("a function").0;
        let error = calls(unit, last)[0].clone().expect_err("it has an end");
        assert_eq!(
            error,
            "no translation for c::g, which needs a copy for each of endless types"
        );
    });
}

/// No backend can add a type, so each that one asks for has to be there.
#[test]
fn types_that_backends_ask_for() {
    let mir = "
        fn c::f() -> u32 { term t0 = simd [u32; 4] term t1 = c::Pair let _0: t0 let _1: t1 return 0:u32 }
        type c::Pair { variant(u8, u32) }";
    lowered(mir, Request::default(), |unit, id| {
        let types = &unit.program.types;
        let find = |ty: Type| types.find(&ty);
        assert_eq!(find(Type::Bool), Ok(types.known.bool));
        let array = find(Type::Array(types.known.u32, 4)).expect("the array of a vector's lanes");
        let pair = unit.program[id].scope.locals[1].clone().expect("a type");
        let fields = types.variants(pair).expect("its fields");
        assert_eq!(fields, [[types.known.u8, types.known.u32]]);
        for (ty, size) in [(array, 16), (pair, 8), (types.known.usize, 8)] {
            let layout = unit.layouts.get(ty, rattle_ir::layout::Width::Bits64);
            assert_eq!(layout.expect("a layout").size, size);
        }
        let narrow = unit
            .layouts
            .get(types.known.usize, rattle_ir::layout::Width::Bits32);
        assert_eq!(narrow.expect("a layout").size, 4);
        for id in [
            types.known.u64,
            types.known.i64,
            types.known.f64,
            types.known.maybe_nan_f64,
        ] {
            let alignments =
                rattle_ir::layout::Abi::ALL.map(|abi| unit.layouts.get(id, abi).unwrap().align);
            assert_eq!(alignments, [4, 8, 8]);
        }
        let error = find(Type::Array(types.known.bool, 3)).expect_err("nothing has it");
        assert_eq!(error, "the program has no type [bool; 3]");
    });
}

/// Calls through a cycle share only if the whole cycle agrees. A single distinct leaf must split its callers.
#[test]
fn recursive_sharing_follows_calls() {
    let mir = "
        fn c::f(_0: u32) -> u32 { _0 = call a(_0) _0 = call b(_0) _0 = call c(_0) return _0 }
        fn a(_0: u32) -> u32 { _0 = call x(_0) return _0 }
        fn b(_0: u32) -> u32 { _0 = call y(_0) return _0 }
        fn c(_0: u32) -> u32 { _0 = call z(_0) return _0 }
        fn x(_0: u32) -> u32 { _0 = call a(_0) return 1:u32 }
        fn y(_0: u32) -> u32 { _0 = call b(_0) return 1:u32 }
        fn z(_0: u32) -> u32 { _0 = call c(_0) return 2:u32 }";
    lowered(mir, Request::default(), |unit, id| {
        let sharing = share::Sharing::new(unit, &[]);
        let own = calls(unit, id);
        let [a, b, c] = [0, 1, 2].map(|i| sharing.function(direct(&own[i])));
        assert_eq!(a, b);
        assert_ne!(a, c);
    });
}

/// Only the offset survives an address projection. A different offset on even one ABI prevents sharing.
#[test]
fn address_sharing_checks_all_layouts() {
    let mir = "
        fn c::f(_0: non_null) -> raw_pointer { let _1: raw_pointer
            _1 = call a(_0) _1 = call b(_0) _1 = call c(_0) return _1 }
        fn a(_0: non_null) -> raw_pointer { term t0 = A let _1: raw_pointer _1 = address_of *(_0: t0).0.1 return _1 }
        fn b(_0: non_null) -> raw_pointer { term t0 = B let _1: raw_pointer _1 = address_of *(_0: t0).0.1 return _1 }
        fn c(_0: non_null) -> raw_pointer { term t0 = C let _1: raw_pointer _1 = address_of *(_0: t0).0.1 return _1 }
        type A { variant(u32, u64) }
        type B { variant(i32, i64) }
        type C { variant(u64, u64) }";
    lowered(mir, Request::default(), |unit, id| {
        let sharing = share::Sharing::new(unit, &[]);
        let own = calls(unit, id);
        let [a, b, c] = [0, 1, 2].map(|i| direct(&own[i]));
        assert_eq!(sharing.function(a), sharing.function(b));
        assert_ne!(sharing.narrow(a), sharing.narrow(c));
    });
}

/// Each lookup is by the site's number, so a copy of the MIR finds what the original does.
#[test]
fn a_clone_of_the_mir_keeps_its_scope() {
    let mir = format!(
        r#"fn c::f() -> u32 {{ term t0 = impl "c::First" let _0: raw_pointer let _1: u32
               _0 = table_pointer t0 _1 = call c::first()
               with_witness _0: c::Step as t1 {{ _1 = call method t1.c::Step.0() }}
               return _1 }}
           fn c::first() -> u32 {{ loop {{ }} }}
           {TABLES}"#
    );
    lowered(&mir, Request::default(), |unit, id| {
        let own = &unit.program[id];
        let copy = own.source.body.clone().expect("a body");
        let mut found = 0;
        for statement in &copy {
            match statement {
                Statement::Call(_, callee, _) => {
                    let called = direct(&own.scope.call(callee));
                    assert_eq!(unit.program[called].path, "c::first");
                    assert_ne!(unit.effects[called], effects::EffectFlags::NONE);
                    found += 1;
                }
                Statement::WithWitness(opened) => {
                    let Some(Statement::Call(_, callee, _)) = opened.body.first() else {
                        panic!("{:?}", opened.body);
                    };
                    for arm in own.scope.arms(opened).expect("its arms") {
                        direct(&arm.scope.call(callee));
                        found += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!(found, 2);
    });
}

/// Backends only get a finalized unit, so none of these can reach one, whatever it writes first.
#[test]
fn finalize_refuses_each_deferred_error() {
    let finalized = |mir: &str| {
        let program = parse(mir).unwrap_or_else(|error| panic!("{mir}: {error}"));
        let entries = [("c::f".to_string(), Vec::new())];
        let request = Request {
            entries: &entries,
            ..Request::default()
        };
        lower(Types::new(&program), ExportSchema::default(), &request)
            .finalize()
            .map(|_| ())
    };
    let body =
        |text: &str, more: &str| format!("fn c::f() -> u32 {{ {text} return 0:u32 }} {more}");
    assert_eq!(finalized(&body("", "")), Ok(()));
    assert_eq!(finalized(&body("block { exit 0 }", "")), Ok(()));
    for invalid in ["exit 0", "block { exit 1 }", "block { loop { exit 2 } }"] {
        let error = finalized(&body(invalid, "")).unwrap_err();
        assert!(error.contains("outside"), "{invalid}: {error}");
    }
    for (mir, why) in [
        (
            "fn c::g() -> u32 { return 0:u32 }".to_string(),
            "c::f isn't in the input",
        ),
        (
            body("let _0: u32 _0 = call c::gone()", ""),
            "c::gone isn't in the input",
        ),
        (
            body(
                "let _0: u32 _0 = call \"c::extern-now\"()",
                "fn \"c::extern-now\"() -> u32 { return 0:u32 }",
            ),
            "only declares",
        ),
        (
            body(
                r#"let _0: u32 _0 = call "heap::alloc::impl-Allocator-for-Heap::shrink"()"#,
                r#"fn "heap::alloc::impl-Allocator-for-Heap::shrink"() -> u32 { return 0:u32 }"#,
            ),
            "the allocator's `shrink`",
        ),
        (
            body("let _0: raw_pointer _0 = static_pointer c::GONE", ""),
            "c::GONE",
        ),
        (
            body("let _0: raw_pointer _0 = thread_local_pointer c::GONE", ""),
            "c::GONE",
        ),
        (body("term t0 = c::Gone let _0: t0", ""), "c::Gone"),
        (
            body("term t0 = c::Gone with_storage _0: t0 { }", ""),
            "c::Gone",
        ),
        // An array without bytes still has an element, which Rust writes.
        (
            body(
                "let _0: raw_pointer _0 = static_pointer c::NONE",
                "static c::NONE: t0 { term t0 = [raw_pointer; 0] initial repeat t0 0 (function c::gone) }",
            ),
            "c::gone",
        ),
    ] {
        let error = finalized(&mir).expect_err(&mir);
        assert!(error.contains(why), "{mir}: {error}");
    }
}

#[test]
fn opaque_types_only_exist_behind_addresses() {
    let binding = crate::binding::Binding {
        opaque: ["c::Hidden".into()].into(),
        ..Default::default()
    };
    for body in [
        "let _0: t0",
        "let _0: non_null with_storage _0: t0 {}",
        "let _0: usize _0 = size_of t0",
        "let _0: usize _0 = align_of t0",
    ] {
        let mir = format!(
            "fn c::f() -> unit {{ term t0 = c::Hidden {body} return 0:unit }} type c::Hidden {{ variant(u32) }}"
        );
        let program = parse(&mir).unwrap();
        let schema = ExportSchema::new(Vec::new(), Some(&binding), &[]);
        let request = Request {
            entries: &[("c::f".into(), vec![])],
            ..Default::default()
        };
        let mut types = Types::new(&program);
        let hidden = types.intern(Type::Named("c::Hidden".into(), vec![]));
        for abi in rattle_ir::layout::Abi::ALL {
            types.layout(hidden, abi).unwrap();
        }
        let error = lower(types, schema, &request).finalize().unwrap_err();
        assert!(
            error.contains("only C knows what is in c::Hidden"),
            "{body}: {error}"
        );
    }
}

#[test]
fn a_witness_can_supply_a_wide_number() {
    use super::effects::EffectFlags;
    for (number, expected) in [
        (4294967295u64, EffectFlags::NONE),
        (4294967296, EffectFlags::NEEDS_64BIT),
    ] {
        let mir = format!(
            r#"fn c::f() -> usize {{
            term t0 = const {number} term t1 = impl "c::one"<t0>
            let _0: usize _0 = call c::read<t1>() return _0 }}
            fn c::read<t0>() -> usize {{ let _0: usize _0 = read_constant t0.c::Has.0 return _0 }}
            impl "c::one"<t0> {{ trait c::Has constant parameter t0 }}"#
        );
        lowered(&mir, Request::default(), |unit, id| {
            let callee = direct(&calls(unit, id)[0]);
            assert_eq!(unit.effects[callee], expected, "{number}");
        });
    }
}
