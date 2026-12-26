//! What has no C form and is refused by name, and which facts the glue takes away. The replay checks what crosses.

use super::*;
use std::rc::Rc;

/// A type that hides its fields, with these marks.
fn opaque(name: &str, marks: &str) -> Named {
    let has = |mark: &str| marks.split(' ').any(|it| it == mark);
    let is_borrowing = has("borrows");
    Named {
        path: format!("c::{name}"),
        module: None,
        name: name.into(),
        docs: Vec::new(),
        variant_docs: Vec::new(),
        lifetimes: is_borrowing.then(|| "'a".to_string()).into_iter().collect(),
        kind: Rc::new(Kind::Opaque(None)),
        is_enum: false,
        numbers: Vec::new(),
        is_copy: has("copy"),
        is_send: !has("unsent"),
        is_sync: !has("unsent") && !has("unsync"),
        is_eq: has("eq"),
        is_hash: has("eq") && !has("unhashed"),
        room: has("copy").then_some((8, 4)),
    }
}

fn types() -> Vec<Named> {
    vec![
        opaque("Page", ""),
        opaque("Cell", "unsync"),
        opaque("Tail", "borrows"),
        opaque("Word", "borrows copy"),
        opaque("Mark", "copy"),
        opaque("Id", "copy eq"),
        opaque("Own", "copy eq unhashed"),
    ]
}

#[test]
fn a_struct_without_fields() {
    let mut empty = opaque("Empty", "copy");
    empty.kind = Rc::new(Kind::Value(api::Value {
        variants: vec![(String::new(), Shape::Unit, Vec::new())],
        order: None,
        traits: api::Traits {
            clone: true,
            debug: true,
            partial_eq: true,
            eq: true,
            hash: true,
        },
    }));
    let made = api::Api {
        functions: Vec::new(),
        types: vec![empty],
        conversions: Vec::new(),
    };
    let refused = convert("c", &made, &HashMap::new()).err();
    assert!(
        refused.is_some_and(|it| it.contains("`Empty` has no fields")),
        "C has no such struct"
    );
}

/// A type as a signature has it.
fn parsed(text: &str) -> Result<Surface> {
    let mut paths = rattle_fixtures::Paths::default();
    for it in types() {
        paths.add(&it.path, it.lifetimes.len());
    }
    Surface::read(&paths.read(text, &[])?, None)
}

