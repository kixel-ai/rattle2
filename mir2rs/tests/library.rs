//! Where the items of several crates go, and what of them is refused.

use mir2rs::Goal;
use rattle_lower::library::Library;
use std::fmt::Write;

type Result<T> = std::result::Result<T, String>;

/// `d`, whose type and method the others use. It has no proof of its own.
const SHARED: &str = "\
crate d
public_type d::T {
    field \"n\" \"u32\" private
    drop \"d::T::impl-Drop::drop\"
    send
    sync
}
public_type d::Plain {
    derive \"Copy\"
    field \"n\" \"u32\" public
    send
    sync
}
public_fn \"d::impl-T::get\" {
    on \"T\" \"d::T\"
    receiver \"&self\" \"d::T\"
    result \"u32\"
}
";
const SHARED_MIR: &str = "
type d::T { variant(u32) }
type d::Plain { variant(u32) }
fn \"d::T::impl-Drop::drop\"(_0: non_null) -> unit { return 0:unit }
fn \"d::impl-T::get\"(_0: non_null) -> u32 { return 0:u32 }
";

/// A folder with proven crates and the manifest of a library.
struct Repo(tempfile::TempDir);

impl Repo {
    fn new() -> Self {
        let it = Self(tempfile::tempdir().expect("a folder"));
        it.write("snek.toml", "crates = [\"rattle/*\"]\n");
        it.write("rattle/d/snek.toml", "");
        it
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.path().join(path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
        std::fs::write(path, text).expect("a file");
    }

    /// A crate with this in its `[rs]`, whose proof has the shared items too.
    fn proven(&self, name: &str, rs: &str, interface: &str, mir: &str) {
        self.write(&format!("rattle/{name}/snek.toml"), &format!("[rs]\n{rs}"));
        let interface = interface.to_string() + SHARED;
        self.write(&format!("rattle/{name}/interface"), &interface);
        let mir = mir.to_string() + SHARED_MIR;
        self.write(&format!("rattle/{name}/program"), &mir);
        self.write(&format!("rattle/{name}/mir/sources.sha256"), "");
        self.write(
            &format!("rattle/{name}/mir/rpkg.sha256"),
            &format!(
                "{}  rpkg.json\n{}  sources.sha256\n",
                "0".repeat(64),
                rattle_ir::proof::hash_of(b"")
            ),
        );
    }

    /// A crate that makes a `d::T` and takes one, and has a type `Own` that no other has.
    fn uses(&self, name: &str) {
        let exports = format!(
            "exports = [\"{name}::make\", \"{name}::take\", \"{name}::own\", \"{name}::cases\", \"d::impl-T::get\"]\ninterpreted = [\"{name}::cases\"]\n"
        );
        let mut interface = format!(
            "public_type {name}::Own {{\nderive \"Copy\"\nfield \"plain\" \"Plain\" public\nsend\nsync\n}}\n"
        );
        for (function, signature) in [
            ("make", "result \"T\" \"d::T\""),
            ("take", "parameter it \"T\" \"d::T\"\nresult \"u32\""),
            (
                "own",
                &format!("parameter it \"Own\" \"{name}::Own\"\nresult \"u32\""),
            ),
            ("cases", "result \"u32\""),
        ] {
            let _ = writeln!(
                interface,
                "public_fn {name}::{function} {{\n{signature}\n}}"
            );
        }
        let mir = format!(
            "type {name}::Own {{ term t0 = d::Plain variant(t0) }}
            fn {name}::make() -> t0 {{ term t0 = d::T let _0: t0 return _0 }}
            fn {name}::take(_0: t0) -> u32 {{ term t0 = d::T return 0:u32 }}
            fn {name}::own(_0: t0) -> u32 {{ term t0 = {name}::Own return 0:u32 }}
            fn {name}::cases() -> u32 {{ return 0:u32 }}"
        );
        self.proven(name, &exports, &interface, &mir);
    }

    fn library(&self, crates: &str) -> Result<Library> {
        self.write("lib/library.toml", &format!("name = \"lib\"\n{crates}"));
        Library::several_for_testing(&self.0.path().join("lib"), &|folder| {
            let name = folder.file_name().and_then(|it| it.to_str());
            let read = |file: &str| rattle_ir::proof::read(&folder.join(file));
            rattle_fixtures::package(
                name.ok_or("no name")?,
                &read("interface")?,
                &read("program")?,
            )
            .map(rattle_ir::pkg::UnverifiedPackage::for_testing)
        })
    }

    /// The safe functions of a library.
    fn api(&self, crates: &str) -> Result<String> {
        let files = mir2rs::files(&self.library(crates)?, Goal::Speed)?;
        let api = files.into_iter().find(|it| it.0 == "api.rs");
        Ok(api.expect("the safe functions").1)
    }

    #[track_caller]
    fn refuses(&self, crates: &str, why: &str) {
        let error = self.api(crates).expect_err(why);
        assert!(error.contains(why), "{why}: {error}");
    }
}

const BOTH: &str = "[[crates]]\ncrate = \"a\"\n[[crates]]\ncrate = \"b\"\n";
const EDGE: &str = "[[crates]]\ncrate = \"d\"\nmodule = \"edge\"\n";

/// The text of one module.
fn module<'t>(api: &'t str, name: &str) -> &'t str {
    let (_, rest) = api.split_once(&format!("pub mod {name} {{\n")).expect(name);
    rest.split("\npub mod ").next().unwrap_or(rest)
}

