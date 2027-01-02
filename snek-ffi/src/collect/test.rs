//! What has no C form and is refused by name, and which facts the glue takes away. The replay checks what crosses.

use super::*;
use std::rc::Rc;

use rattle_ir::{
    interface::{Form, Interface},
    surface::Surface,
    syntax::Program,
    types::Types,
};
use rattle_lower::export::{Crossing, ExportedValue};
use rattle_lower::safe::{Kind, Part, Traits as ValueTraits, Value};

const TYPES: &[(&str, &str)] = &[
    ("Page", ""),
    ("Cell", "unsync"),
    ("Tail", "borrows"),
    ("Word", "borrows copy"),
    ("Mark", "copy"),
    ("Id", "copy eq"),
    ("Own", "copy eq unhashed"),
    // A translation can write a `Hash` for it, but its crate has none that glue could call.
    ("Even", "copy eq unwritten"),
];

fn interface(types: &[(&str, &str)]) -> Interface {
    let mut text = String::from("public_fn c::f {\ntotal\n}\n");
    for (name, marks) in types {
        text += &format!("public_type c::{name} {{\n");
        if !marks.contains("unsent") {
            text += "send\n";
            if !marks.contains("unsync") {
                text += "sync\n";
            }
        }
        if marks.contains("eq") && !marks.contains("unhashed") && !marks.contains("unwritten") {
            text += "implements \"Hash\"\n";
        }
        if marks.contains("borrows") {
            text += "lifetime \"'a\"\n";
        }
        if marks.contains("non_exhaustive") {
            text += "non_exhaustive\n";
        }
        text += "}\n";
    }
    rattle_fixtures::interface("c", &text).unwrap()
}

/// The collection tests supply the facts that the lowerer would have found.
/// A single integer gives each opaque value room in all three layouts.
fn fixture<'a>(
    program: &'a Program,
    interface: &'a Interface,
    types: &[(&str, &str)],
) -> LoweredUnit<'a> {
    let mut unit =
        rattle_lower::mono::lower(Types::new(program), Default::default(), &Default::default());
    for &(name, marks) in types {
        let path = format!("c::{name}");
        unit.exports.named.push(Named {
            ty: unit.program.types.known.u64,
            shape: &interface.types[&path],
            path,
            module: None,
            name: name.into(),
            kind: Rc::new(Kind::Opaque(None)),
            numbers: &[],
            is_copy: marks.contains("copy"),
            is_eq: marks.contains("eq"),
            is_hash: marks.contains("eq") && !marks.contains("unhashed"),
            is_zeroed: false,
            is_ref_unwind_safe: marks.contains("copy"),
            compared: Vec::new(),
        });
    }
    unit
}

#[test]
fn opaque_copy_alignment() {
    // waits::Ticket is an opaque Copy struct around a u128. Python calls Rattle directly.
    let folder = std::path::Path::new("../rattle/waits");
    let error = crate::read(folder, crate::Caller::C)
        .err()
        .expect("C must refuse Ticket");
    assert!(
        error.contains("Ticket")
            && error.contains("alignment 16")
            && error.contains("Remove `Copy`"),
        "{error}"
    );
    let mut library = crate::read(folder, crate::Caller::Python).unwrap();
    // A hand-written API can bypass collection, but still cannot emit a header.
    for align in [0, 3, 16] {
        let ticket = library
            .api
            .records
            .iter_mut()
            .find(|it| it.path.last().unwrap() == "Ticket")
            .unwrap();
        ticket.opaque.as_mut().unwrap().align = align;
        let error = crate::files(&library).unwrap_err();
        assert!(error.contains(&format!("alignment {align}")), "{error}");
    }
}

/// JavaScript has a handle of such a value, and no C gets its bytes.
#[test]
fn opaque_copy_alignment_in_javascript() {
    let folder = std::path::Path::new("../rattle/waits");
    let mut library = crate::read(folder, crate::Caller::JavaScript).unwrap();
    // JavaScript refuses some of the crate's others, for borrows that they keep.
    library
        .api
        .functions
        .retain(|it| it.path == ["waits", "ticket"]);
    assert_eq!(library.api.functions.len(), 1);
    for it in &mut library.api.objects {
        it.methods.clear();
    }
    let mut names = crate::rattle::names::Names::default();
    names.add("waits", folder).unwrap();
    let files = crate::native::crossing(&library, &names).unwrap();
    let raw = files.iter().find(|it| it.0 == "waits_node_raw/src/lib.rt");
    let raw = &raw.unwrap().1;
    assert!(raw.contains("(waits::gate::Ticket)"), "{raw}");
    crate::native::node(&library).unwrap();
}

