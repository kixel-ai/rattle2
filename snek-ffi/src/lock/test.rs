//! What a change of a library breaks for its callers in C, and what it doesn't.

use super::*;
use crate::ir::{
    Access, AsyncFunction, Closure, Form, Function, Int, Mutability, Object, Param, Receiver, Type,
};

fn function(path: &[&str], params: &[Type], ok: Type) -> Function {
    Function {
        path: path.iter().map(|it| it.to_string()).collect(),
        docs: "Docs.".into(),
        receiver: None,
        params: (params.iter().enumerate())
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

/// A page with one method, and a function.
fn api() -> Api {
    let pages = Type::Ref(Mutability::Not, Box::new(Type::Slice(0)));
    let mut size = function(&["c", "Page", "size"], &[pages], Type::Int(Int::U64));
    size.receiver = Some(Receiver::Ref);
    let page = Object {
        path: vec!["c".into(), "Page".into()],
        docs: "Docs.".into(),
        form: Form::Hidden,
        sync: true,
        lifetimes: 0,
        methods: vec![function(&["c", "Page", "new"], &[], Type::Object(0)), size],
    };
    Api {
        objects: vec![page],
        functions: vec![function(
            &["c", "sum"],
            &[Type::Int(Int::U32)],
            Type::Int(Int::U32),
        )],
        crates: vec!["c".into()],
        ..Api::default()
    }
}

/// What the change breaks, of a lock that went through its text.
fn breaks(change: impl FnOnce(&mut Api)) -> String {
    let text = Lock::new(&api(), "c").text().unwrap();
    let mut now = api();
    change(&mut now);
    let breaks = Lock::read(&text)
        .unwrap()
        .breaks(&Lock::new(&now, "c"), &[Language::C]);
    breaks.unwrap().join("\n")
}

#[test]
fn what_no_caller_sees() {
    assert_eq!(breaks(|_| {}), "");
    assert_eq!(breaks(|it| it.functions[0].docs = "Others.".into()), "");
    let more = function(&["c", "more"], &[], Type::Unit);
    assert_eq!(breaks(|it| it.functions.insert(0, more)), "");
    // No declaration has it, and a binding made anew reads it anew.
    assert_eq!(breaks(|it| it.functions[0].no_block = false), "");
}

#[test]
fn what_is_gone_or_changed() {
    assert!(breaks(|it| it.functions.clear()).contains("`c_sum` is gone"));
    let changed = breaks(|it| it.functions[0].params[0].ty = Type::Int(Int::U64));
    assert!(
        changed.contains("`c_sum` was")
            && changed.contains("uint32_t p0")
            && changed.contains("uint64_t p0"),
        "{changed}"
    );
    let failing = breaks(|it| {
        it.functions[0].err = Some(Type::Int(Int::U8));
        it.functions[0].loans.push(None);
    });
    assert!(failing.contains("`c_sum` was"), "{failing}");
}

/// C declares each of these as before.
#[test]
fn what_c_does_not_show() {
    let maybe = |ty: Type| Type::Option(Box::new(ty));
    let made = breaks(|it| it.objects[0].methods[0].ok = maybe(Type::Object(0)));
    assert!(
        made.starts_with("`c::Page::new` had the types") && made.contains("c::Page\""),
        "{made}"
    );
}

/// A new type takes the number of an old one.
#[test]
fn types_with_other_numbers() {
    let moved = breaks(|it| {
        let mut other = it.objects[0].clone();
        other.path[1] = "Other".into();
        other.methods.clear();
        it.objects.insert(0, other);
        it.objects[1].methods[0].ok = Type::Object(1);
        let pages = Type::Ref(Mutability::Not, Box::new(Type::Slice(1)));
        it.objects[1].methods[1].params[0].ty = pages;
    });
    assert_eq!(moved, "");
}

#[test]
fn a_handle_that_one_call_at_a_time_uses() {
    assert_eq!(
        breaks(|it| it.objects[0].sync = false),
        "`c::Page` isn't `Sync` anymore"
    );
}

#[test]
fn other_rules() {
    let mut old = Lock::new(&api(), "c");
    old.rules = 0;
    let breaks = old.breaks(&Lock::new(&api(), "c"), &[Language::C]).unwrap();
    assert_eq!(
        breaks,
        ["the C ABI of everything: its rules were 0 and are 4"]
    );
}

#[test]
fn a_changed_discriminant_before_another_enum() {
    let mut old = api();
    for name in ["First", "Last"] {
        old.enums.push(crate::ir::Enum {
            path: vec!["c".into(), name.into()],
            docs: String::new(),
            variants: vec![crate::ir::Variant {
                name: "Only".into(),
                docs: String::new(),
                discriminant: 0,
                fields: Vec::new(),
                tuple: false,
            }],
            methods: Vec::new(),
            is_kind: false,
        });
    }
    let mut now = old.clone();
    now.enums[0].variants[0].discriminant = 1;
    let changes = Lock::new(&old, "c")
        .breaks(&Lock::new(&now, "c"), &[Language::C])
        .unwrap();
    assert_eq!(changes.len(), 1);
    assert!(changes[0].starts_with("`c_First` was"), "{changes:?}");
}

/// `sum`, which a task can run too.
fn with_task(api: &mut Api) {
    let u32 = Type::Option(Box::new(Type::Int(Int::U32)));
    api.async_functions = vec![AsyncFunction {
        function: api.functions[0].clone(),
        callback: Closure {
            is_mut: false,
            params: vec![Type::Bool, Type::Bool, u32],
            ok: Type::Unit,
            err: None,
        },
    }];
}

#[test]
fn a_task_of_a_call() {
    assert_eq!(breaks(with_task), "");
    let mut old = api();
    with_task(&mut old);
    let text = Lock::new(&old, "c").text().unwrap();
    let old = Lock::read(&text).unwrap();
    let gone = old
        .breaks(&Lock::new(&api(), "c"), &[Language::C])
        .unwrap()
        .join("\n");
    for name in [
        "c_sum_async",
        "c_sum_async_callback",
        "c_task_cancel",
        "c_shutdown",
    ] {
        assert!(gone.contains(&format!("`{name}` is gone")), "{gone}");
    }
}

#[test]
fn not_a_lock() {
    assert!(Lock::read("{}").is_err_and(|it| it.starts_with("api.json: ")));
}

#[test]
fn additions_are_reported_separately_from_breaks() {
    let mut now = api();
    now.functions.push(function(&["c", "new"], &[], Type::Unit));
    let changes = Lock::new(&api(), "c")
        .changes(&Lock::new(&now, "c"), &[Language::C])
        .unwrap();
    assert!(changes.breaks.is_empty());
    assert!(changes.additions.iter().any(|it| it.contains("c_new")));
}

/// A lock with what these languages get, as [`native`] writes it of an API of their own.
fn locked(own: &[(Language, Surface)]) -> Lock {
    let mut lock = Lock::new(&api(), "c");
    lock.callers = own.iter().cloned().collect();
    Lock::read(&lock.text().unwrap()).unwrap()
}

/// What a language gets of this API.
fn surface(own: &Api, poll: Option<&[String; 2]>) -> Surface {
    let base = items(&Lock::new(&api(), "c").api, None).unwrap();
    as_c(&base, &items(&own.without_docs(), poll).unwrap())
}

/// What the change breaks for those who call an extension in this language, of a lock that went through its text.
fn breaks_of(language: Language, change: impl FnOnce(&mut Api)) -> String {
    let mut now = api();
    change(&mut now);
    let [old, new] = [&api(), &now].map(|it| locked(&[(language, surface(it, None))]));
    old.breaks(&new, &[language]).unwrap().join("\n")
}

#[test]
fn names_and_facts_are_part_of_what_python_and_kotlin_get() {
    for language in [Language::Python, Language::Kotlin] {
        let of = |change: fn(&mut Api)| breaks_of(language, change);
        assert_eq!(of(|_| {}), "");
        assert_eq!(of(|it| it.functions[0].docs = "Others.".into()), "");
        let renamed = of(|it| it.functions[0].params[0].name = "other".into());
        assert!(renamed.contains("`c::sum()` was"), "{renamed}");
        assert!(renamed.starts_with(language.name()), "{renamed}");
        let waits = of(|it| it.functions[0].no_block = false);
        assert!(waits.ends_with("`c::sum()` may now wait"), "{waits}");
        let calls = of(|it| it.functions[0].no_foreign_callback = false);
        assert!(calls.ends_with("may now call foreign code"), "{calls}");
        let panics = of(|it| _ = it.may_panic.insert(it.functions[0].path.clone()));
        assert!(panics.ends_with("`c::sum()` may now panic"), "{panics}");
        let shared = of(|it| it.objects[0].sync = false);
        assert!(
            shared.ends_with("`c::Page` isn't `Sync` anymore"),
            "{shared}"
        );
        assert!(of(|it| it.functions.clear()).ends_with("`c::sum()` is gone"));
        // More is no break, and what one didn't have yet neither.
        let more = |it: &mut Api| it.functions.push(function(&["c", "more"], &[], Type::Unit));
        assert_eq!(breaks_of(language, more), "");
    }
    // A fact that a caller gains.
    let mut old = api();
    old.functions[0].no_block = false;
    let [old, new] = [&old, &api()].map(|it| locked(&[(Language::Python, surface(it, None))]));
    assert_eq!(old.breaks(&new, &[Language::Python]).unwrap(), [""; 0]);
}

#[test]
fn another_poll_breaks_kotlin() {
    let of = |poll: Option<[&str; 2]>| {
        let poll = poll.map(|it| it.map(String::from));
        locked(&[(Language::Kotlin, surface(&api(), poll.as_ref()))])
    };
    let old = of(Some(["c::poll", "c::wakes"]));
    let breaks = |new: &Lock| old.breaks(new, &[Language::Kotlin]).unwrap();
    assert_eq!(breaks(&old), [""; 0]);
    assert!(breaks(&of(Some(["c::poll", "c::other"])))[0].contains("c::other"));
    assert!(breaks(&of(None))[0].ends_with("is gone"));
    assert_eq!(of(None).breaks(&old, &[Language::Kotlin]).unwrap(), [""; 0]);
}

#[test]
fn a_language_is_compared_alone_and_only_with_what_the_lock_says_of_it() {
    let web = |text: &str| {
        let all = [("Api.c.sum".to_owned(), text.to_owned())];
        (Language::Web, Surface::Declares(all.into()))
    };
    let refused = |language| (language, Surface::Refused("no \"reason\"".into()));
    let old = locked(&[web("(arg0: number): U53"), refused(Language::Node)]);
    let new = locked(&[web("(arg0: bigint): U53"), refused(Language::Node)]);
    let breaks = |old: &Lock, new: &Lock, language| old.breaks(new, &[language]).unwrap();
    assert_eq!(breaks(&old, &new, Language::C), [""; 0]);
    assert_eq!(breaks(&old, &new, Language::Node), [""; 0]);
    let [changed] = &breaks(&old, &new, Language::Web)[..] else {
        panic!("one break");
    };
    assert!(changed.contains("(arg0: number)") && changed.contains("(arg0: bigint)"));

    // It said nothing.
    let nothing = Lock::new(&api(), "c");
    assert!(breaks(&nothing, &new, Language::Web)[0].contains("didn't say"));
    assert!(new.breaks(&nothing, &[Language::Web]).is_err());
    // It has none anymore, or its first.
    let gone = locked(&[refused(Language::Web)]);
    assert!(breaks(&old, &gone, Language::Web)[0].contains("no \"reason\""));
    let changes = gone.changes(&old, &[Language::Web]).unwrap();
    assert_eq!((changes.breaks.len(), changes.additions.len()), (0, 1));
    // C itself may be the one without.
    let no_c = locked(&[refused(Language::C)]);
    assert_eq!(breaks(&no_c, &no_c, Language::C), [""; 0]);
    assert_eq!(breaks(&old, &no_c, Language::C).len(), 1);
}

/// The hash that a binding compares with its glue's is of this, and a change of it makes the MIR of all glue stale.
#[test]
fn the_contract_of_c_says_nothing_of_the_others() {
    let text = serde_json::to_string(&Lock::new(&api(), "c")).unwrap();
    assert!(text.starts_with(r#"{"library":"c","rules":4,"api":{"#));
    assert!(!text.contains("callers"));
}

/// `waits` has no C form, which the file says without the folder of this checkout.
#[test]
fn a_refusal_is_the_same_in_each_checkout() {
    let relative = Path::new("../rattle/waits");
    let whole = relative.canonicalize().unwrap();
    let text = |folder| Lock::of(folder, &Language::ALL).unwrap().text().unwrap();
    assert_eq!(text(relative), text(&whole));
    let root = whole.parent().unwrap().parent().unwrap();
    assert!(!text(&whole).contains(root.to_str().unwrap()));
    assert!(text(&whole).contains(r#""c":{"refused":"no C form of opaque"#));
}

/// `boundary` says that it may panic.
#[test]
fn javascript_is_told_which_crates_never_panic() {
    let all = |folder: &str| never_panics(Path::new(folder)).unwrap();
    let slab = all("../rattle/slab");
    assert_eq!(slab.keys().collect::<Vec<_>>(), ["that it never panics"]);
    assert!(all("../rattle/boundary").is_empty());
    let library = all("../ffi");
    assert!(
        library.contains_key("that slab never panics"),
        "{library:?}"
    );

    // Only native glue reads a crate with a driver behind it.
    let root = tempfile::tempdir().unwrap();
    for name in ["rattle", "snek.toml"] {
        let real = Path::new("..").join(name).canonicalize().unwrap();
        std::os::unix::fs::symlink(real, root.path().join(name)).unwrap();
    }
    let folder = root.path().join("library");
    std::fs::create_dir(&folder).unwrap();
    let manifest =
        "name = \"driven\"\n[[crates]]\ncrate = \"courier\"\nexports = [\"courier::queue::*\"]\n";
    std::fs::write(folder.join("library.toml"), manifest).unwrap();
    let driven = never_panics(&folder).unwrap();
    assert!(
        driven.contains_key("that courier never panics"),
        "{driven:?}"
    );

    let of = |all: BTreeMap<String, String>| locked(&[(Language::Node, Surface::Declares(all))]);
    let (calm, not) = (of(slab), of(BTreeMap::new()));
    let breaks = calm.breaks(&not, &[Language::Node]).unwrap();
    assert_eq!(breaks, ["node: `that it never panics` is gone"]);
    assert_eq!(not.breaks(&calm, &[Language::Node]).unwrap(), [""; 0]);
}