#[test]
fn a_type_that_two_crates_use_is_there_once() {
    let repo = Repo::new();
    repo.uses("a");
    repo.uses("b");
    let api = repo.api(&(BOTH.to_string() + EDGE)).expect("a library");
    let [a, b, edge] = ["a", "b", "edge"].map(|it| module(&api, it));
    for user in [a, b] {
        assert!(user.contains("pub fn make() -> super::edge::T {"), "{user}");
        assert!(
            user.contains("pub fn take(it: super::edge::T) -> u32 {"),
            "{user}"
        );
        assert!(user.contains("pub plain: super::edge::Plain,"), "{user}");
        // Each has a type of this name, and they are two.
        assert!(user.contains("pub struct Own {"), "{user}");
        assert!(!user.contains("cases"), "{user}");
    }
    for once in [
        "pub struct T(",
        "pub struct Plain {",
        "pub fn get(&self) -> u32",
    ] {
        assert!(edge.contains(once), "{edge}");
        assert_eq!(api.matches(once).count(), 1, "{once} in {api}");
    }
}

#[test]
fn a_type_that_two_crates_each_define() {
    let repo = Repo::new();
    repo.uses("a");
    repo.uses("b");
    // Both export a method of it.
    repo.refuses(
        BOTH,
        "the modules `a` and `b` would each define d::impl-T::get. List its crate `d` too",
    );
    // Both only use it.
    let only = |it: &str| format!("[[crates]]\ncrate = \"{it}\"\nexports = [\"{it}::make\"]\n");
    let both = only("a") + &only("b");
    repo.refuses(
        &both,
        "the modules `a` and `b` would each define d::T. List its crate `d` too",
    );
    // One alone has what it uses.
    let api = repo.api(&only("a")).expect("a library");
    assert!(module(&api, "a").contains("pub struct T("), "{api}");
}