fn read(text: &str) -> Surface {
    parsed(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// The API of one function, `on TYPE RECEIVER; NAME: TYPE, ...; RESULT`, whose MIR never waits.
fn api_of(receiver: &str, params: &[&str], result: &str) -> Result<Api> {
    api_with(receiver, params, result, EffectFlags::NONE)
}

/// The same, of one whose MIR may do this.
fn api_with(receiver: &str, params: &[&str], result: &str, effects: EffectFlags) -> Result<Api> {
    let receiver = (!receiver.is_empty()).then(|| read(receiver));
    let owner = receiver.as_ref().map(|it| match it {
        Surface::Reference { target, .. } => (**target).clone(),
        it => it.clone(),
    });
    let made = api::Api {
        functions: vec![api::Function {
            path: "c::f".into(),
            module: None,
            name: "f".into(),
            docs: Vec::new(),
            owner,
            receiver,
            parameters: (params.iter().enumerate())
                .map(|(n, it)| (format!("p{n}"), read(it)))
                .collect(),
            result: read(result),
            is_total: true,
        }],
        types: types(),
        conversions: Vec::new(),
    };
    convert("c", &made, &HashMap::from([("c::f", effects)]))
}

fn collected(receiver: &str, params: &[&str], result: &str) -> Result<Function> {
    let api = api_of(receiver, params, result)?;
    let mut all = api.all().map(|(_, it)| it.clone());
    all.find(|it| it.access == Access::Call)
        .ok_or("no function".into())
}

/// What the glue adds to a type of the API that `param` needs.
fn added(param: &str, name: &str) -> Vec<String> {
    let api = api_of("", &[param], "()").unwrap_or_else(|error| panic!("{error}"));
    let all = api.all().filter(|it| it.1.path[1] == name);
    all.map(|it| it.1.name().to_string()).collect()
}

#[track_caller]
fn refuses(receiver: &str, params: &[&str], result: &str, why: &str) {
    match collected(receiver, params, result) {
        Ok(it) => panic!("{it:?}"),
        Err(error) => assert!(error.contains(why), "{error}"),
    }
}

#[test]
fn what_c_has_no_form_of() {
    refuses("", &["()"], "()", "C has no `()` to pass");
    refuses("", &["Vec<()>"], "()", "C has no value for a `()` in it");
    let nested = "it has a reference inside another type";
    refuses("", &["Vec<&[u8]>"], "()", nested);
    refuses(
        "",
        &["Option<&mut Vec<u8>>"],
        "()",
        "C has no optional `&mut`",
    );
    refuses(
        "",
        &["Option<&Mark>"],
        "()",
        "C has no optional borrow of a plain value",
    );
    for result in ["Option<&Mark>", "(Option<&Mark>, u8)"] {
        let why = "C has no optional borrow of a plain value";
        refuses("&Page", &[], result, why);
    }
    refuses(
        "",
        &["Vec<Tail<'_>>"],
        "()",
        "it has Tail, which borrows, inside another type",
    );
    refuses(
        "",
        &["Vec<Cell>"],
        "()",
        "c::Vec_Cell::get: it borrows Cell, which isn't `Sync`",
    );
    refuses(
        "",
        &["[Page; 13]"],
        "()",
        "C has no Array_Page_13, of so many parts",
    );
    refuses(
        "",
        &["Missing"],
        "()",
        "Missing isn't one of the crate's types",
    );
    let gives = "&mut (dyn FnMut(&[u8]) + Unconditional + Drop)";
    refuses("", &[gives], "()", "its callback takes or gives");
}

/// A borrow of a list or of text only has the address of its items, so neither may reach the glue as a `&Vec<T>` or a `&String`.
#[test]
fn a_borrow_of_what_owns_items() {
    for (text, better) in [
        ("&Vec<u8>", "a `&[u8]`"),
        ("Option<&Vec<u8>>", "a `&[u8]`"),
        ("&String", "a `&str`"),
        ("Option<&String>", "a `&str`"),
    ] {
        let error = parsed(text).err();
        assert!(
            error.is_some_and(|it| it.contains(better)),
            "{text} isn't refused"
        );
    }
}

/// What borrows with a field keeps what lent it, so there has to be a borrow in it.
#[test]
fn a_field_that_may_borrow() {
    let made = api::Api {
        functions: Vec::new(),
        types: Vec::new(),
        conversions: Vec::new(),
    };
    let mut collector = Collector {
        name: "c",
        made: &made,
        types: HashMap::new(),
        api: Api::default(),
    };
    let mut check = |field: &str| {
        let ty = collector.ty(&read(field)).expect("a type");
        collector.check_part(&ty, true)
    };
    assert_eq!(check("&'a [u8]"), Ok(()));
    for field in ["Option<&'a [u8]>", "Option<&'a str>"] {
        assert_eq!(
            check(field),
            Err("C has no optional borrow in a field".into())
        );
    }
}

/// A list that is borrowed, and a callback that gets a handle, have one now.
#[test]
fn what_c_has_a_form_of() {
    for param in [
        "&[Page]",
        "&mut [Page]",
        "Option<Page>",
        "Option<&str>",
        "&mut (dyn FnMut(Page) + Unconditional + Drop)",
        // The compiler gives it the lifetime that this leaves out.
        "Tail",
    ] {
        collected("", &[param], "()").unwrap_or_else(|error| panic!("{param}: {error}"));
    }
}

/// A tuple tells an empty `Option` from another variant only where null would be both.
#[test]
fn the_lone_field_of_a_variant() {
    let taken = |ty: Type| {
        let field = Field {
            name: "0".into(),
            docs: String::new(),
            ty: Type::Option(Box::new(ty)),
        };
        let proven = Variant {
            name: "Proven".into(),
            docs: String::new(),
            fields: vec![field.clone()],
            discriminant: 0,
            tuple: true,
        };
        let api = api_of("", &["Page"], "()").unwrap_or_else(|error| panic!("{error}"));
        let all = shape(&api, &Type::Object(0), Some(&proven), &[field]).expect("a shape");
        all[2].ok.clone()
    };
    let some = |ty: Type| Type::Option(Box::new(ty));
    let [plain, page] = [Type::Int(Int::U64), Type::Object(0)];
    assert_eq!(taken(plain.clone()), some(some(plain)));
    assert_eq!(taken(page.clone()), some(Type::Tuple(vec![some(page)])));
}

/// `==` and a hash only where Rattle derives them, and never of a float. A hash of the crate's own leaves the `==`.
#[test]
fn what_is_compared() {
    let has = |param: &str, name: &str| {
        let all = added(param, name);
        let has = |it: &str| all.iter().any(|own| own == it);
        assert_eq!(has("eq"), has("hash"));
        has("eq")
    };
    assert!(has("Id", "Id") && !has("Mark", "Mark") && !has("Page", "Page"));
    assert!(has("Vec<Id>", "Vec_Id") && !has("Vec<Mark>", "Vec_Mark"));
    assert!(has("Vec<u8>", "Bytes") && has("String", "String"));
    assert!(!has("Vec<f32>", "Vec_f32"));
    for (param, name) in [("Own", "Own"), ("Vec<Own>", "Vec_Own")] {
        let all = added(param, name);
        assert!(all.contains(&"eq".into()) && !all.contains(&"hash".into()));
    }
}

/// Rattle aligns 128 bits to 16 bytes, and Rust to only 8 on some targets, so a list of these moves its items to a new block.
#[test]
fn a_list_that_is_rebuilt() {
    let rebuilds = |params: &[&str], result: &str| {
        let it = collected("", params, result).unwrap_or_else(|error| panic!("{error}"));
        it.rebuilds
    };
    for (item, is_rebuilt) in [("u64", false), ("u128", true), ("i128", true)] {
        let list = format!("Vec<{item}>");
        assert_eq!(rebuilds(&[&list], "()"), is_rebuilt, "taking {list}");
        assert_eq!(rebuilds(&[], &list), is_rebuilt, "giving {list}");
    }
}

#[test]
fn what_every_list_has() {
    assert_eq!(added("Vec<f32>", "Vec_f32"), ["zeroed", "clone"]);
    // No page can be cloned.
    assert_eq!(
        added("Vec<Page>", "Vec_Page"),
        ["new", "push", "pop", "get"]
    );
}

#[test]
fn borrows_that_no_handle_can_keep() {
    refuses(
        "&'a Page",
        &[],
        "(Tail<'a>, u8)",
        "its result has a type that borrows inside another",
    );
    refuses(
        "&'a Page",
        &[],
        "Vec<Tail<'a>>",
        "its result: it has Tail, which borrows, inside another type",
    );
    refuses(
        "&'a mut Page",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which it has as a `&mut`",
    );
    refuses(
        "&'a Cell",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which isn't `Sync`",
    );
    refuses(
        "",
        &["Tail<'a>"],
        "Tail<'a>",
        "its result borrows from `p0`, which the call takes",
    );
    refuses(
        "",
        &["Tail<'a>"],
        "&'a [u8]",
        "its result borrows from `p0`, which the call takes",
    );
}

#[test]
fn what_an_option_of_a_borrow_holds() {
    for result in [
        "Tail<'a>",
        "Option<Tail<'a>>",
        "Word<'a>",
        "Option<Word<'a>>",
    ] {
        let it = collected("&'a Page", &["u32"], result).unwrap_or_else(|error| panic!("{error}"));
        assert!(it.holds && it.loans == [Some(Arg::Receiver)], "{it:?}");
    }
}

/// The glue may run a `Drop` that the walk of the function's own MIR never sees, and that may wait.
#[test]
fn what_the_glue_drops() {
    let facts = |receiver: &str, params: &[&str], result: &str| {
        let it = collected(receiver, params, result).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(it.no_block, it.no_foreign_callback);
        it.no_block
    };
    assert!(facts("&Page", &["u32"], "u32"));
    assert!(facts("Page", &["Page", "Vec<Mark>"], "Page"));
    assert!(facts("&Cell", &[], "()"));
    assert!(facts("&Tail<'_>", &["&Word<'_>"], "()"));
    // The page may drop with the last that borrows it.
    assert!(!facts("Tail<'_>", &[], "()"));
    assert!(!facts("", &["Tail<'_>"], "()"));
    assert!(!facts("", &["Word<'_>"], "()"));
}

/// One that calls itself again may run for long, and runs foreign code only if its cycle does.
#[test]
fn a_function_that_recurses() {
    let facts = |effects: EffectFlags| {
        let api = api_with("", &["u32"], "u32", effects).unwrap_or_else(|error| panic!("{error}"));
        let it = &api.functions[0];
        (it.no_foreign_callback, it.no_block)
    };
    let recurses = EffectFlags::LOOPS_OR_RECURSES;
    assert_eq!(facts(EffectFlags::NONE), (true, true));
    assert_eq!(facts(recurses), (true, false));
    assert_eq!(facts(recurses | EffectFlags::MAY_ALLOC), (true, false));
    assert_eq!(facts(recurses | EffectFlags::MAY_CALLBACK), (false, false));
    assert_eq!(facts(EffectFlags::ALL), (false, false));
}

#[test]
fn what_a_result_borrows() {
    let lender = |receiver: &str, params: &[&str], result: &str| {
        let it = collected(receiver, params, result).unwrap_or_else(|error| panic!("{error}"));
        it.loans[0]
    };
    let [own, param] = [Arg::Receiver, Arg::Param(0)].map(Some);
    // One without a name is of `self`.
    assert_eq!(lender("&Page", &["&[u8]"], "&[u8]"), own);
    assert_eq!(lender("&Page", &["&'a [u8]"], "&'a [u8]"), param);
    // Or else of the only argument that has one.
    assert_eq!(lender("", &["&[u8]"], "&[u8]"), param);
    assert_eq!(lender("", &["&[u8]"], "&'static [u8]"), Some(Arg::Static));
    assert_eq!(lender("", &["&[u8]"], "Vec<u8>"), None);
    // What only one call at a time uses can lend a part of it.
    assert_eq!(lender("&Cell", &[], "&[u8]"), own);
    assert_eq!(lender("&mut Page", &[], "&mut [u8]"), own);
}

/// No crate of ours needs these shapes, so the runtime has nothing for them.
#[test]
fn borrows_that_no_crate_needs() {
    let both = "its result borrows from both `self` and `p0`";
    for result in [
        "&'a [u8]",
        "&'a Page",
        "Option<&'a str>",
        "Tail<'a>",
        "Result<u8, &'a [u8]>",
    ] {
        refuses("&'a Page", &["&'a [u8]"], result, both);
    }
    // Each of several may be of another.
    collected("", &["&'a Page", "&'b Page"], "(&'a [u8], &'b [u8])")
        .unwrap_or_else(|error| panic!("{error}"));
    for (receiver, result) in [
        ("&'b Tail<'a>", "&'b Tail<'a>"),
        ("&'a Page", "&'a Tail<'a>"),
        ("&'a Page", "Option<&'a Word<'a>>"),
    ] {
        refuses(receiver, &[], result, ", which borrows itself");
    }
    refuses(
        "&'a Tail<'a>",
        &[],
        "Tail<'a>",
        "its result borrows from `self`, which borrows itself",
    );
    refuses("&Page", &[], "&Cell", "it borrows Cell, which isn't `Sync`");
    for result in ["&mut Page", "Option<&mut Page>"] {
        refuses("&mut Page", &[], result, "it borrows Page as a `&mut`");
    }
    refuses(
        "&mut Page",
        &[],
        "&mut [Mark]",
        "it borrows Vec_Mark as a `&mut`",
    );
    refuses(
        "&mut Page",
        &[],
        "&mut Mark",
        "it borrows a plain value as a `&mut`",
    );
}

/// A copy has no place that anything could borrow from, so a type that lends a part of itself has a handle.
#[test]
fn a_type_that_lends_a_part() {
    let is_object = |result: &str| {
        let api = api_of("&Mark", &[], result).unwrap_or_else(|error| panic!("{error}"));
        api.objects.iter().any(|it| it.name() == "Mark")
    };
    assert!(is_object("&[u8]") && is_object("Option<&str>"));
    assert!(!is_object("u32") && !is_object("&'static str"));
}

#[test]
fn a_value_that_stays_on_one_thread() {
    let made = api::Api {
        functions: Vec::new(),
        types: vec![opaque("Local", "unsent")],
        conversions: Vec::new(),
    };
    let refused = convert("c", &made, &HashMap::new()).err();
    assert!(
        refused.is_some_and(|it| it.contains("the type Local: it isn't `Send`")),
        "no thread of its own"
    );
}
