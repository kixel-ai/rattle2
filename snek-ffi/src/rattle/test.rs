//! Which of the runtime's types a crate of C functions has a proof about: those that its functions use, and no other, as Rattle
//! refuses a proof that it didn't ask for. `rattle/test.sh` has Rattle prove a crate of each.

use super::*;
use crate::ir::{Api, Int, Object, Param, Receiver};

const COUNT: Type = Type::Int(Int::U32);

fn function(path: &[&str], params: &[Type], ok: Type) -> Function {
    let params = params.iter().enumerate();
    Function {
        path: path.iter().map(|it| it.to_string()).collect(),
        docs: String::new(),
        receiver: None,
        params: params
            .map(|(n, ty)| Param {
                name: format!("p{n}"),
                ty: ty.clone(),
            })
            .collect(),
        ok,
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![None],
        access: Access::Call,
    }
}

fn method(name: &str, receiver: Receiver, params: &[Type], ok: Type) -> Function {
    Function {
        receiver: Some(receiver),
        ..function(&["c", "Own", name], params, ok)
    }
}

fn borrow(ty: Type) -> Type {
    Type::Ref(Mutability::Not, Box::new(ty))
}

fn object(form: Form, sync: bool, methods: Vec<Function>) -> Object {
    Object {
        path: vec!["c".into(), "Own".into()],
        docs: String::new(),
        form,
        sync,
        lifetimes: 0,
        methods,
    }
}

/// The proofs that the C functions have, if any.
fn proofs(objects: Vec<Object>, functions: Vec<Function>) -> Option<String> {
    let files = glue(objects, functions).expect("the C functions");
    let found = files
        .into_iter()
        .find(|it| it.0 == "c_c/proofs/Invariants.antt");
    found.map(|it| it.1)
}

/// The C functions, or why there are none.
fn glue(objects: Vec<Object>, functions: Vec<Function>) -> Result<Files> {
    written(objects, functions, |abi, sources, names| {
        files(abi, sources, names, 0)
    })
}