#[test]
fn a_name_that_two_items_of_one_module_share() {
    let repo = Repo::new();
    let interface = "\
public_fn a::one::f {
    result \"u32\"
}
public_fn a::other::f {
    result \"u32\"
}
public_fn a::types {
    parameter one \"one::Plain\" \"a::one::Plain\"
    parameter other \"other::Plain\" \"a::other::Plain\"
}
public_type a::one::Plain {
    derive \"Copy\"
    field \"n\" \"u32\" public
    send
    sync
}
public_type a::other::Plain {
    derive \"Copy\"
    field \"n\" \"u32\" public
    send
    sync
}
";
    let mir = "fn a::one::f() -> u32 { return 0:u32 } fn a::other::f() -> u32 { return 0:u32 }
        type a::one::Plain { variant(u32) } type a::other::Plain { variant(u32) }
        fn a::types(_0: t0, _1: t1) -> unit { term t0 = a::one::Plain term t1 = a::other::Plain return 0:unit }";
    let of = |exports: &str| format!("[[crates]]\ncrate = \"a\"\nexports = [{exports}]\n");
    repo.proven(
        "a",
        "exports = [\"a::one::f\", \"a::other::f\", \"a::types\"]",
        interface,
        mir,
    );
    repo.refuses(
        &of("\"a::one::f\", \"a::other::f\""),
        "two exports of the module `a` are called f",
    );
    repo.refuses(
        &of("\"a::types\""),
        "can't export a::one::Plain and a::other::Plain, which have one name in Rust of the module `a`",
    );
    repo.api(&of("\"a::one::*\"")).expect("one of them");
}

/// The crate that a type is of has its constructors, and a library without that type has none.
#[test]
fn zeros_of_a_type_that_a_library_may_leave_out() {
    let repo = Repo::new();
    repo.uses("a");
    repo.uses("b");
    let manifest = std::fs::read_to_string(repo.0.path().join("rattle/a/snek.toml")).expect("one");
    let zeroed = |list: &str| {
        let text = format!("{manifest}zeroed = [{list}]\n");
        repo.write("rattle/a/snek.toml", &text);
    };
    zeroed("\"a::Own\", \"d::Plain\"");
    let all = BOTH.to_string() + EDGE;
    let api = repo.api(&all).expect("a library");
    for (name, count) in [("a", 1), ("b", 0), ("edge", 1)] {
        let own = module(&api, name);
        assert_eq!(own.matches("pub fn zeroed_box()").count(), count, "{own}");
    }
    let only = "[[crates]]\ncrate = \"a\"\nexports = [\"a::make\"]\n";
    let api = repo.api(only).expect("a library");
    assert!(!api.contains("zeroed"), "{api}");
    // What no crate has is a mistake in any library.
    zeroed("\"a::Typo\"");
    repo.refuses(only, "can't make a::Typo of zeros");
    // `d::T` has a destructor.
    zeroed("\"d::T\"");
    repo.refuses(
        &all,
        "can't make d::T of zeros: `T` is a `d::T`, which isn't `Copy`",
    );
}

/// Two crates have an impl for a type called `Plain`, and only one is of the type that is exported.
#[test]
fn a_conversion_of_another_type_of_the_same_name() {
    let repo = Repo::new();
    let with = |name: &str| {
        let interface = format!(
            "public_fn {name}::f {{\nparameter it \"Mark\" \"{name}::Mark\"\n}}\n\
             public_type {name}::Mark {{\nderive \"Copy\"\nfield \"n\" \"u32\" public\nsend\nsync\n}}\n\
             public_impl {name} \"From<u32>\" for \"Mark\"\n"
        );
        let mir = format!(
            "type {name}::Mark {{ variant(u32) }}
            fn {name}::f(_0: t0) -> unit {{ term t0 = {name}::Mark return 0:unit }}
            fn \"{name}::impl-From-for-Mark::from\"(_0: u32) -> t0 {{ term t0 = {name}::Mark let _1: t0 return _1 }}"
        );
        repo.proven(
            name,
            &format!("exports = [\"{name}::f\"]"),
            &interface,
            &mir,
        );
    };
    with("a");
    with("b");
    let api = repo.api(BOTH).expect("a library");
    for name in ["a", "b"] {
        let own = module(&api, name);
        assert_eq!(own.matches("impl From<u32> for Mark").count(), 1, "{api}");
    }
    let library = repo.library(BOTH).expect("a library");
    let api = library.lower(&[]).expect("its API").exports;
    assert_eq!(api.conversions.len(), 2);
}

