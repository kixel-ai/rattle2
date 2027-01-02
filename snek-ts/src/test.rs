use super::*;

#[test]
fn paths_ignore_generic_arguments_and_tuple_members() {
    assert_eq!(parts("Result<foo::Bar, baz::Error>"), ("types", "Result"));
    assert_ne!(qualified("Option<&m::T>"), qualified("Option<m::T>"));
    assert_ne!(qualified("Option<[u8]>"), qualified("Option<u8>"));
    assert_eq!(qualified("Vec<[u8; 4]>"), "Vec_Array_u8_4");
    assert_eq!(
        qualified("([[u8; 4]], [u8])"),
        "Tuple_Slice_Array_u8_4_Slice_u8"
    );
    assert_eq!(qualified("[[u8; 4]; 2]"), "Array_Array_u8_4_2");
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
    let types = [Type::Number(TypedArray::Uint8), list(), list(), list()];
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
        parameters: vec![Parameter::Value(0, Access::Take)],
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
fn nullable_parameters_emit_nullable_types() {
    let function = Function {
        export: "demo::take",
        call: "take",
        parameters: vec![Parameter::Nullable(0, Access::Read)],
        result: 0,
        is_async: false,
    };
    let text = generate(&["Handle".into()], &[Type::Hidden], [function])
        .expect("a nullable function")
        .0;
    assert!(text.contains("arg0: Handle | null"), "{text}");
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
            Type::Number(TypedArray::Uint8),
            Type::Number(TypedArray::BigUint64),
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
        assert!(out.contains("\"split\"(value: Vec_u64): BigUint64Array;"));
        assert!(!out.contains("readonly Vec:"));
    }
}

#[test]
fn a_fixed_size_array_is_a_typed_array() {
    let mut names: Vec<String> = TypedArray::ALL
        .map(|it| format!("[{}; 4]", it.name()))
        .into();
    let mut types: Vec<Type> = TypedArray::ALL.map(Type::Array).into();
    let fields = (0..types.len()).map(|at| (None, at)).collect();
    names.extend(["t::Held", "t::Uint8Array"].map(String::from));
    types.push(Type::Struct(Variant { tag: "", fields }, true));
    // A type of Rattle's with the name of one of JavaScript's.
    types.push(Type::Hidden);
    let functions = (0..TypedArray::ALL.len()).map(|of| Function {
        export: "t::same",
        call: TypedArray::ALL[of].name(),
        parameters: vec![Parameter::Value(of, Access::Take)],
        result: of,
        is_async: false,
    });
    let (out, _) = generate(&names, &types, functions).unwrap();
    for (at, it) in TypedArray::ALL
        .map(TypedArray::name)
        .into_iter()
        .enumerate()
    {
        assert!(
            out.contains(&format!("\"{it}\"(arg0: {it}): {it};")),
            "{out}"
        );
        assert!(out.contains(&format!("readonly \"_{at}\": {it};")), "{out}");
    }
    assert!(!out.contains("interface Uint8Array "));
    assert!(out.contains("interface t_Uint8Array extends Owned"));
}

