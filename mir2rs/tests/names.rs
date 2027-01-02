//! The names and the docs of a safe function, and the types and functions of other crates.

use std::path::Path;

/// Writes a crate that exports `c::f`, whose interface and MIR are these.
fn export(interface: &str, mir: &str, extra: &str) -> Result<String, String> {
    export_all(&["c::f"], interface, mir, extra)
}

fn export_all(exports: &[&str], interface: &str, mir: &str, extra: &str) -> Result<String, String> {
    let folder = tempfile::tempdir().expect("a folder");
    let write = |name: &str, text: &str| {
        std::fs::write(folder.path().join(name), text).expect("a file");
    };
    write(
        "snek.toml",
        &format!("[rs]\nexports = {exports:?}\n{extra}"),
    );
    let package = rattle_fixtures::package("c", interface, mir)?;
    let files = mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder.path(),
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            None,
        )?,
        mir2rs::Goal::Speed,
    )?;
    let api = files.into_iter().find(|(name, _)| *name == "api.rs");
    Ok(api.expect("the safe functions").1)
}

#[track_caller]
fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part}\nisn't in\n{text}");
    }
}

#[track_caller]
fn refuses(interface: &str, mir: &str, extra: &str, message: &str) {
    let error = export(interface, mir, extra).expect_err(message);
    assert!(error.contains(message), "{message}: {error}");
}

#[test]
fn parameters_have_their_names() {
    let with = |one: &str, two: &str| {
        let interface = format!(
            "public_fn c::f {{\nparameter {one} \"u32\"\nparameter {two} \"u8\"\nresult \"u32\"\n}}\n"
        );
        let mir = "fn c::f(_0: u32, _1: u8) -> u32 { return _0 }";
        export(&interface, mir, "")
    };
    let api = with("subscribe", "_priority2").expect("two names");
    has(
        &api,
        &[
            "pub fn f(subscribe: u32, _priority2: u8) -> u32 {",
            "let (a0, a1,) = (subscribe, _priority2,);",
            "(a0, a1)",
        ],
    );
    // These are the wrapper's own names in the other order.
    let api = with("a1", "a0").expect("two names");
    has(&api, &["let (a0, a1,) = (a1, a0,);"]);
    for (name, message) in [
        ("_", "its parameter 2 has no name"),
        ("__", "is called `__`, which isn't a plain name"),
        ("r#type", "is called `r#type`, which isn't a plain name"),
        ("9x", "is called `9x`"),
        ("a::b", "is called `a::b`"),
    ] {
        let error = with("subscribe", name).expect_err(name);
        assert!(error.contains(message), "{name}: {error}");
    }
}

#[test]
fn docs_go_with_their_items() {
    let interface = "\
public_fn c::f {
    doc Says \"why\".
    doc
    doc ```
    doc     f(it);
    doc ```
    doc     Not code.
    doc ~~~rattle
    parameter it \"T\" \"c::T\"
    result \"E\" \"c::E\"
}
public_type c::T {
    doc A type.
    derive \"Copy\"
    field \"plain\" \"u8\" public
    field \"told\" \"u8\" public
    doc A field.
    send
    sync
}
public_type c::E {
    doc An enum.
    derive \"Copy\"
    enum
    variant \"A\" unit
    doc The first.
    variant \"B\" named
    doc The second.
    field \"n\" \"u8\" private
    doc Its number.
    variant \"C\" tuple
    field \"0\" \"u8\" private
    send
    sync
}
";
    let mir = "fn c::f(_0: t0) -> t1 { term t0 = c::T term t1 = c::E let _1: t1 return _1 }
        type c::T { variant(u8, u8) } type c::E { variant() variant(u8) variant(u8) }";
    let api = export(interface, mir, "").expect("all of it");
    has(
        &api,
        &[
            "/// Says \"why\".\n///\n/// ```text\n///     f(it);\n/// ```\n///    Not code.\n/// ~~~text\n/// ~~~\n///\n/// `c::f`. Rattle proved",
            "/// A type.\n///\n/// `c::T`. It has no invariant",
            "    pub plain: u8,\n    /// A field.\n    pub told: u8,\n",
            "/// An enum.\n///\n/// `c::E`.",
            "    /// The first.\n    A,\n    /// The second.\n    B {\n        /// Its number.\n        n: u8,\n    },\n    C(u8),\n",
        ],
    );
}