#[test]
fn what_a_manifest_cant_say() {
    let repo = Repo::new();
    repo.uses("a");
    let own = "[[crates]]\ncrate = \"a\"\n";
    for (crates, why) in [
        (String::new(), "missing field `crates`"),
        (
            "[[crates]]\ncrate = \"z\"\n".into(),
            "0 crates are called `z`",
        ),
        (EDGE.into(), "none of its crates has a proof"),
        (format!("{own}{own}"), "two modules are called `a`"),
        (format!("{own}{own}module = \"b\"\n"), "it lists a twice"),
        (
            format!("{own}module = \"mir\"\n"),
            "no module can be called `mir`",
        ),
        (
            format!("{own}module = \"lib\"\n"),
            "no module can be called `lib`",
        ),
        (format!("{own}module = \"A\"\n"), "`A` isn't a name"),
        (format!("{own}modul = \"b\"\n"), "unknown field `modul`"),
        (
            format!("{own}exports = [\"a::none\"]\n"),
            "a::none isn't in the `[rs] exports`",
        ),
        (
            format!("{own}exports = [\"a::none::*\"]\n"),
            "a::none::* isn't in the `[rs] exports`",
        ),
    ] {
        repo.refuses(&crates, why);
    }
    // Nothing has an item of this one.
    repo.write("rattle/e/snek.toml", "");
    repo.refuses(
        &format!("{own}[[crates]]\ncrate = \"e\"\n"),
        "none of its proofs has a public item of e",
    );
}

#[test]
fn crates_that_no_library_can_have() {
    let repo = Repo::new();
    repo.uses("a");
    let add = |rs: &str, mir: &str| {
        let interface = "public_fn b::f {\nresult \"u32\"\n}\n";
        let rs = format!("exports = [\"b::f\"]\n{rs}");
        repo.proven(
            "b",
            &rs,
            interface,
            &format!("fn b::f() -> u32 {{ return 0:u32 }}\n{mir}"),
        );
    };
    repo.proven(
        "b",
        "exports = [\"b::f\"]\n[rs.stand-ins]\nd = \"real\"\n",
        "public_fn b::f {\nresult \"u32\"\n}\ndeclared d::g {\nsource pub fn g() -> u32\n}\n",
        "fn b::f() -> u32 { let _0: u32 _0 = call d::g() return _0 } fn d::g() -> u32 { return 0:u32 }",
    );
    repo.write(
        "rattle/b/stand-ins.axioms",
        "the translation to Rust holds only if the module in the place of each crate keeps these contracts and none of these functions unwinds, and nothing here is proven of Rust

axiom d::g, of `::real::g`
    // Why: nothing runs it.
    pub fn g() -> u32
",
    );
    repo.refuses(BOTH, "for one with a stand-in, as of d");
    std::fs::remove_file(repo.0.path().join("rattle/b/stand-ins.axioms")).expect("the axioms");
    // Joining the two would lose this.
    add(
        "",
        "fn \"global::extern-allocate\"(_0: usize) -> usize { return _0 }",
    );
    repo.refuses(
        BOTH,
        "can't join programs with a custom `#[global_allocator]`",
    );
    // An item of the same path that isn't the same.
    repo.write(
        "rattle/b/program",
        "fn b::f() -> u32 { return 0:u32 } fn a::take() -> u32 { return 0:u32 }",
    );
    repo.refuses(BOTH, "b: a::take isn't the same in both programs");
    add("", "");
    let interface = SHARED.replace("result \"u32\"", "result \"u8\"");
    repo.write(
        "rattle/b/interface",
        &format!("public_fn b::f {{\nresult \"u32\"\n}}\n{interface}"),
    );
    repo.refuses(BOTH, "b: d::impl-T::get isn't the same in both programs");
}

