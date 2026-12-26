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
fn every_list_layout_has_its_own_binding() {
    let names = ["u8", "Vec<u8>", "Vec<u8>", "Vec<u8>"].map(String::from);
    let list = || Type::List {
        element: 0,
        text: false,
        can_make: true,
        can_split: true,
    };
    let types = [Type::Integer(8, false), list(), list(), list()];
    let (out, bindings) = generate(&names, &types, []).unwrap();
    let tree = serde_json::to_value(bindings).unwrap();
    for (index, name) in [(1, "Vec_u8"), (2, "Vec_u8_2"), (3, "Vec_u8_3")] {
        assert_eq!(
            tree["types"][name]["make"],
            serde_json::json!(["copyIn", index])
        );
        assert!(out.contains(&format!("readonly {name}:")));
        assert!(out.contains(&format!("\"make\"(values: Iterable<number>): {name};")));
        assert!(out.contains(&format!("\"split\"(value: {name}): T0[];")));
    }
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
        assert!(!out.contains("readonly Vec:"));
    }
}
