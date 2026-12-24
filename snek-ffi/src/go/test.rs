//! What Go has no binding for has to be refused, and named. That what it does have is right, only calls can show: see
//! `snek-ffi/test.sh`.

use super::files;
use crate::abi::Abi;
use crate::ir::{Api, Arg, Collection, Int, Mutability, Receiver, Type};
use std::path::Path;

/// `slab`, which Go has whole.
fn slab() -> Api {
    let library =
        crate::read(Path::new("../rattle/slab")).unwrap_or_else(|error| panic!("{error}"));
    library.api
}

fn method<'a>(api: &'a mut Api, name: &str) -> &'a mut crate::ir::Function {
    let mut all = api.objects.iter_mut().flat_map(|it| &mut it.methods);
    all.find(|it| it.name() == name).expect(name)
}

fn written(api: &Api) -> Result<crate::Files, String> {
    files(&Abi::new(api, "slab")?)
}

/// What Go says of `slab` after `change`.
fn refused(change: impl FnOnce(&mut Api)) -> String {
    let mut api = slab();
    change(&mut api);
    written(&api).expect_err("Go has no binding for this")
}

#[test]
fn whole_crates() {
    for name in ["moq_wire", "slab"] {
        let library = crate::read(&Path::new("../rattle").join(name));
        let files = library.and_then(|it| crate::go_files(&it));
        assert_eq!(
            files
                .unwrap_or_else(|error| panic!("{name}: {error}"))
                .len(),
            4
        );
    }
}

#[test]
fn types() {
    let bytes = || Box::new(Type::Slice);
    for (ty, named) in [
        (Type::U128, "`u128`"),
        (Type::F64, "`f64`"),
        (Type::Tuple(vec![Type::Bool, Type::Bool]), "a tuple"),
        (
            Type::List(Collection::Array(2), Box::new(Type::Int(Int::U32))),
            "an array",
        ),
        (
            Type::Option(Box::new(Type::Option(Box::new(Type::Bool)))),
            "an `Option` of an `Option`",
        ),
        (Type::Ref(Mutability::Mut, bytes()), "a borrow of this type"),
        (
            Type::List(Collection::Vec, Box::new(Type::Object(0))),
            "an object inside of another value",
        ),
    ] {
        let error = refused(|api| api.functions[0].params[0].ty = ty);
        assert!(error.contains(named), "{named}: {error}");
        assert!(
            error.contains("slab::") || error.contains("`slab_"),
            "{error}"
        );
    }
}

#[test]
fn objects() {
    let error = refused(|api| api.objects[0].sync = false);
    assert!(error.contains("isn't `Send` and `Sync`"), "{error}");
    let error = refused(|api| api.objects[0].lifetimes = 1);
    assert!(error.contains("a type that borrows"), "{error}");
}

/// cgo would look for pointers beside those bytes.
#[test]
fn bytes_inside() {
    let record = crate::ir::Record {
        path: vec!["slab".into(), "Page".into()],
        docs: String::new(),
        fields: vec![crate::ir::Field {
            name: "bytes".into(),
            docs: String::new(),
            ty: Type::Vec,
        }],
        tuple: false,
        methods: Vec::new(),
        traits: Default::default(),
        opaque: None,
    };
    for ty in [Type::Record(0), Type::Option(Box::new(Type::Record(0)))] {
        let error = refused(|api| {
            api.records.push(record.clone());
            api.functions[0].params[0].ty = ty;
        });
        assert!(error.contains("a struct with bytes in it"), "{error}");
    }
}

/// What a call takes is gone, also if it fails or lends something.
#[test]
fn taken() {
    let mut api = slab();
    let release = method(&mut api, "release");
    release.err = Some(Type::Enum(0));
    release.loans.push(Default::default());
    let chunk = method(&mut api, "chunk");
    chunk.params[0].ty = Type::Object(4);
    assert!(!api.objects[4].copy);
    api.enums.push(crate::ir::Enum {
        path: vec!["slab".into(), "Error".into()],
        docs: String::new(),
        variants: vec![crate::ir::Variant {
            name: "Gone".into(),
            docs: String::new(),
            discriminant: 0,
            fields: Vec::new(),
            tuple: false,
        }],
        methods: Vec::new(),
        traits: Default::default(),
    });
    let files = written(&api).unwrap_or_else(|error| panic!("{error}"));
    let code = &files[0].1;
    for (start, ends, then) in [
        ("StreamSlab) Release(", "piece.h.end_()", "if !is_ok {"),
        ("Cache) Chunk(", "id.h.end_()", "return nil, nil"),
    ] {
        let body = code.split(start).nth(1).expect(start);
        let body = body.split("\n}\n").next().expect("its end");
        let at = |it: &str| body.find(it).unwrap_or_else(|| panic!("no {it} in {body}"));
        assert!(at("C.slab_") < at(ends) && at(ends) < at(then), "{body}");
    }
}

/// A borrow of what isn't `self`, or that a call takes, would point at freed memory.
#[test]
fn borrows() {
    let chunk = |api: &mut Api, change: fn(&mut crate::ir::Function)| {
        change(method(api, "chunk"));
    };
    for change in [
        (|it| it.loans[0].lenders = vec![Arg::Param(0)]) as fn(&mut crate::ir::Function),
        |it| it.loans[0].lenders.push(Arg::Param(0)),
        |it| it.receiver = Some(Receiver::Owned),
        |it| it.ok = Type::Ref(Mutability::Not, Box::new(Type::Str)),
    ] {
        let error = refused(|api| chunk(api, change));
        assert!(error.contains("slab::Cache::chunk"), "{error}");
        assert!(error.contains("borrow"), "{error}");
    }
    let error = refused(|api| chunk(api, |it| it.holds = true));
    assert!(error.contains("keeps a borrow"), "{error}");
}

#[test]
fn one_name_for_two() {
    let error = refused(|api| {
        let methods = &mut api.objects[0].methods;
        let mut again = methods
            .iter()
            .find(|it| it.name() == "used")
            .expect("`used`")
            .clone();
        *again.path.last_mut().expect("a name") = "Used".into();
        methods.push(again);
    });
    assert!(
        error.contains("would both be `Cache.Used` in Go"),
        "{error}"
    );
}