#[test]
fn each_module_keeps_its_own_dispatch_mode() {
    let repo = Repo::new();
    repo.proven(
        "a", "exports = [\"a::parse\"]\navx2 = \"leaves\"",
        "public_fn a::parse {\nresult \"f64\"\n}\n",
        "fn a::parse() -> f64 { let _0: f64 _0 = call a::leaf() return _0 }
         fn a::leaf() -> f64 { let _0: f64 _0 = mul_add.any_nan f64 1:f64, 1:f64, 1:f64 return _0 }",
    );
    for mode in [false, true] {
        repo.proven(
            "b", &format!("exports = [\"b::other\"]\navx2 = {mode}"),
            "public_fn b::other {\nresult \"f64\"\n}\n",
            "fn b::other() -> f64 { let _0: f64 _0 = mul_add.any_nan f64 2:f64, 2:f64, 2:f64 return _0 }",
        );
        let files = mir2rs::files(&repo.library(BOTH).unwrap(), Goal::Speed).unwrap();
        let file = |name| &files.iter().find(|it| it.0 == name).unwrap().1;
        assert!(!module(file("api.rs"), "a").contains("pick!"));
        assert_eq!(module(file("api.rs"), "b").contains("pick!"), mode);
        let (_, copy) = file("mir.rs").split_once("pub mod avx2 {").unwrap();
        assert!(copy.contains("a::leaf") && !copy.contains("a::parse"));
        assert_eq!(copy.contains("b::other"), mode);
    }
}

#[test]
fn names_that_the_crates_give() {
    let repo = Repo::new();
    let with = |name: &str, types: &str| {
        repo.uses(name);
        let file = format!("rattle/{name}/snek.toml");
        let own = std::fs::read_to_string(repo.0.path().join(&file)).expect("its manifest");
        repo.write(&file, &format!("{own}[rs.types]\n{types}"));
    };
    let own = |name: &str, more: &str| with(name, &format!("\"{name}::Own\" = \"Mine\"\n{more}"));
    let all = BOTH.to_string() + EDGE;
    own("a", "\"d::Plain\" = \"Flat\"\n");
    own("b", "");
    // One is enough for a type that both use, whose module then has it.
    let api = repo.api(&all).expect("a library");
    assert_eq!(api, repo.api(&all).expect("the same"));
    let [a, b, edge] = ["a", "b", "edge"].map(|it| module(&api, it));
    for user in [a, b] {
        assert!(user.contains("pub struct Mine {"), "{user}");
        assert!(user.contains("pub fn own(it: Mine) -> u32 {"), "{user}");
        assert!(user.contains("pub plain: super::edge::Flat,"), "{user}");
        assert!(user.contains("super::edge::Flat__into_mir("), "{user}");
    }
    assert!(edge.contains("pub struct Flat {"), "{edge}");
    assert!(!api.contains("Plain,"), "{api}");

    // A part of a crate's exports needs no type that another part does.
    let only = "[[crates]]\ncrate = \"a\"\nexports = [\"a::make\"]\n";
    let api = repo.api(only).expect("a part");
    assert!(!api.contains("Mine") && !api.contains("Flat"), "{api}");
    own("a", "\"a::Owm\" = \"Other\"\n");
    repo.refuses(
        only,
        "a: `[rs.types]` has a::Owm, which isn't a public type of the crate",
    );

    own("a", "\"d::Plain\" = \"Flat\"\n");
    own("b", "\"d::Plain\" = \"Flat\"\n");
    repo.api(&all).expect("the same name");
    own("b", "\"d::Plain\" = \"Even\"\n");
    repo.refuses(
        &all,
        "the `[rs.types]` of a calls d::Plain `Flat`, and that of b calls it `Even`",
    );
    // Both manifests are valid alone. Together their aliases collide in edge.
    own("b", "\"d::T\" = \"Flat\"\n");
    repo.refuses(&all, "which have one name in Rust of the module `edge`");

    // A listed crate without a proof has names too.
    own("b", "");
    own("a", "");
    let rs = "[rs]\nexports = []\n[rs.types]\n";
    repo.write("rattle/d/snek.toml", &format!("{rs}\"d::T\" = \"Edge\""));
    let api = repo.api(&all).expect("a library");
    assert!(module(&api, "a").contains("pub fn make() -> super::edge::Edge {"));
    repo.write("rattle/d/snek.toml", &format!("{rs}\"d::U\" = \"Edge\""));
    repo.refuses(&all, "`[rs.types]` has d::U, which isn't a public type");
}