#[test]
fn a_struct_without_fields() {
    let types = [("Empty", "copy")];
    let program = Program::default();
    let interface = interface(&types);
    let mut unit = fixture(&program, &interface, &types);
    unit.exports.named[0].kind = Rc::new(Kind::Value(Value {
        variants: vec![(String::new(), Shape::Unit, Vec::new())],
        memory: None,
        traits: ValueTraits::ALL,
    }));
    let refused = convert("c", &unit, crate::Caller::C, std::iter::empty()).err();
    assert!(
        refused.is_some_and(|it| it.contains("`Empty` has no fields")),
        "C has no such struct"
    );
}

#[test]
fn an_opaque_non_exhaustive_handle_is_allowed() {
    let types = [("Hidden", "copy non_exhaustive")];
    let program = Program::default();
    let interface = interface(&types);
    let unit = fixture(&program, &interface, &types);
    let api = convert("c", &unit, crate::Caller::C, std::iter::empty())
        .expect("an opaque handle hides the attribute");
    assert!(api.records[0].opaque.is_some());
}

#[test]
fn a_non_exhaustive_value_is_refused() {
    let types = [("Visible", "copy non_exhaustive")];
    let program = Program::default();
    let interface = interface(&types);
    let mut unit = fixture(&program, &interface, &types);
    unit.exports.named[0].kind = Rc::new(Kind::Value(Value {
        variants: vec![(String::new(), Shape::Unit, Vec::new())],
        memory: None,
        traits: ValueTraits::ALL,
    }));
    let refused = convert("c", &unit, crate::Caller::C, std::iter::empty())
        .expect_err("foreign bindings cannot expose the value");
    assert!(
        refused.contains("cannot preserve #[non_exhaustive]"),
        "{refused}"
    );
}