/// What `write` makes of a crate with these. `Own` has bytes in a private field, if it borrows.
fn written(
    objects: Vec<Object>,
    functions: Vec<Function>,
    write: impl Fn(&Abi, &Sources, &Names) -> Result<Files>,
) -> Result<Files> {
    let api = Api {
        objects,
        functions,
        crates: vec!["c".into()],
        ..Api::default()
    };
    let mut sources = Sources::default();
    sources.parts.insert("c::Own".into(), "u8".into());
    sources
        .types
        .insert(vec!["c".into(), "Own".into()], "c::Own".into());
    for (_, it) in api.all() {
        sources
            .functions
            .insert(it.path.clone(), it.path.join("::"));
    }
    let folder = std::env::temp_dir().join(format!(
        "snek-rattle-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(folder.join("src")).expect("a folder");
    let source = "pub struct Own;\npub fn run() {}\n";
    std::fs::write(folder.join("src/lib.rt"), source).expect("a source");
    let mut names = Names::default();
    names.add("c", &folder).expect("a crate");
    std::fs::remove_dir_all(folder).expect("it is there");
    let abi = Abi::new(&api, "c").expect("an ABI");
    write(&abi, &sources, &names)
}

/// An `Exclusive` has no drop, so what frees one for JavaScript takes the value out, or Rattle refuses the addon.
#[test]
fn a_handle_of_javascript_that_is_not_sync() {
    for sync in [true, false] {
        let new = function(&["c", "Own", "new"], &[COUNT], Type::Object(0));
        let objects = vec![object(Form::Hidden, sync, vec![new])];
        let files = written(objects, vec![], |abi, sources, names| {
            let native = crate::native::Native::new(abi.api, sources)?;
            node::files(abi, &native, sources, names)
        })
        .expect("the addon");
        let values = files.iter().find(|it| it.0 == "c_node/src/values.rt");
        let free = &values.expect("the addon's own functions").1;
        assert_eq!(free.contains("=> ended(it),"), sync, "{free}");
        assert_eq!(
            free.contains("it.into_value().into_inner();"),
            !sync,
            "{free}"
        );
    }
}

/// The addon of these, or why there is none.
fn addon(objects: Vec<Object>, functions: Vec<Function>) -> Result<Files> {
    written(objects, functions, |abi, sources, names| {
        let native = crate::native::Native::new(abi.api, sources)?;
        node::files(abi, &native, sources, names)
    })
}

/// JavaScript may change or detach its own memory, so what the result keeps is a handle's. Its use of that ends with the value.
#[test]
fn a_value_that_borrows_in_javascript() {
    let methods = vec![
        method("left", Receiver::Ref, &[], COUNT),
        method("next", Receiver::Mut, &[], COUNT),
        method("into_left", Receiver::Owned, &[], COUNT),
    ];
    let objects = vec![borrowing(true, methods), bytes_of()];
    let files = addon(objects, keeps(Type::Object(0)).into()).expect("the addon");
    let find = |path: &str| {
        let found = files.iter().find(|it| it.0 == path);
        found.unwrap_or_else(|| panic!("no {path}")).1.clone()
    };
    let raw = find("c_node_raw/src/lib.rt");
    assert!(raw.contains("c_Own(Kept<u8, c_Own_rest>),"), "{raw}");
    let values = find("c_node/src/values.rt");
    assert!(
        values.contains("Some(Value::c_Own(it)) => it.dispose(),"),
        "{values}"
    );
    // Nothing here lends JavaScript a list, but what is kept is still a `Packed`.
    let proofs = find("c_node/proofs/Invariants.antt");
    assert!(
        proofs.contains("ffi_runtime-cross-Packed-is_parametric"),
        "{proofs}"
    );
    let made = find("c_node/src/functions.rt");
    assert!(made.contains("= shared_Vec_u8(env, o0,"), "{made}");
    assert!(!made.contains("bytes(env, o0"), "{made}");
    let source = find("c_node/src/of_own.rt");
    for (name, begins, ends) in [
        ("left", "= shared_c_Own(", "own.end();"),
        ("next", "= taken_c_Own(", "it.put_back();"),
        ("into_left", "= taken_c_Own(", "own.finish();"),
    ] {
        let at = source.find(&format!("_{name}<'s>(")).expect(name);
        let text = source[at..].split("\n}\n").next().expect(name);
        let call = text.find(&format!("c::Own::{name}(")).expect("the call");
        assert!(text[..call].contains(begins), "{text}");
        assert!(text[call..].contains(ends), "{text}");
    }
}

/// Both packages refuse by name what no handle can have, before any glue is written.
#[test]
fn values_that_borrow_and_javascript_refuses() {
    let why = |own: Object, functions: Vec<Function>| {
        addon(vec![own, bytes_of()], functions).expect_err("it has none")
    };
    let run = |params: &[Type], ok: Type| vec![function(&["c", "run"], params, ok)];
    let own = || borrowing(true, vec![]);
    let of = || Type::Object(0);
    let changed = || Type::Ref(Mutability::Mut, Box::new(of()));
    let optional = || Type::Option(Box::new(of()));
    for functions in [
        run(&[optional()], COUNT),
        run(&[Type::Tuple(vec![of(), COUNT])], COUNT),
        run(&[], optional()),
        run(&[], Type::Tuple(vec![COUNT, of()])),
    ] {
        let error = why(own(), functions);
        assert!(error.contains("borrows inside another value"), "{error}");
    }
    let mut fails = run(&[], of());
    fails[0].err = Some(COUNT);
    let error = why(own(), fails);
    assert!(error.contains("borrows inside another value"), "{error}");
    let error = why(own(), run(&[changed(), changed()], COUNT));
    assert!(error.contains("changes two values that borrow"), "{error}");
    let [mut gives] = keeps(of());
    gives.params.push(Param {
        name: "p1".into(),
        ty: changed(),
    });
    let error = why(own(), vec![gives]);
    assert!(error.contains("and gives another borrow"), "{error}");
    let lends = Function {
        loans: vec![Some(Arg::Param(0))],
        ..function(&["c", "run"], &[changed()], borrow(Type::Slice(1)))
    };
    let error = why(own(), vec![lends]);
    assert!(error.contains("and gives another borrow"), "{error}");
    let error = why(borrowing(false, vec![]), run(&[borrow(of())], COUNT));
    assert!(error.contains("isn't `Sync`"), "{error}");
    let two = Object {
        lifetimes: 2,
        ..own()
    };
    let error = why(two, run(&[borrow(of())], COUNT));
    assert!(error.contains("more than one lifetime"), "{error}");
}

/// It names exactly these, in its `use`, its types and its proofs, and what only a `Single` needs only with that.
#[track_caller]
fn has(text: Option<String>, wanted: &[&str]) {
    let text = text.expect("proofs");
    for it in [
        "cross-Packed",
        "cross-Single",
        "object-Shared",
        "retained-State",
    ] {
        let count = if wanted.contains(&it) { 4 } else { 0 };
        let name = format!("ffi_runtime-{it}-is_parametric");
        assert_eq!(text.matches(&name).count(), count, "{it} in {text}");
    }
    let has_length = wanted.contains(&"cross-Single") || wanted.contains(&"retained-State");
    assert_eq!(text.contains("length-map"), has_length, "{text}");
}

#[test]
fn plain_values() {
    let double = function(&["c", "run"], &[COUNT], Type::Int(Int::U64));
    assert_eq!(proofs(vec![], vec![double]), None);
}

/// It is made, changed and given up, and nothing lends it.
#[test]
fn a_handle_alone() {
    let methods = vec![
        function(&["c", "Own", "new"], &[COUNT], Type::Object(0)),
        method("set", Receiver::Mut, &[COUNT], Type::Unit),
        method("into_count", Receiver::Owned, &[], COUNT),
    ];
    has(
        proofs(vec![object(Form::Hidden, true, methods)], vec![]),
        &["cross-Packed"],
    );
}

#[test]
fn a_handle_that_calls_share() {
    let get = || vec![method("get", Receiver::Ref, &[], COUNT)];
    has(
        proofs(vec![object(Form::Hidden, true, get())], vec![]),
        &["cross-Packed", "cross-Single"],
    );
    // Each call has the value alone.
    has(
        proofs(vec![object(Form::Hidden, false, get())], vec![]),
        &["cross-Packed", "cross-Single"],
    );
}

/// What a method lends of its handle alone needs no use that begins before it. With another handle in the call, it does.
#[test]
fn a_method_that_lends() {
    let text = |params: &[Type]| {
        let bytes = Function {
            loans: vec![Some(Arg::Receiver)],
            ..method("bytes", Receiver::Ref, params, borrow(Type::Slice(1)))
        };
        let own = object(Form::Hidden, true, vec![bytes]);
        let files = glue(vec![own, bytes_of()], vec![]).expect("the C functions");
        let find = |name: &str| files.iter().find(|it| it.0 == name).map(|it| it.1.clone());
        let source = find("c_c/src/of_own.rt").expect("its functions");
        (source, find("c_c/proofs/Invariants.antt"))
    };
    for params in [vec![], vec![COUNT]] {
        let (source, proofs) = text(&params);
        assert!(source.contains("c_self.lent.lend(move |it|"), "{source}");
        assert!(!source.contains("begin()"), "{source}");
        has(proofs, &["cross-Packed"]);
    }
    let (source, proofs) = text(&[borrow(Type::Object(0))]);
    assert!(source.contains("c_self.lent.begin()"), "{source}");
    has(proofs, &["cross-Packed", "cross-Single", "object-Shared"]);

    let count = Function {
        loans: vec![Some(Arg::Receiver)],
        ..method("count", Receiver::Ref, &[], borrow(COUNT))
    };
    let files =
        glue(vec![object(Form::Hidden, true, vec![count])], vec![]).expect("the C functions");
    let source = files
        .iter()
        .find(|it| it.0 == "c_c/src/of_own.rt")
        .expect("its functions")
        .1
        .clone();
    let cloned = "let given = c::Own::count(own.get()).clone();";
    assert!(source.contains(cloned), "{source}");
    assert!(source.find(cloned) < source.find("own.end();"), "{source}");
    assert!(!source.contains("count(it)"), "{source}");
}

#[test]
fn borrows() {
    let size = || {
        function(
            &["c", "run"],
            &[borrow(Type::Slice(0))],
            Type::Int(Int::Usize),
        )
    };
    let bytes = object(Form::List(Type::Int(Int::U8)), true, vec![]);
    has(proofs(vec![bytes], vec![size()]), &["cross-Packed"]);
    // The runtime has the proof about its own `Text`.
    let text = object(Form::String, true, vec![]);
    assert_eq!(proofs(vec![text], vec![size()]), None);
}

fn borrowing(sync: bool, methods: Vec<Function>) -> Object {
    Object {
        lifetimes: 1,
        ..object(Form::Hidden, sync, methods)
    }
}

/// `fn run(bytes: &[u8]) -> Own<'_>`
fn keeps(ok: Type) -> [Function; 1] {
    [Function {
        holds: true,
        loans: vec![Some(Arg::Param(0))],
        ..function(&["c", "run"], &[borrow(Type::Slice(1))], ok)
    }]
}

fn bytes_of() -> Object {
    Object {
        path: vec!["c".into(), "Bytes".into()],
        ..object(Form::List(Type::Int(Int::U8)), true, vec![])
    }
}

#[test]
fn a_value_that_borrows() {
    let all = [
        "cross-Packed",
        "cross-Single",
        "object-Shared",
        "retained-State",
    ];
    let own = || borrowing(true, vec![]);
    has(
        proofs(vec![own(), bytes_of()], keeps(Type::Object(0)).into()),
        &all,
    );
    // It ends before the use of what lent it, whatever the call does with it.
    let methods = vec![
        method("left", Receiver::Ref, &[], COUNT),
        method("next", Receiver::Mut, &[], COUNT),
        method("into_left", Receiver::Owned, &[], COUNT),
    ];
    let files = glue(vec![borrowing(true, methods)], vec![]).expect("the C functions");
    let text = |name: &str| {
        let all = files.iter().find(|it| it.0 == "c_c/src/of_own.rt");
        let (_, all) = all.expect("its functions");
        let at = all.find(&format!("fn c_Own_{name}(")).expect(name);
        all[at..].split("\n}\n").next().expect(name).to_string()
    };
    for (name, ends) in [
        ("left", "own.end(); hown.end();"),
        ("next", "it.put_back();"),
        ("into_left", "own.finish(); hown.end();"),
    ] {
        let text = text(name);
        let call = text.find(&format!("c::Own::{name}(")).expect("the call");
        assert!(text[call..].contains(ends), "{text}");
    }
}

/// What the runtime can't keep, or C can't have, is refused by its name.
#[test]
fn values_that_borrow_and_are_refused() {
    let why = |own: Object, functions: Vec<Function>| {
        glue(vec![own, bytes_of()], functions).expect_err("it has none")
    };
    let takes = |ty: Type| vec![function(&["c", "run"], &[ty], COUNT)];
    let optional = Type::Option(Box::new(Type::Object(0)));
    let own = || borrowing(true, vec![]);
    let error = why(own(), takes(optional.clone()));
    assert!(error.contains("an optional value that borrows"), "{error}");
    let error = why(own(), keeps(optional).into());
    assert!(error.contains("inside another value"), "{error}");
    let error = why(borrowing(false, vec![]), vec![]);
    assert!(error.contains("isn't `Sync`"), "{error}");
    let two = borrow(Type::Object(0));
    let two = match two {
        Type::Ref(_, it) => Type::Ref(Mutability::Mut, it),
        it => it,
    };
    let changed = two.clone();
    let both = vec![function(&["c", "run"], &[two.clone(), two], COUNT)];
    let error = why(own(), both);
    assert!(error.contains("changes two values that borrow"), "{error}");
    let [mut gives] = keeps(Type::Object(0));
    gives.params.push(Param {
        name: "p1".into(),
        ty: changed,
    });
    let error = glue(vec![own(), bytes_of()], vec![gives]).expect_err("it has none");
    assert!(error.contains("gives another that does"), "{error}");
    let own = Object {
        lifetimes: 2,
        ..own()
    };
    let error = why(own, vec![]);
    assert!(error.contains("more than one lifetime"), "{error}");
}

#[test]
fn composite_handle_inputs_stage_before_move() {
    let run = function(
        &["c", "run"],
        &[
            Type::Tuple(vec![Type::Object(0), COUNT]),
            Type::Option(Box::new(Type::Object(0))),
        ],
        COUNT,
    );
    let files = addon(vec![object(Form::Hidden, true, vec![])], vec![run]).expect("composite glue");
    let types = files
        .iter()
        .find(|it| it.0 == "c_node/src/types.rt")
        .unwrap();
    assert!(types.1.contains("pub fn taken_tuple_"), "{}", types.1);
    assert!(types.1.contains("pub fn taken_Option_"), "{}", types.1);
    let functions = files
        .iter()
        .find(|it| it.0 == "c_node/src/functions.rt")
        .unwrap();
    assert!(functions.1.contains("taken_tuple_"), "{}", functions.1);
    assert!(functions.1.contains("taken_Option_"), "{}", functions.1);
}

#[test]
fn composite_list_items_stage_before_move() {
    let item = Type::Tuple(vec![Type::Object(0), COUNT]);
    let mut list = object(Form::List(item), true, vec![]);
    list.path = vec!["c".into(), "Items".into()];
    let make = function(&["c", "make"], &[], Type::Object(1));
    let files = addon(vec![object(Form::Hidden, true, vec![]), list], vec![make])
        .expect("composite list glue");
    let types = files
        .iter()
        .find(|it| it.0 == "c_node/src/types.rt")
        .unwrap();
    assert!(types.1.contains("TakenList_tuple_"), "{}", types.1);
    assert!(types.1.contains("taken_tuple_"), "{}", types.1);
}

/// The runtime for Node has one pair of functions for a float, so glue has to call it by that name for a `MaybeNan` too.
#[test]
fn floats_of_javascript_that_may_be_nan() {
    let given = [Type::MaybeNanF32, Type::MaybeNanF64];
    let options = given.map(|it| Type::Option(Box::new(it)));
    let run = function(&["c", "run"], &options, options[0].clone());
    let files = addon(vec![], vec![run]).expect("the addon");
    let text: String = files.iter().map(|it| it.1.as_str()).collect();
    for it in ["take_f32(", "give_f32(", "take_f64("] {
        assert!(text.contains(it), "{it}\n{text}");
    }
    assert!(!text.contains("take_MaybeNan_") && !text.contains("give_MaybeNan_"));
}
