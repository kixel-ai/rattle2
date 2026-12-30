use super::*;
use crate::ir::{Access, Api, AsyncFunction, Closure, Function, Type};

#[test]
fn nodiscard_with_msvc_language_version() {
    let api = Api::default();
    let text = header(&Abi::new(&api, "test").unwrap()).text;
    let (guard, _) = text
        .split_once("\n#define TEST_MUST_USE [[nodiscard]]")
        .unwrap();
    let guard = guard.lines().last().unwrap();
    assert!(
        guard.contains("|| (defined(_MSVC_LANG) && _MSVC_LANG >= 201703L)"),
        "{guard}"
    );
}

#[test]
fn async_contract_has_a_task_and_callback_once() {
    let function = Function {
        path: vec!["test".into(), "run".into()],
        docs: String::new(),
        receiver: None,
        params: Vec::new(),
        ok: Type::Unit,
        err: None,
        holds: false,
        rebuilds: false,
        total: true,
        no_foreign_callback: true,
        no_block: true,
        loans: vec![None],
        access: Access::Call,
    };
    let api = Api {
        async_functions: vec![AsyncFunction {
            function,
            callback: Closure {
                is_mut: false,
                params: vec![Type::Bool, Type::Bool, Type::Bool],
                ok: Type::Unit,
                err: None,
            },
        }],
        crates: vec!["test".into()],
        ..Api::default()
    };
    let text = header(&Abi::new(&api, "test").unwrap()).text;
    assert!(text.contains("typedef struct test_task test_task;"));
    assert!(text.contains("typedef void (*test_run_async_callback)(void *user_data, bool cancelled, bool error, bool value);"));
    assert!(
        text.contains(
            "test_task *test_run_async(test_run_async_callback callback, void *user_data);"
        )
    );
}

/// The API of `slab`, which has records, handles and borrows.
fn slab() -> Api {
    let folder = std::path::Path::new("../rattle/slab");
    crate::read(folder, crate::Caller::C).unwrap().api
}

/// The contracts of C and of Node.
fn contracts(api: &Api) -> [u64; 2] {
    let abi = Abi::new(api, "slab").unwrap();
    [contract_hash(&abi), native_contract_hash(&abi)]
}

#[test]
fn documentation_is_no_part_of_the_contract() {
    let mut api = slab();
    let before = contracts(&api);
    api.objects[0].docs += " More.";
    api.objects[0].methods[0].docs += " More.";
    api.functions[0].docs += " More.";
    assert_eq!(contracts(&api), before);
}

#[test]
fn whatever_changes_the_abi_changes_the_contract() {
    let before = contracts(&slab());
    let changes: [fn(&mut Api); 4] = [
        |api| {
            api.objects[0].methods.pop();
        },
        |api| api.objects[0].sync = !api.objects[0].sync,
        |api| api.functions[0].ok = Type::Bool,
        |api| api.functions[0].path.last_mut().unwrap().push('x'),
    ];
    for (n, change) in changes.into_iter().enumerate() {
        let mut api = slab();
        change(&mut api);
        let after = contracts(&api);
        assert!(after[0] != before[0] && after[1] != before[1], "change {n}");
    }
}

#[test]
fn the_header_refers_to_the_witness_of_its_contract() {
    let api = slab();
    let made = header(&Abi::new(&api, "slab").unwrap());
    let witness = format!("slab_abi_{:016x}", made.contract);
    assert!(made.text.contains(&format!("void {witness}(void);")));
    assert!(made.text.contains(&format!("= &{witness};")));
}

/// A crate's own name is refused if the header declares it for the runtime or for a borrow, as C would have it twice.
#[test]
fn names_that_the_header_has() {
    let folder = std::path::Path::new("../rattle/lent");
    let library = crate::read(folder, crate::Caller::C).expect("a library");
    for name in [
        "hold",
        "hold_ptr",
        "Bytes_ref_is_some",
        "Bytes_ref_len",
        "Bytes_ref_hold",
        "Bytes_mut_hold",
        "Vec_Mark_ref_len",
        "Tally_ref_is_some",
        "Tally_callback_check",
    ] {
        let mut api = library.api.clone();
        let marked = api.functions.iter().find(|it| it.name() == "marked");
        let mut own = marked.expect("marked").clone();
        *own.path.last_mut().expect("a name") = name.into();
        api.functions.push(own);
        let error = Abi::new(&api, "lent").err().expect(name);
        assert!(
            error.ends_with(&format!("would both be `lent_{name}` in C")),
            "{error}"
        );
    }
}