/// A type as a signature has it.
fn parsed(text: &str) -> Result<Surface> {
    let mut paths = rattle_fixtures::Paths::default();
    for &(name, marks) in TYPES {
        paths.add(
            &format!("c::{name}"),
            usize::from(marks.contains("borrows")),
        );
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
    let program = Program::default();
    let interface = interface(TYPES);
    let unit = fixture(&program, &interface, TYPES);
    let mut signature = interface.functions["c::f"].clone();
    signature.receiver = receiver.as_ref().map(|_| rattle_ir::interface::Type::Unit);
    let value = |name, written| ExportedValue {
        callback_parts: Vec::new(),
        name,
        written: Ok(written),
        ty: unit.program.types.known.u64,
        crossing: Crossing::Plain,
        described: Err("no MIR".into()),
    };
    let names: Vec<_> = (0..params.len()).map(|n| format!("p{n}")).collect();
    let parameters = receiver
        .into_iter()
        .map(|ty| value("self", ty))
        .chain(
            names
                .iter()
                .zip(params)
                .map(|(name, ty)| value(name, read(ty))),
        )
        .collect();
    let function = ExportedFunction {
        path: "c::f".into(),
        module: None,
        owner,
        arguments: Vec::new(),
        function: None,
        symbol: None,
        signature: Some(&signature),
        parameters,
        result: value("_", read(result)),
    };
    convert(
        "c",
        &unit,
        crate::Caller::C,
        std::iter::once((&function, Some(effects))),
    )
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

#[test]
fn a_value_with_an_opaque_field_does_not_gain_ffi_debug() {
    let mut interface = interface(TYPES);
    interface.types.get_mut("c::Page").unwrap().implements = vec!["Debug".into()];
    let collect = |rust_debug| {
        let program = Program::default();
        let mut unit = fixture(&program, &interface, TYPES);
        let page = unit
            .exports
            .named
            .iter_mut()
            .find(|it| it.path == "c::Page")
            .unwrap();
        page.kind = Rc::new(Kind::Value(Value {
            variants: vec![(
                String::new(),
                Form::Named,
                vec![Part {
                    name: "mark".into(),
                    docs: Vec::new(),
                    surface: Surface::Named {
                        name: "Mark".into(),
                        lifetimes: Vec::new(),
                        is_self: false,
                        path: "c::Mark".into(),
                    },
                    id: unit.program.types.known.u64,
                }],
            )],
            memory: None,
            traits: ValueTraits {
                clone: true,
                debug: false,
                rust_debug,
                partial_eq: false,
                eq: false,
                hash: false,
            },
        }));
        convert("c", &unit, crate::Caller::C, std::iter::empty()).unwrap()
    };
    let old = collect(false);
    let new = collect(true);
    assert_eq!(
        serde_json::to_value(&old).unwrap(),
        serde_json::to_value(&new).unwrap(),
        "Rust-only Debug metadata must not alter the FFI API"
    );
    assert!(old.all().all(|(_, function)| function.name() != "debug"));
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

/// Foreign bindings pass `Option` by value, refusing both `&Option<T>` and `&mut Option<T>`.
#[test]
fn references_to_option_are_refused() {
    let program = Program::default();
    let interface = interface(&[]);
    let unit = fixture(&program, &interface, &[]);
    let mut collector = Collector {
        name: "c",
        unit: &unit,
        caller: crate::Caller::C,
        types: HashMap::new(),
        api: Api::default(),
    };
    for (text, is_mut) in [("&Option<u64>", false), ("&mut Option<u64>", true)] {
        let error = parsed(text).expect_err(text);
        assert!(error.contains("only Rust has a rule"), "{text}: {error}");
        let surface = Surface::Reference {
            lifetime: None,
            is_mut,
            target: Box::new(Surface::Option(Box::new(Surface::Scalar("u64".into())))),
        };
        let error = collector.ty(&surface).expect_err(text);
        assert!(error.contains("by value"), "{text}: {error}");
    }
}

/// What borrows with a field keeps what lent it, so there has to be a borrow in it.
#[test]
fn a_field_that_may_borrow() {
    let program = Program::default();
    let interface = interface(&[]);
    let unit = fixture(&program, &interface, &[]);
    let mut collector = Collector {
        name: "c",
        unit: &unit,
        caller: crate::Caller::C,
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
    for (param, name) in [
        ("Own", "Own"),
        ("Vec<Own>", "Vec_Own"),
        ("Even", "Even"),
        ("Vec<Even>", "Vec_Even"),
    ] {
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
    let types = [("Local", "unsent")];
    let program = Program::default();
    let interface = interface(&types);
    let unit = fixture(&program, &interface, &types);
    let refused = convert("c", &unit, crate::Caller::C, std::iter::empty()).err();
    assert!(
        refused.is_some_and(|it| it.contains("the type Local: it isn't `Send`")),
        "no thread of its own"
    );
}

/// Why no task can run this function, or its callback.
fn task(receiver: &str, params: &[&str], result: &str, total: bool) -> Result<Vec<Type>> {
    let api = api_of(receiver, params, result)?;
    let mut function = collected(receiver, params, result)?;
    function.total = total;
    adapter(&api, &function).map(|it| it.callback.params)
}

#[test]
fn what_a_task_can_run() {
    let maybe = |ty| Type::Option(Box::new(ty));
    let (yes, u64) = (Type::Bool, Type::Int(Int::U64));
    // A unit has no value to be there, so its slot says whether it is.
    let given = task("", &["u64"], "()", true).unwrap();
    assert_eq!(given, [yes.clone(), yes.clone(), yes.clone()]);
    let given = task("", &[], "Result<u64, u64>", true).unwrap();
    assert_eq!(given, [yes, maybe(u64.clone()), maybe(u64)]);

    for (receiver, params, result, total, why) in [
        (
            "",
            &["&[u8]"][..],
            "()",
            true,
            "unsupported async argument `p0` of `c::f`",
        ),
        (
            "",
            &[],
            "(Page, u64)",
            true,
            "unsupported async result of `c::f`",
        ),
        (
            "",
            &["u64"],
            "u64",
            false,
            "unsupported async function `c::f`: expected a total",
        ),
    ] {
        let error = task(receiver, params, result, total).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn a_task_that_no_export_has() {
    let mut api = api_of("", &["u64"], "u64").unwrap();
    let error = asynchronous(&mut api, &Sources::default(), &["c::gone".into()]).unwrap_err();
    assert_eq!(error, "async-functions: no export at `c::gone`");
}