/// `c::f` takes a type of the crate `d` in a module, by a name that starts at the module.
fn other(ty: &str, path: &str, more: &str) -> (String, String) {
    let interface = format!(
        "public_fn c::f {{\nparameter it \"{ty}\" \"{path}\"\nresult \"u32\"\n}}\n{more}crate d\n\
         public_type d::m::T {{\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}}\n"
    );
    let mir = "fn c::f(_0: t0) -> u32 { term t0 = d::m::T return 0:u32 }
        type d::m::T { variant(u32) } type c::T { variant(u32) }"
        .to_string();
    (interface, mir)
}

#[test]
fn a_type_of_another_crate() {
    for name in ["T", "m::T", "d::m::T"] {
        let (interface, mir) = other(name, "d::m::T", "");
        let api = export(&interface, &mir, "").expect(name);
        has(
            &api,
            &["pub fn f(it: T) -> u32", "pub struct T {\n    pub n: u32,"],
        );
        assert_eq!(api.matches("pub struct T").count(), 1, "{api}");
    }
}

#[test]
fn types_of_other_crates_without_a_rule() {
    // The compiler has another type of this name.
    let (interface, mir) = other("m::T", "d::T", "");
    refuses(&interface, &mir, "", "`T` in the source is d::m::T");
    let (interface, mir) = other("m::T<u8>", "d::m::T", "");
    refuses(&interface, &mir, "", "it has generic arguments");
    let (interface, mir) = other("T", "d::m::T", "");
    let hidden = interface.split("public_type").next().unwrap_or_default();
    refuses(hidden, &mir, "", "`T` in the source is d::m::T in its MIR");
    refuses(
        &interface,
        &mir,
        "[rs.stand-ins]\nd = \"real::d\"",
        "d::m::T is of a crate that a Rust module stands in for",
    );
}

fn boundary() -> (&'static Path, rattle_ir::pkg::Package) {
    let folder = Path::new("../rattle/boundary");
    let package = rattle_ir::proof::package(folder).expect("its package");
    (folder, package)
}

/// The safe functions of `rattle/boundary` that this exports.
fn api_of_boundary(export: &str) -> Result<String, String> {
    let (folder, package) = boundary();
    // The other one has a use for AVX2, which the crate asks for.
    let exports = [export, "boundary::cases::vectors"].map(str::to_owned);
    let files = mir2rs::files(
        &rattle_lower::library::Library::for_testing(
            folder,
            rattle_ir::pkg::UnverifiedPackage::for_testing(package),
            Some(&exports),
        )?,
        mir2rs::Goal::Speed,
    )?;
    let api = files.into_iter().find(|(name, _)| *name == "api.rs");
    Ok(api.expect("the safe functions").1)
}

/// The compiler says what an alias stands for, wherever it is.
#[test]
fn type_aliases() {
    for (name, signature) in [
        (
            "opened",
            "pub fn opened(route: Route, least: u16) -> Result<Route, (u16, bool)> {",
        ),
        (
            "longest",
            "pub fn longest<'a>(first: &'a [u8], second: &'a [u8]) -> &'a [u8] {",
        ),
        // The type of a callback has it.
        (
            "asked",
            "ask: &mut dyn FnMut((u16, bool)) -> bool) -> (bool, bool) {",
        ),
    ] {
        let api = api_of_boundary(&format!("boundary::aliases::{name}")).expect(name);
        has(&api, &[signature]);
    }
    // No export takes a pointer, so its MIR isn't there.
    let raw = &boundary().1.interface.functions["boundary::aliases::raw"];
    assert_eq!(raw.parameters[0].ty.to_string(), "*const u8");
    let error = export(
        "public_fn c::f {\nparameter it \"*const u8\"\nresult \"bool\"\n}\n",
        "fn c::f(_0: raw_pointer) -> bool { return 0:bool }",
        "",
    );
    let error = error.expect_err("a pointer");
    let message = "can't export c::f: no safe Rust type for `*const u8`";
    assert!(error.contains(message), "{error}");
}

/// Rattle proved of each whether it ends, and only an unconditional proof counts.
#[test]
fn functions_that_end() {
    let (_, package) = boundary();
    let is_total = |path: &str| package.interface.functions[path].is_total;
    // By a mark of its own, and by the crate's.
    assert!(is_total("boundary::aliases::opened"));
    assert!(is_total("boundary::cases::first_digit"));
    assert!(is_total("boundary::owned::impl-Journal::push"));
    // Under a condition, and by a `#[partial]`.
    assert!(!is_total("boundary::aliases::halvings"));
    assert!(!is_total("boundary::cases::deposit"));
    assert!(!is_total("boundary::owned::impl-Vault::deposit"));

    let mir = "fn c::f() -> u32 { return 0:u32 }";
    let with = |line: &str| {
        let interface = format!("public_fn c::f {{\nresult \"u32\"{line}\n}}\n");
        export(&interface, mir, "")
    };
    let ends = "has no undefined behavior, and that it ends, whatever";
    has(&with("\ntotal").expect("a total one"), &[ends]);
    let partial = with("").expect("a partial one");
    assert!(!partial.contains("ends"), "{partial}");
}