#[test]
fn a_part_of_one_crate_keeps_the_names_of_the_rest() {
    let repo = Repo::new();
    repo.uses("a");
    let file = "rattle/a/snek.toml";
    let own = std::fs::read_to_string(repo.0.path().join(file)).expect("its manifest");
    let lower = |types: &str, exports: Option<&[String]>| {
        repo.write(file, &format!("{own}[rs.types]\n{types}"));
        let folder = repo.0.path().join("rattle/a");
        let read = |file: &str| rattle_ir::proof::read(&folder.join(file)).expect("a file");
        let package = rattle_fixtures::package("a", &read("interface"), &read("program"))?;
        let package = rattle_ir::pkg::UnverifiedPackage::for_testing(package);
        let mut library = Library::for_testing(&folder, package, exports)?;
        library.lower(&[])?;
        // A binding that leaves out the only use of a type has a part too.
        if exports.is_none() {
            library.omit("a::own")?;
            library.lower(&[])?;
        }
        Ok::<_, String>(())
    };
    let part = ["a::make".to_string()];
    let names = "\"a::Own\" = \"Mine\"";
    lower(names, None).expect("all of it, and all but one");
    lower(names, Some(&part)).expect("a part");
    let error = lower("\"a::Owm\" = \"Mine\"", Some(&part)).expect_err("no such type");
    assert!(
        error.contains("a::Owm, which isn't a public type"),
        "{error}"
    );
}

#[test]
fn a_shared_converter_keeps_the_exporting_modules_policy() {
    let repo = Repo::new();
    let crates = format!("{BOTH}{EDGE}");
    let declare = |name: &str, strict: bool| {
        repo.proven(
            name,
            &format!("exports = [\"{name}::take\"]\nno-boundary-alloc = {strict}\n"),
            &format!("public_fn {name}::take {{\nparameter it \"List\" \"d::List\"\nresult \"u32\"\n}}\n
                public_type d::List {{\ndrop \"d::List::impl-Drop::drop\"\nsend\nsync\nfield \"items\" \"Vec<String>\" public\n}}\n"),
            &format!("fn {name}::take(_0: t0) -> u32 {{ term t0 = d::List return 0:u32 }}
                type d::List {{ term t0 = std::string::String term t1 = alloc::alloc::Global
                    term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }}
                type std::string::String {{ term t0 = u8 term t1 = alloc::alloc::Global
                    term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t3 = alloc::vec::Vec<t0, t1, t2> variant(t3) }}
                type alloc::vec::Vec<t0, t1, t2> {{ term t3 = alloc::vec::Header<t0> variant(t3, t1) }}
                type alloc::vec::Header<t0> {{ variant(non_null, usize, usize) }}
                type alloc::alloc::Global {{ variant() }}"),
        );
    };
    declare("a", false);
    declare("b", false);
    let api = repo.api(&crates).unwrap();
    assert_eq!(api.matches("fn List__into_mir").count(), 1);
    assert!(!api.contains("List__from_mir"));
    declare("b", true);
    repo.refuses(
        &crates,
        "b::take: parameter `it`: field `List.items`: `[rs] no-boundary-alloc`",
    );
}
