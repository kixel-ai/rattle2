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
    let api = Api {
        objects,
        functions,
        crates: vec!["c".into()],
        ..Api::default()
    };
    let mut sources = Sources::default();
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
    let files = files(&abi, &sources, &names, 0, false).expect("the C functions");
    let found = files
        .into_iter()
        .find(|it| it.0 == "c_c/proofs/Invariants.antt");
    found.map(|it| it.1)
}

/// It names exactly these, in its `use`, its types and its proofs, and what only a `Single` needs only with that.
#[track_caller]
fn has(text: Option<String>, wanted: &[&str]) {
    let text = text.expect("proofs");
    for it in ["cross-Packed", "cross-Single", "object-Shared"] {
        let count = if wanted.contains(&it) { 4 } else { 0 };
        let name = format!("ffi_runtime-{it}-is_parametric");
        assert_eq!(text.matches(&name).count(), count, "{it} in {text}");
    }
    let is_single = wanted.contains(&"cross-Single");
    assert_eq!(text.contains("length-map"), is_single, "{text}");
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
    assert_eq!(
        proofs(vec![object(Form::Hidden, true, methods)], vec![]),
        None
    );
}

#[test]
fn a_handle_that_calls_share() {
    let get = || vec![method("get", Receiver::Ref, &[], COUNT)];
    let all = ["cross-Packed", "cross-Single", "object-Shared"];
    has(
        proofs(vec![object(Form::Hidden, true, get())], vec![]),
        &all,
    );
    // Each call has the value alone.
    has(
        proofs(vec![object(Form::Hidden, false, get())], vec![]),
        &["cross-Packed"],
    );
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
    has(
        proofs(vec![bytes], vec![size()]),
        &["cross-Packed", "cross-Single", "object-Shared"],
    );
    // The runtime has the proof about its own `Text`.
    let text = object(Form::String, true, vec![]);
    has(
        proofs(vec![text], vec![size()]),
        &["cross-Single", "object-Shared"],
    );
}
