use super::*;

#[test]
fn paths_ignore_generic_arguments_and_tuple_members() {
    assert_eq!(parts("Result<foo::Bar, baz::Error>"), ("types", "Result"));
    assert_ne!(qualified("Option<&m::T>"), qualified("Option<m::T>"));
    assert_ne!(qualified("Option<[u8]>"), qualified("Option<u8>"));
    assert_eq!(parts("Option<foo::Bar>"), ("types", "Option"));
    assert_eq!(parts("foo::Map<bar::Key>"), ("foo", "Map"));
    assert_eq!(parts("(foo::Bar, baz::Qux)"), ("types", "Tuple"));
}

#[test]
fn duplicate_qualified_names_fail_closed() {
    let names = ["u8", "Vec<u8>", "Vec<u8>", "Vec<u8>"].map(String::from);
    let list = || Type::List {
        element: 0,
        text: false,
        can_make: true,
        can_split: true,
    };
    let types = [Type::Integer(8, false), list(), list(), list()];
    assert!(
        matches!(generate(&names, &types, []), Err(error) if error.contains("duplicate TypeScript name Vec_u8"))
    );
}

/// Its promise takes a signal last, which no web function has.
#[test]
fn an_async_function_takes_a_signal() {
    let function = |is_async| Function {
        export: "demo::run",
        call: "run",
        parameters: vec![Parameter::Value(0)],
        result: 0,
        is_async,
    };
    let made = |is_async| {
        let made = generate(&["bool".into()], &[Type::Bool], [function(is_async)]);
        made.expect("a function").0
    };
    let text = made(true);
    let own = "(arg0: boolean, signal?: AbortSignal): Promise<boolean>;";
    assert!(text.contains(own), "{text}");
    assert!(!made(false).contains("AbortSignal"));
}

#[test]
fn refuses_an_export_that_would_overwrite_a_helper() {
    let ty = Type::Struct(
        Variant {
            tag: "",
            fields: vec![],
        },
        true,
    );
    let function = Function {
        export: "demo::impl-Item::make",
        call: "Item::make",
        parameters: vec![],
        result: 0,
        is_async: false,
    };
    assert!(
        matches!(generate(&["demo::Item".into()], &[ty], [function]), Err(e) if e.contains("demo.Item.make"))
    );
}

#[test]
fn qualified_names_survive_a_different_export_order() {
    let list = |element| Type::List {
        element,
        text: false,
        can_make: true,
        can_split: true,
    };
    for reversed in [false, true] {
        let mut names = ["u8", "u64", "Vec<u8>", "Vec<u64>"].map(String::from);
        let mut types = [
            Type::Integer(8, false),
            Type::Integer(64, false),
            list(0),
            list(1),
        ];
        if reversed {
            names.swap(2, 3);
            types.swap(2, 3);
        }
        let (out, _) = generate(&names, &types, []).unwrap();
        assert!(out.contains("\"make\"(values: Iterable<number>): Vec_u8;"));
        assert!(out.contains("\"make\"(values: Iterable<bigint>): Vec_u64;"));
        assert!(out.contains("\"split\"(value: Vec_u64): U64[];"));
        assert!(!out.contains("readonly Vec:"));
    }
}

#[test]
fn a_later_export_renames_nothing() {
    let list = |element| Type::List {
        element,
        text: false,
        can_make: true,
        can_split: true,
    };
    let names = ["u8", "Vec<u8>", "u64", "Vec<u64>"].map(String::from);
    let types = [
        Type::Integer(8, false),
        list(0),
        Type::Integer(64, false),
        list(2),
    ];
    let (before, old) = generate(&names[..2], &types[..2], []).unwrap();
    let (after, new) = generate(&names, &types, []).unwrap();
    let declared = |text: &str| -> Vec<String> {
        let lines = text.lines().filter(|it| it.contains("Vec_u8"));
        lines.map(String::from).collect()
    };
    assert!(!declared(&before).is_empty());
    assert_eq!(declared(&before), declared(&after));

    let path = |it| serde_json::to_value(it).unwrap()["types"]["Vec_u8"].clone();
    let (old, new) = (path(old), path(new));
    assert!(old.is_object());
    assert_eq!(old, new);
}

/// Both are a `number`, and the runtime refuses what the narrower one can't have.
#[test]
fn what_is_declared_has_the_width_of_each_number() {
    let declared = |bits, name: &str| {
        let types = [
            Type::Integer(bits, false),
            Type::List {
                element: 0,
                text: false,
                can_make: true,
                can_split: true,
            },
            Type::Struct(
                Variant {
                    tag: "",
                    fields: vec![(Some("size"), 0)],
                },
                true,
            ),
            Type::Undeclared,
            Type::Unit,
        ];
        let names = [
            name.to_owned(),
            "demo::List".into(),
            "demo::Item".into(),
            format!("[{name}]"),
            "()".into(),
        ];
        let function = Function {
            export: "demo::run",
            call: "run",
            parameters: vec![Parameter::Value(0), Parameter::Region(3)],
            result: 4,
            is_async: false,
        };
        let (_, bindings) = generate(&names, &types, [function]).expect("bindings");
        bindings.declared()
    };
    let (wide, narrow) = (declared(32, "u32"), declared(16, "u16"));
    let changed: Vec<_> = wide.keys().filter(|it| wide[*it] != narrow[*it]).collect();
    assert_eq!(
        changed,
        [
            "Api.demo.Item.make",
            "Api.demo.Item.split",
            "Api.demo.List.make",
            "Api.demo.List.split",
            "Api.demo.run"
        ]
    );
    assert_eq!(
        narrow["Api.demo.run"],
        "(arg0: number, arg1: Region): null // arg0: u16, arg1: [u16]"
    );
}
