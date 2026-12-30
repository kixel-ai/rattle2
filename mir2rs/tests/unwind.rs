//! That an opaque type is `RefUnwindSafe` in Rust only if nothing that it owns changes through a `&`. The library's types are as
//! `mirtext` wrote them for proven crates, and those of `c` are by hand.

use rattle_ir::pkg::Package;
use std::fmt::Write;
use std::path::Path;

mod rustc;

const GLOBAL: &str = "alloc::alloc::Global";
/// `Vec` and `Box` have their allocator, and then its impl.
const ALLOCATOR: &str = "impl \"alloc::alloc::impl-Allocator-for-Global\"";

/// The types with a destructor, by their name, their lifetimes and what a field has. Each line there is a term, and the last one is
/// the field's type.
fn types() -> Vec<(&'static str, usize, bool, String)> {
    let cell = "core::cell::plain_cell::Cell<t0>";
    let vec =
        |element: &str| format!("{element}\n{GLOBAL}\n{ALLOCATOR}\nalloc::vec::Vec<t0, t1, t2>");
    let boxed =
        |inner: &str| format!("{inner}\n{GLOBAL}\n{ALLOCATOR}\nalloc::boxed::Box<t0, t1, t2>");
    let of = |outer: &str, inner: &str| format!("{inner}\n{outer}<t0>");
    // What a container of cells has.
    let celled = |path: &str| format!("u32\n{cell}\n{path}<t1>");
    let hashed = |map: &str| {
        format!(
            "u32\n{cell}\ncore::hash::build::FoldState\nimpl \"core::cmp::Hash-for-u32\"\n\
             impl \"core::hash::BuildHasher-for-FoldState\"\nc::Seeded\n{map}"
        )
    };
    let sorted = |map: &str| format!("u32\n{cell}\nimpl \"core::cmp::impl-Ord-for-u32\"\n{map}");
    let map = "std::collections::hash_map::map::HashMap";
    let tree = "std::collections::btree_map::BTreeMap";
    let deque = "std::collections::vec_deque::VecDeque";
    let slots = "alloc::vec::block::Slots";
    let slice = "core::slice::RefSlice";
    let plain = |it: &str| it.to_owned();
    vec![
        ("Number", 0, true, plain("u64")),
        ("Row", 0, true, plain("u8\n[t0; 4]")),
        ("Room", 0, true, plain("maybe_uninit u8")),
        ("Lanes", 0, true, plain("simd [u32; 4]")),
        ("Bytes", 0, true, vec("u8")),
        ("Text", 0, true, plain("std::string::String")),
        ("Boxed", 0, true, boxed("u32")),
        ("Queue", 0, true, of(deque, "u32")),
        ("Open", 0, true, of(slots, "u32")),
        ("Tree", 0, true, sorted(&format!("{tree}<t0, t0, t2>"))),
        (
            "TreeSet",
            0,
            true,
            sorted("std::collections::btree_set::BTreeSet<t0, t2>"),
        ),
        (
            "Map",
            0,
            true,
            hashed(&format!("{map}<t0, t0, t2, t3, t4>")),
        ),
        (
            "Set",
            0,
            true,
            hashed("std::collections::hash_set::HashSet<t0, t2, t3, t4>"),
        ),
        ("Slice", 1, true, of(slice, "u8")),
        ("SliceMut", 1, true, of("core::slice::MutSlice", "u8")),
        ("Str", 1, true, plain("core::str::RefStr")),
        ("Marked", 0, true, of("core::marker::PhantomData", "u32")),
        ("Inner", 0, true, plain("c::Private")),
        ("Either", 0, true, of("core::option::Option", "u32")),
        // Each of these changes through a `&`, or can't be known not to.
        ("Celled", 0, false, plain(&format!("u32\n{cell}"))),
        ("CellIn", 0, false, plain("c::Hidden")),
        (
            "Atomic",
            0,
            false,
            of("core::sync::atomic::plain::Atomic", "u64"),
        ),
        ("Once", 0, false, of("core::sync::set_once::SetOnce", "u32")),
        (
            "Locked",
            0,
            false,
            plain("u32\nstd::sync::mutex::Unleveled\nstd::sync::mutex::Mutex<t0, t1>"),
        ),
        ("Counted", 0, false, of("std::rc::Rc", "u32")),
        ("Shared", 0, false, of("std::sync::arc::Arc", "u32")),
        ("Dynamic", 0, false, of("alloc::object::BoxDyn", "u32")),
        (
            "BoxOfCell",
            0,
            false,
            format!("u32\n{cell}\n{GLOBAL}\n{ALLOCATOR}\nalloc::boxed::Box<t1, t2, t3>"),
        ),
        (
            "VecOfCell",
            0,
            false,
            format!("u32\n{cell}\n{GLOBAL}\n{ALLOCATOR}\nalloc::vec::Vec<t1, t2, t3>"),
        ),
        ("QueueOfCell", 0, false, celled(deque)),
        ("SlotsOfCell", 0, false, celled(slots)),
        ("SliceOfCell", 1, false, celled(slice)),
        ("MarkedCell", 0, false, celled("core::marker::PhantomData")),
        ("MaybeCell", 0, false, celled("core::option::Option")),
        (
            "TreeToCell",
            0,
            false,
            sorted(&format!("{tree}<t0, t1, t2>")),
        ),
        (
            "TreeByCell",
            0,
            false,
            sorted(&format!("{tree}<t1, t0, t2>")),
        ),
        (
            "MapToCell",
            0,
            false,
            hashed(&format!("{map}<t0, t1, t2, t3, t4>")),
        ),
        (
            "MapByCell",
            0,
            false,
            hashed(&format!("{map}<t1, t0, t2, t3, t4>")),
        ),
        (
            "MapHasher",
            0,
            false,
            hashed(&format!("{map}<t0, t0, t5, t3, t4>")),
        ),
        (
            "SetHasher",
            0,
            false,
            hashed("std::collections::hash_set::HashSet<t0, t5, t3, t4>"),
        ),
        (
            "VecIn",
            0,
            false,
            plain(
                "u8\nc::Arena\nimpl \"c::impl-Allocator-for-Arena\"\nalloc::vec::Vec<t0, t1, t2>",
            ),
        ),
        (
            "BoxIn",
            0,
            false,
            plain(
                "u8\nc::Arena\nimpl \"c::impl-Allocator-for-Arena\"\nalloc::boxed::Box<t0, t1, t2>",
            ),
        ),
        ("Pointer", 0, false, plain("non_null")),
        ("Raw", 0, false, plain("raw_pointer")),
        // MIR has the same for a `&'a u32`, a `&'a Cell<u32>` and a function.
        ("Borrowed", 1, false, plain("non_null")),
        ("Owning", 0, false, plain("c::Claims")),
        (
            "Itself",
            0,
            false,
            plain(&format!(
                "c::Itself\n{GLOBAL}\n{ALLOCATOR}\nalloc::boxed::Box<t0, t1, t2>\ncore::option::Option<t3>"
            )),
        ),
    ]
}