/// Rust would derive another hash than the crate's own. A file in dialect Rust has other traits by these names.
#[test]
fn whose_hash_it_is() {
    let types = &boundary().1.interface.types;
    for (path, is_own) in [
        ("boundary::aliases::Bucket", true),
        ("boundary::loose::Loose", true),
        ("boundary::loose::Derived", false),
        ("boundary::crossing::Acked", false),
    ] {
        let shape = &types[path];
        for name in ["PartialEq", "Eq", "Hash"] {
            assert!(
                shape.implements.iter().any(|it| it == name),
                "{path}: {name}"
            );
            assert_eq!(
                shape.has_own(name),
                is_own && name == "Hash",
                "{path}: {name}"
            );
        }
    }
}

#[test]
fn two_types_of_one_name() {
    let own = "public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}\n";
    let (interface, _) = other("m::T", "d::m::T", own);
    let interface = interface.replace(
        "result \"u32\"\n",
        "parameter own \"T\" \"c::T\"\nresult \"u32\"\n",
    );
    let mir = "fn c::f(_0: t0, _1: t1) -> u32 { term t0 = d::m::T term t1 = c::T return 0:u32 }
        type d::m::T { variant(u32) } type c::T { variant(u32) }";
    refuses(
        &interface,
        mir,
        "",
        "can't export d::m::T and c::T, which have one name in Rust",
    );
}

/// Its interface has those that it exports, and asks the same of them as of its own.
#[test]
fn a_function_of_another_crate() {
    let export = |more: &str| {
        let function = |path: &str, more: &str| {
            format!("public_fn {path} {{\nparameter it \"u32\"\nresult \"u32\"\n{more}}}\n")
        };
        let interface = function("c::f", "") + "crate d\n" + &function("d::g", more);
        let mir = "fn c::f(_0: u32) -> u32 { return _0 } fn d::g(_0: u32) -> u32 { return _0 }";
        export_all(&["c::f", "d::g"], &interface, mir, "")
    };
    let api = export("").expect("both");
    has(
        &api,
        &["pub fn f(it: u32) -> u32 {", "pub fn g(it: u32) -> u32 {"],
    );
    let error = export("clause \"requires\"\n").expect_err("a condition");
    assert!(error.contains("can't export d::g: "), "{error}");
}

/// The program has a body for it, which may only be a model of what C does.
#[test]
fn a_function_that_is_only_declared() {
    let (interface, mir) = other("m::T", "d::m::T", "");
    export(&interface, &mir, "").expect("without one");
    let interface = interface + "public_import c::raw::g {\nsource pub safe fn g();\n}\n";
    refuses(
        &interface,
        &mir,
        "",
        "no translation for c::raw::g, which its crate only declares",
    );
}

const TWINS: &[&str] = &[
    "c::pass",
    "c::asked",
    "c::node::impl-Op::number",
    "c::tap::impl-Op::number",
];

const TWIN_NAMES: &str = "[rs.types]
\"c::node::Op\" = \"NodeOp\"
\"c::tap::Op\" = \"TapOp\"
\"c::node::Reply\" = \"NodeReply\"
\"c::tap::Reply\" = \"TapReply\"
";

/// Two modules with types of the same names, one in a field of the other.
fn twins() -> (String, String) {
    let mut interface = "\
public_fn c::pass {
parameter one \"node::Reply\" \"c::node::Reply\"
parameter two \"tap::Reply\" \"c::tap::Reply\"
result \"u32\"
}
public_fn c::asked {
parameter ask \"&mut (dyn FnMut(node::Op) -> tap::Op + Unconditional)\" \"c::node::Op\" \"c::tap::Op\"
}
"
    .to_string();
    let mut mir = "\
fn c::pass(_0: t0, _1: t1) -> u32 { term t0 = c::node::Reply term t1 = c::tap::Reply return 0:u32 }
fn c::asked(_0: t1) -> unit { term t0 = unit term t1 = core::object::MutDyn<t0> return 0:unit }
type core::object::MutDyn<t0> { variant(non_null, non_null) }
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
"
    .to_string();
    for of in ["node", "tap"] {
        interface += &format!(
            "public_type c::{of}::Op {{\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}}\n\
             public_type c::{of}::Reply {{\nderive \"Copy\"\nfield \"op\" \"c::{of}::Op\" public\nsend\nsync\n}}\n\
             public_fn \"c::{of}::impl-Op::number\" {{\non \"Op\" \"c::{of}::Op\"\nreceiver \"&self\" \"c::{of}::Op\"\nresult \"u32\"\n}}\n"
        );
        mir += &format!(
            "type c::{of}::Op {{ variant(u32) }}
            type c::{of}::Reply {{ term t0 = c::{of}::Op variant(t0) }}
            fn \"c::{of}::impl-Op::number\"(_0: non_null) -> u32 {{ return 0:u32 }}\n"
        );
    }
    (interface, mir)
}