/// Every kind of element with what a list of it takes and gives. Only bytes have `bytes` besides.
#[test]
fn a_list_of_fixed_width_numbers_is_a_typed_array() {
    let integer = |bits, is_signed| Type::integer(bits, is_signed, false).unwrap();
    let word = |is_signed| Type::integer(64, is_signed, true).unwrap();
    let all = [
        ("i8", integer(8, true), "number", "Int8Array"),
        ("u8", integer(8, false), "number", "Uint8Array"),
        ("i16", integer(16, true), "number", "Int16Array"),
        ("u16", integer(16, false), "number", "Uint16Array"),
        ("i32", integer(32, true), "number", "Int32Array"),
        ("u32", integer(32, false), "number", "Uint32Array"),
        ("i64", integer(64, true), "bigint", "BigInt64Array"),
        ("u64", integer(64, false), "bigint", "BigUint64Array"),
        (
            "f32",
            Type::Number(TypedArray::Float32),
            "number",
            "Float32Array",
        ),
        (
            "f64",
            Type::Number(TypedArray::Float64),
            "number",
            "Float64Array",
        ),
        ("isize", word(true), "bigint", "I64[]"),
        ("usize", word(false), "bigint", "U64[]"),
        ("i128", integer(128, true), "bigint", "I128[]"),
        ("u128", integer(128, false), "bigint", "U128[]"),
        ("bool", Type::Bool, "boolean", "boolean[]"),
    ];
    let (mut names, mut types, mut wanted) = (Vec::new(), Vec::new(), Vec::new());
    for (name, ty, takes, gives) in all {
        names.extend([name.to_string(), format!("Vec<{name}>")]);
        types.push(ty);
        types.push(Type::List {
            element: types.len() - 1,
            text: false,
            can_make: true,
            can_split: true,
        });
        wanted.push((name, takes, gives));
    }
    let (out, _) = generate(&names, &types, []).unwrap();
    for (name, takes, gives) in wanted {
        let list = format!("Vec_{name}");
        for line in [
            format!("\"make\"(values: Iterable<{takes}>): {list};"),
            format!("\"split\"(value: {list}): {gives};"),
        ] {
            assert!(out.contains(&line), "no {line} in {out}");
        }
        let bytes = format!("\"bytes\"(value: {list}): Uint8Array;");
        assert_eq!(out.contains(&bytes), name == "u8", "{name}");
    }
    assert!(out.contains("copyOut(value: Owned): Field[] | NumericArray;"));
    assert!(Type::integer(24, false, false).is_err());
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
        Type::Number(TypedArray::Uint8),
        list(0),
        Type::Number(TypedArray::BigUint64),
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
            Type::integer(bits, false, false).unwrap(),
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
            parameters: vec![
                Parameter::Value(0, Access::Take),
                Parameter::Region(3, Access::Read),
            ],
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

/// Each is the same in TypeScript, and only the runtime tells them apart.
#[test]
fn what_is_declared_says_what_becomes_of_a_handle_and_how_long_an_array_is() {
    let declared = |array: &str, handle, region| {
        let names = [array, "demo::Cache", "[u8]", "()"].map(String::from);
        let fields = vec![(Some("key"), 0)];
        let types = [
            Type::Array(TypedArray::Uint8),
            Type::Struct(Variant { tag: "", fields }, true),
            Type::Undeclared,
            Type::Unit,
        ];
        let function = Function {
            export: "demo::run",
            call: "run",
            parameters: vec![
                Parameter::Value(0, Access::Take),
                Parameter::Value(1, handle),
                Parameter::Region(2, region),
            ],
            result: 0,
            is_async: false,
        };
        let (_, bindings) = generate(&names, &types, [function]).expect("bindings");
        bindings.declared()
    };
    let base = declared("[u8; 16]", Access::Read, Access::Read);
    let run = "Api.demo.run";
    assert!(
        base[run].ends_with("// arg0: [u8; 16], arg1: &, arg2: [u8], result: [u8; 16]"),
        "{}",
        base[run]
    );
    let changed = |other: &BTreeMap<String, String>| -> Vec<String> {
        let names = base.keys().filter(|it| base[*it] != other[*it]);
        names.cloned().collect()
    };
    let longer = declared("[u8; 32]", Access::Read, Access::Read);
    let all = ["Api.demo.Cache.make", "Api.demo.Cache.split", run];
    assert_eq!(changed(&longer), all);
    for (handle, region) in [
        (Access::Take, Access::Read),
        (Access::Change, Access::Read),
        (Access::Read, Access::Change),
    ] {
        assert_eq!(changed(&declared("[u8; 16]", handle, region)), [run]);
    }
}

#[test]
fn stripped_code_keeps_its_lines() {
    let source = "// Why.\n\nexport function f(a) {\n\t/** What. */\n\t/* Two\n\t * lines. */\n\treturn a + `// ${a}`; // kept\n}\n\
        \tawait import(/* webpackIgnore: true */ fs);\n\t/* a */ f(1);\n/* a */ f(2); /* b */\n";
    assert_eq!(
        stripped(source).unwrap(),
        "export function f(a) {\nreturn a + `// ${a}`; // kept\n}\nawait import(/* webpackIgnore: true */ fs);\n/* a */ f(1);\n/* a */ f(2); /* b */\n"
    );
}

#[test]
fn what_spans_lines_is_not_stripped() {
    for (source, why) in [
        ("f(`a\n  b`);", "line 1: a string of several lines"),
        ("f('a\\\n  b');", "line 1: a string of several lines"),
        ("f(\"a\\\n  b\");", "line 1: a string of several lines"),
        ("f('unclosed", "line 1: a string of several lines"),
        ("f(`a ${1 +\n 2}`);", "line 1: a string of several lines"),
        (
            "f(`a ${1 // comment\n}`);",
            "line 1: a string of several lines",
        ),
        (
            "f(`a ${1 /* unclosed\n */}`);",
            "line 1: a comment of several lines after code",
        ),
        (
            "f(1); /* a\n  b */",
            "line 1: a comment of several lines after code",
        ),
        (
            "/* a */ f(1); /* b\n  c */",
            "line 1: a comment of several lines after code",
        ),
        (
            "/* a\n  b */ f(1);",
            "line 2: code after a comment of several lines",
        ),
        ("/* a\n  b", "a comment without an end"),
        ("/*/\n  still comment", "a comment without an end"),
        ("const r = /unclosed", "line 1: a regex of several lines"),
        ("const r = /[a/b", "line 1: a regex of several lines"),
    ] {
        let error = stripped(source).unwrap_err();
        assert!(error.starts_with(why), "{source:?}: {error}");
    }
}

#[test]
fn stripped_handles_nested_quotes_escapes_templates_regexes_and_comments() {
    let lines = [
        r#"const a = "/* ` // ' \" \\";"#,
        r#"const b = '/* ` // " \' \\';"#,
        r#"const c = `/* ' " // \` ${"/* `"} ${`inner ${/* ` */ 1}`} end`;"#,
        r#"const d = { x: 1 }; const e = `brace ${{ a: "/*" }.a}`; // don't use `foo` or /* or \"#,
        r#"const r1 = /`\/\*'["/]/g;"#,
        r#"if (ok) /foo`/*bar/.test(a);"#,
        r#"const div = (a + b) / c; // `/*"#,
        r#"const prop = obj.return / 2 + x++ / 3;"#,
        r#"const half = of / 2;"#,
        r#"const wrapped = total"#,
        r#"/ stride;"#,
        r#"return /['"`/*]/i;"#,
        r#"export default /foo`/*bar/g;"#,
        r#"f(1); /* ` ' " // */"#,
    ];
    let source = lines
        .iter()
        .map(|it| format!("\t{it}\n"))
        .collect::<String>();
    let expected = lines.iter().map(|it| format!("{it}\n")).collect::<String>();
    assert_eq!(stripped(&source).unwrap(), expected);
    assert!(stripped(SHARED).is_ok());
}