fn package(types: &[(&str, usize, bool, String)]) -> (Package, Vec<String>) {
    let mut mir = String::from(
        "type c::Private { variant(u32, bool) }
        type c::Hidden { term t0 = u32 term t1 = core::cell::plain_cell::Cell<t0> variant(u8, t1) }
        type c::Seeded { term t0 = u64 term t1 = core::cell::plain_cell::Cell<t0> variant(t1) }
        type c::Arena { term t0 = usize term t1 = core::cell::plain_cell::Cell<t0> variant(t1, usize) }
        type c::Claims { variant(usize) }
        type std::collections::hash_set::HashSet<t0, t1, t2, t3> {
            term t4 = unit term t5 = std::collections::hash_map::map::HashMap<t0, t4, t1, t2, t3> variant(t5)
        }
        ",
    );
    let mut interface = String::from(
        "public_type c::Claims {\nfield \"0\" \"usize\" private\nowns\nderive \"Copy\"\n}\n",
    );
    for (name, lifetimes, _, terms) in types {
        let _ = write!(mir, "type c::{name} {{");
        for (index, term) in terms.lines().enumerate() {
            let _ = write!(mir, " term t{index} = {term}");
        }
        let _ = writeln!(mir, " variant(t{}) }}", terms.lines().count() - 1);
        let _ = writeln!(
            mir,
            "fn c::drop_{name}(_0: non_null) -> unit {{ return 0:unit }}"
        );
        let lifetimes = "lifetime 'x\n".repeat(*lifetimes);
        let _ = writeln!(
            interface,
            "public_type c::{name} {{\n{lifetimes}field \"0\" \"u8\" private\ndrop \"c::drop_{name}\"\n}}"
        );
    }
    let mut package = rattle_fixtures::package("c", &interface, &mir).expect("the types");
    for name in ["boundary", "moq_model", "lock_free"] {
        let folder = Path::new("../rattle").join(name);
        let library = rattle_ir::proof::package(&folder).expect("its package");
        for (path, it) in library.program.definitions {
            package.program.definitions.entry(path).or_insert(it);
        }
    }
    let names: Vec<_> = types.iter().map(|it| (it.0, it.1)).collect();
    let exports = rustc::borrow(&mut package, "c", &names);
    (package, exports)
}

/// rustc checks all of these in one build, so one that it refuses doesn't hide another.
#[test]
fn only_what_a_borrow_cannot_change_is_ref_unwind_safe() {
    let types = types();
    let (package, exports) = package(&types);
    let mut lines = Vec::new();
    for (name, lifetimes, ..) in &types {
        let own = if *lifetimes > 0 { "<'static>" } else { "" };
        for marker in ["UnwindSafe", "RefUnwindSafe"] {
            lines.push(format!(
                "const _: () = {{ const fn is<T: std::panic::{marker}>() {{}} is::<{name}{own}>() }};"
            ));
        }
    }
    let found = rustc::errors(package, &exports, &lines);
    for (line, message) in &found {
        assert!(
            message.starts_with("error[E0277]"),
            "{}: {message}",
            lines[*line]
        );
    }
    let refused = |line: usize| found.iter().any(|it| it.0 == line);
    for (index, (name, _, is_safe, _)) in types.iter().enumerate() {
        assert!(!refused(2 * index), "{name} is `UnwindSafe`");
        assert_eq!(
            !refused(2 * index + 1),
            *is_safe,
            "whether {name} is `RefUnwindSafe`"
        );
    }
}