#[test]
fn types_of_one_name_get_their_own() {
    let (interface, mir) = twins();
    let error = export_all(TWINS, &interface, &mir, "").expect_err("one name");
    assert!(
        error.contains("which have one name in Rust. `[rs.types]` can give each its own"),
        "{error}"
    );
    let api = export_all(TWINS, &interface, &mir, TWIN_NAMES).expect("four names");
    has(
        &api,
        &[
            "pub fn pass(one: NodeReply, two: TapReply) -> u32 {",
            "ask: &mut dyn FnMut(NodeOp) -> TapOp)",
            "impl NodeOp {",
            "impl TapOp {",
            "pub struct NodeOp {",
            "pub struct TapOp {",
            "pub op: NodeOp,",
            "pub op: TapOp,",
            "/// `c::tap::Reply`.",
        ],
    );
    let again = export_all(TWINS, &interface, &mir, TWIN_NAMES).expect("the same");
    assert_eq!(api, again);
    // Two of them are enough, as the others then have no twin.
    let two = "[rs.types]\n\"c::node::Op\" = \"NodeOp\"\n\"c::node::Reply\" = \"NodeReply\"\n";
    let api = export_all(TWINS, &interface, &mir, two).expect("two names");
    has(&api, &["pub struct Op {", "pub struct NodeOp {"]);
}

#[test]
fn names_that_types_cannot_get() {
    let (interface, mir) = twins();
    for (from, to, why) in [
        ("TapOp", "NodeOp", "`[rs.types]` names two types `NodeOp`"),
        (
            "TapOp",
            "TapReply",
            "`[rs.types]` names two types `TapReply`",
        ),
        // A borrow of the other is called so.
        (
            "TapOp",
            "NodeOpRef",
            "can't export c::tap::Op as `NodeOpRef`, which is what a borrow of c::node::Op is called",
        ),
        ("TapOp", "Result", "uses for something else"),
        ("TapOp", "struct", "isn't an uppercase letter"),
        (
            "c::tap::Op\"",
            "c::tap::Oq\"",
            "`[rs.types]` has c::tap::Oq, which isn't a public type",
        ),
        (
            "c::tap::Op\"",
            "tap::Op\"",
            "`[rs.types]` has tap::Op, which isn't a public type",
        ),
    ] {
        let extra = TWIN_NAMES.replace(from, to);
        let error = export_all(TWINS, &interface, &mir, &extra).expect_err(why);
        assert!(error.contains(why), "{why}: {error}");
    }
    // An export of the same name.
    let more = interface.clone() + "public_fn c::NodeOp {\n}\n";
    let mir_of_more = mir.clone() + "fn c::NodeOp() -> unit { return 0:unit }";
    let exports = [TWINS, &["c::NodeOp"]].concat();
    let error = export_all(&exports, &more, &mir_of_more, TWIN_NAMES).expect_err("a function");
    assert!(error.contains("a type that is called NodeOp"), "{error}");
    // Nothing exports what has a `Reply`.
    let error = export_all(&TWINS[1..], &interface, &mir, TWIN_NAMES).expect_err("a stale one");
    assert!(
        error.contains("`[rs.types]` has c::node::Reply, which none of the crate's exports uses"),
        "{error}"
    );
}

/// A type that no name was given to can still be called as a borrow is.
#[test]
fn only_a_given_name_avoids_that_of_a_borrow() {
    let interface = "public_fn c::f {\nparameter a \"T\" \"c::T\"\nparameter b \"TRef\" \"c::TRef\"\nresult \"u32\"\n}\n\
        public_type c::T {\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}\n\
        public_type c::TRef {\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}\n";
    let mir = "fn c::f(_0: t0, _1: t1) -> u32 { term t0 = c::T term t1 = c::TRef return 0:u32 }
        type c::T { variant(u32) } type c::TRef { variant(u32) }";
    export(interface, mir, "").expect("both");
    let same = "[rs.types]\n\"c::T\" = \"T\"";
    refuses(
        interface,
        mir,
        same,
        "can't export c::TRef as `TRef`, which is what a borrow of c::T",
    );
}

type Pairs = Vec<(String, String)>;

/// The path and the name of each type that these exports of a crate use, and its files of Rust, with these names.
fn crate_with(own: &Path, types: &str, is_exported: &dyn Fn(&str) -> bool) -> (Pairs, Pairs) {
    let package = rattle_ir::proof::package(own).expect("its package");
    let folder = tempfile::tempdir().expect("a folder");
    let manifest = std::fs::read_to_string(own.join("snek.toml")).expect("its manifest");
    std::fs::write(
        folder.path().join("snek.toml"),
        format!("{manifest}\n[rs.types]\n{types}"),
    )
    .expect("a file");
    let axioms = own.join("stand-ins.axioms");
    if axioms.exists() {
        std::fs::copy(axioms, folder.path().join("stand-ins.axioms")).expect("a file");
    }
    let functions = package.interface.functions.keys();
    let exports: Vec<String> = functions
        .filter(|it| manifest.contains(&format!("\"{it}\"")) && is_exported(it))
        .cloned()
        .collect();
    let library = rattle_lower::library::Library::for_testing(
        folder.path(),
        rattle_ir::pkg::UnverifiedPackage::for_testing(package),
        Some(&exports),
    )
    .expect("a library");
    let unit = library.lower(&[]).expect("its types");
    let named = unit.exports.named.iter();
    let named = named.map(|it| (it.path.clone(), it.name.clone())).collect();
    let files = mir2rs::files(&library, mir2rs::Goal::Speed).expect("a translation");
    let files = files.map(|(name, text)| (name.to_owned(), text)).into();
    (named, files)
}

/// Every place that names a type of a real crate gets the new name, or rustc would miss the old one, and nothing else changes.
#[test]
fn every_place_has_the_name() {
    let modules = ["crossing", "direct", "owned", "parcels", "values"];
    renames(Path::new("../rattle/boundary"), &|it| {
        // No clock is behind these, whose stand-in needs another crate.
        let of = it.split("::").nth(1).unwrap_or_default();
        it == "boundary::aliases::asked" || modules.contains(&of) && !it.ends_with("_cases")
    });
    let api = renames(Path::new("../rattle/views"), &|_| true);
    has(&api, &["pub struct EntryRenamedRef<"]);
}

#[track_caller]
fn renames(own: &Path, is_exported: &dyn Fn(&str) -> bool) -> String {
    let (named, plain) = crate_with(own, "", is_exported);
    assert!(named.len() > 5, "{named:?}");
    let types: String = named
        .iter()
        .map(|(path, name)| format!("{path:?} = \"{name}Renamed\"\n"))
        .collect();
    let (renamed, files) = crate_with(own, &types, is_exported);
    assert!(renamed.iter().all(|it| it.1.ends_with("Renamed")));
    for ((name, plain), (_, text)) in plain.iter().zip(&files) {
        let undone = text.replace("Renamed", "");
        let different = plain
            .lines()
            .zip(undone.lines())
            .find(|(it, own)| it != own);
        assert!(*plain == undone, "{name}: {different:?}");
        assert_eq!(text.contains("Renamed"), name == "api.rs", "{name}");
    }
    let api = files.iter().find(|it| it.0 == "api.rs");
    let api = api.expect("the safe functions").1.clone();
    let folder = tempfile::tempdir().expect("a folder");
    for (name, text) in files {
        std::fs::write(folder.path().join(name), text).expect("a file");
    }
    // The only stand-in that these exports reach needs no other crate.
    let codec = Path::new("../stand-ins/src/codec.rs")
        .canonicalize()
        .expect("a stand-in");
    let codec = format!("#[path = {codec:?}]\npub mod codec;\n");
    std::fs::write(folder.path().join("stand_ins.rs"), codec).expect("a file");
    compiles(folder.path(), &["stand_ins.rs"]);
    compiles(
        folder.path(),
        &["--extern", "stand_ins=libstand_ins.rmeta", "lib.rs"],
    );
    api
}

/// Has rustc check a library in this folder.
#[track_caller]
fn compiles(folder: &Path, arguments: &[&str]) {
    let output = std::process::Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--emit=metadata",
            "-Awarnings",
        ])
        .args(arguments)
        .current_dir(folder)
        .output()
        .expect("it starts");
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
}
