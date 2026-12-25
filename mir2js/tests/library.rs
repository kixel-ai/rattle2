//! The package that all others import: that it does what Rattle's interpreter did with its MIR, and that a value goes from it into
//! another package and back.

mod run;

use mir2js::{Exports, Source, generate};
use rattle_ir::syntax::{Operand, Rvalue, Statement, Ty};
use std::path::Path;
use std::process::Command;

fn boundary() -> Source {
    Source::read(&run::source("boundary")).expect("its proof")
}

/// A folder with the packages of `boundary`, `packages.ts`, and the bundle that this makes of all.
#[track_caller]
fn bundled(folder: &Path, is_debug: bool) {
    run::packages(Some(&boundary()), is_debug, folder);
    let program = run::here().join("tests/packages.ts");
    std::fs::copy(program, folder.join("packages.ts")).expect("a file");
    run::succeeds(&mut bundle(folder));
}

fn bundle(folder: &Path) -> Command {
    let mut command = Command::new("bun");
    command
        .current_dir(folder)
        .args(["build", "--format=esm", "--target=browser"])
        .args(["--outfile=packages.js", "packages.ts"]);
    command
}

/// What `packages.ts` says of itself, in which no check may fail.
#[track_caller]
fn passed(seen: &serde_json::Value) {
    let failed = seen["failed"].as_array().expect("a list");
    let failed: Vec<_> = failed.iter().filter_map(|it| it.as_str()).collect();
    assert!(failed.is_empty(), "these are wrong:\n{}", failed.join("\n"));
    assert!(seen["count"].as_u64() > Some(5), "{seen}");
}

/// All that the interpreter did with a `Vec` of each element and with a `String`.
#[test]
fn agrees_with_the_interpreter() {
    let folder = tempfile::tempdir().expect("a folder");
    for is_debug in [false, true] {
        let folder = folder.path().join(is_debug.to_string());
        let output = run::packages(None, is_debug, &folder);
        let module = folder.join(run::LIBRARY);
        run::check_types(&module, "index.ts");
        run::refuse_casts(&output.packages[0].files);
        let left = run::replays(&module, &run::source(run::LIBRARY), &[], &run::ENGINES);
        assert_eq!(left, run::Left::default());
    }
}

/// A `Vec` and a `String` go between two packages in one bundle, and into JavaScript's own values and back.
#[test]
fn between_packages() {
    for is_debug in [false, true] {
        let folder = tempfile::tempdir().expect("a folder");
        bundled(folder.path(), is_debug);
        run::check_types(folder.path(), "packages.ts");
        for engine in run::ENGINES {
            let mut command = Command::new(engine[0]);
            // Bun has no use for the word that has it run a file.
            command.args(engine[1..].iter().filter(|it| **it != "run"));
            let program =
                "import('./packages.js').then((it) => console.log(JSON.stringify(it.run())))";
            command.current_dir(folder.path()).args(["-e", program]);
            passed(&serde_json::from_str(&run::succeeds(&mut command)).expect("JSON"));
        }
    }
}

/// Text takes one encoder and one decoder, however many calls there are, and a call that fails leaves nothing for the next.
#[test]
fn text_keeps_no_memory() {
    let folder = tempfile::tempdir().expect("a folder");
    run::packages(None, false, folder.path());
    let node: &[&str] = &[run::ENGINES[0], &["--expose-gc"]].concat();
    for engine in [node, run::ENGINES[1]] {
        run::script(engine, "text.mjs", &[folder.path()]);
    }
}

/// All of the above and each crate's calls once more, in headless Chromium.
#[test]
fn in_chromium() {
    let folder = tempfile::tempdir().expect("a folder");
    let names = [
        "js_std",
        "boundary",
        "collections",
        "comb",
        "kuic_base",
        "moq_auth",
        "moq_json",
        "moq_msf",
        "moq_mux_core",
        "moq_route",
        "moq_track",
        "moq_wire",
        "qmux",
        "slab",
        "spike",
        "varint",
    ];
    let (mut first, mut words) = (None, Vec::new());
    for name in names {
        let own = (name != run::LIBRARY).then(|| Source::read(&run::source(name)));
        let own = own.transpose().expect("its proof");
        let mut output = run::packages(own.as_ref(), false, folder.path());
        let library = output.packages.swap_remove(0).files;
        // One is enough for all of them, as each comes with the same.
        assert!(
            library == *first.get_or_insert_with(|| library.clone()),
            "{name}"
        );
        let cases = own.map_or(Vec::new(), |it| run::cases(name, &it));
        words.push([vec![name.to_string()], cases].concat().join(","));
    }
    let program = run::here().join("tests/packages.ts");
    std::fs::copy(program, folder.path().join("packages.ts")).expect("a file");
    run::succeeds(&mut bundle(folder.path()));

    let mut command = Command::new("node");
    command
        .arg("--disable-warning=ExperimentalWarning")
        .arg(run::here().join("tests/browser.mjs"))
        .arg(folder.path())
        .arg(run::here().join("../rattle"))
        .args(words);
    let printed = run::succeeds(&mut command);
    let seen: serde_json::Value = serde_json::from_str(&printed).expect("JSON");
    assert!(seen["failed"].is_null(), "{seen}");
    passed(&seen["packages"]);
    for name in names {
        run::compared(&seen[name]);
    }
}

/// A function of the library is right for the numbers that only another package gives it.
#[test]
fn a_function_with_a_caller_elsewhere() {
    let source = |name: &str, function: &str, body: &str| {
        let mir = format!(
            "fn js_std::more(_0: u64) -> u64 {{ let _1: u64 _1 = add.wrapping u64 _0, 5:u64 return _1 }}
             fn {name}::{function}(_0: u64) -> u64 {{ let _1: u64 {body} return _1 }}"
        );
        let interface = format!(
            "crate {name} \"x86_64-linux\"\npublic_fn {name}::{function} {{\n\
             parameter x \"u64\"\nresult \"u64\"\n}}\n"
        );
        Source {
            name: name.into(),
            package: rattle_fixtures::package(name, &interface, &mir).expect("a package"),
            exports: Exports {
                plain: vec![format!("{name}::{function}")],
                ..Exports::default()
            },
        }
    };
    let library = source("js_std", "seven", "_1 = call js_std::more(7:u64)");
    let own = source("c", "most", "_1 = call js_std::more(_0)");

    let folder = tempfile::tempdir().expect("a folder");
    let output = generate(&library, Some(&own), false).expect("TypeScript");
    run::write_all(folder.path(), &output);
    let calls: String = [
        (0, 5),
        (9007199254740991, 9007199254740996),
        (u64::MAX, 4u64),
    ]
    .iter()
    .map(|(x, all)| format!("{{\"call\":\"most\",\"args\":[\"{x}\"],\"result\":\"{all}\"}}\n"))
    .collect();
    let crate_ = folder.path().join("crate");
    run::write(&crate_, &[("mir/calls.txt".into(), calls)]);
    let left = run::replays(&folder.path().join("c"), &crate_, &[], &run::ENGINES);
    assert_eq!(left, run::Left::default());
}

/// What a script does with the packages of `a_vec_of_anything`.
const OF_ANYTHING: &str = r#"
import * as a from "./a/index.ts";
import * as b from "./b/index.ts";
const all = a.ones();
a.Vec_One_push(all, 7);
b.Vec_a_One_push(all, 8);
b.Vec_a_One_append(all, b.theirs());
const [, last]: [number, number] = a.Vec_One_pop(all);
const lists = b.lists();
b.Vec_Vec_b_deep_One_push(lists, b.Vec_b_deep_One_new());
const inner = b.Vec_b_deep_One_new();
b.Vec_b_deep_One_push(inner, true);
b.Vec_Vec_b_deep_One_push(lists, inner);
const second = b.Vec_Vec_b_deep_One_at(lists, 1)[1];
const arrays = b.arrays();
b.Vec_Option_Array2_u8_push(arrays, 1, [5, 6]);
b.Vec_Option_Array2_u8_push(arrays, 0, [0, 0]);
// @ts-expect-error a struct of the same name, but of the other crate
const nothing = () => b.Vec_a_One_len(inner);
const lengths = [a.Vec_One_len(all), b.Vec_Vec_b_deep_One_len(lists), second && b.Vec_b_deep_One_len(second)];
console.log(JSON.stringify([last, lengths, a.Vec_One_get(all, 0), b.Vec_Option_Array2_u8_get(arrays, 0), typeof nothing]));
"#;

/// Each package has the functions for a `Vec` of whatever its exports have one of, and those of two packages are for the same
/// `Vec`s. Two structs with the same name stay apart.
#[test]
fn a_vec_of_anything() {
    const TYPES: &str = "public_type a::One {\nlifetime \"'a\"\nderive \"Clone\"\nderive \"Copy\"\nfield \"it\" \"u32\" public\n}\n\
                         public_type b::deep::One {\nderive \"Drop\"\nfield \"it\" \"bool\" public\n}\n";
    // Each function's name, and the element and the text of the `Vec` that it makes.
    let source = |name: &str, made: &[(&str, &str, &str)]| {
        let (mut mir, mut interface) = (String::new(), format!("crate {name} \"x86_64-linux\"\n"));
        mir += "type a::One { variant(u32) } type b::deep::One { variant(bool) }\n";
        for (function, element, text) in made {
            mir += &format!(
                "fn {name}::{function}() -> t8 {{
                     term t0 = a::One term t1 = b::deep::One term t2 = alloc::alloc::Global
                     term t3 = impl \"alloc::alloc::impl-Allocator-for-Global\" term t4 = alloc::vec::Vec<t1, t2, t3>
                     term t5 = [u8; 2] term t6 = core::option::Option<t5> term t7 = non_null
                     term t8 = alloc::vec::Vec<{element}, t2, t3>
                     let _0: t8 _0 = call js_std::vec::new<{element}>() return _0
                 }}\n"
            );
            interface += &format!("public_fn {name}::{function} {{\nresult {text}\n}}\n");
        }
        Source {
            name: name.into(),
            package: rattle_fixtures::package(name, &(interface + TYPES), &mir).expect("a package"),
            exports: Exports {
                plain: made.iter().map(|it| format!("{name}::{}", it.0)).collect(),
                ..Exports::default()
            },
        }
    };
    let ones = "\"Vec<One<'_>>\" \"alloc::vec::Vec\" \"a::One\"";
    let lists = "\"Vec<Vec<One>>\" \"alloc::vec::Vec\" \"alloc::vec::Vec\" \"b::deep::One\"";
    let arrays = "\"Vec<Option<[u8; 2]>>\" \"alloc::vec::Vec\"";

    let folder = tempfile::tempdir().expect("a folder");
    let of_a = source("a", &[("ones", "t0", ones)]);
    let of_b = source(
        "b",
        &[
            ("theirs", "t0", ones),
            ("lists", "t4", lists),
            ("arrays", "t6", arrays),
        ],
    );
    for it in [of_a, of_b] {
        run::packages(Some(&it), false, folder.path());
    }
    std::fs::write(folder.path().join("own.ts"), OF_ANYTHING).expect("a file");
    run::check_types(folder.path(), "own.ts");
    let program = folder.path().join("own.ts");
    for engine in run::ENGINES {
        let printed = run::script(engine, program.to_str().expect("UTF-8"), &[]);
        assert_eq!(printed, "[8,[1,2,1],[1,7],[1,1,[5,6]],\"function\"]\n");
    }

    let borrowed = "\"Vec<&'static One<'static>>\" \"alloc::vec::Vec\" \"a::One\"";
    let none = source("c", &[("borrowed", "t7", borrowed)]);
    let error = generate(run::library(), Some(&none), false).map(|_| ());
    let message =
        "in c::borrowed: no package can have the functions of a `Vec<&'static One<'static>>`";
    assert_eq!(error.err().as_deref(), Some(message));
}

/// What a script does with the package of `no_call_borrows_a_value_twice`.
const BORROWS: &str = r#"
import * as c from "./c/index.ts";
import * as std from "./js_std/index.ts";
import { VecRef } from "./js_std/rs.ts";
const seen = (run: () => number): string => {
	try {
		return String(run());
	} catch (error) {
		return String(error).includes("also has as a &mut") ? "refused" : String(error);
	}
};
const [a, b] = [std.Vec_u8_new(), std.Vec_u8_new()];
const [text, more] = [std.RattleString_from_js("a"), std.RattleString_from_js("b")];
const lists = c.lists();
for (let i = 0; i < 2; i++) c.Vec_Vec_u8_push(lists, std.Vec_u8_from_js(Uint8Array.of(i)));
const at = (i: number): std.VecRef<"u8"> => c.Vec_Vec_u8_at(lists, i)[1] ?? a;
// Only a `&mut` that a function gives has this class, and `boundary` gives none of a `Vec` in another.
const mut = (i: number): std.VecRefMut<"u8"> => at(i) as std.VecRefMut<"u8">;
console.log(JSON.stringify([
	[seen(() => c.two(a, b)), seen(() => c.two(a, a)), seen(() => c.two(mut(0), mut(1))), seen(() => c.two(mut(1), mut(1)))],
	[seen(() => c.second(a, b)), seen(() => c.second(a, a)), seen(() => c.first(a, a)), seen(() => c.second(at(0), mut(0)))],
	[seen(() => c.shared(a, a)), seen(() => c.shared(at(0), at(0)))],
	[seen(() => c.texts(text, more)), seen(() => c.texts(text, text))],
	[seen(() => c.maybe(a, 0, undefined)), seen(() => c.maybe(a, 1, b)), seen(() => c.maybe(a, 1, a))],
	[seen(() => c.within(lists, a)), seen(() => c.within(lists, at(1))), seen(() => c.around(at(1), lists))],
	[seen(() => c.three(a, b, a)), seen(() => c.three(b, a, a)), seen(() => c.three(a, a, b))],
]));

const bytes = (...items: number[]): std.Vec<"u8"> => std.Vec_u8_from_js(Uint8Array.from(items));
const slice = std.Vec_u8_as_slice;
const [v, w, empty] = [bytes(1, 2, 3), bytes(4), std.Vec_u8_new()];
const array = Uint8Array.of(1, 2, 3, 4);
const own = std.Vec_u8_from_js_owned(array.subarray(0, 2));
const none = [new Uint8Array(0), 0, 0] as const;

// In the last of two lists, after one that is empty.
const deep = c.deep_lists();
c.Vec_Vec_Vec_u8_push(deep, c.lists());
const inner = c.lists();
for (let i = 0; i < 3; i++) c.Vec_Vec_u8_push(inner, bytes(i, i));
const popped = c.Vec_Vec_u8_pop(inner)[1] ?? a;
c.Vec_Vec_Vec_u8_push(deep, inner);
const leaf = c.Vec_Vec_u8_at(c.Vec_Vec_Vec_u8_at(deep, 1)[1] ?? lists, 1)[1] ?? a;

const maybes = c.maybes();
c.Vec_Option_Vec_u8_push(maybes, 0, undefined);
c.Vec_Option_Vec_u8_push(maybes, 1, bytes(5));
// The number of the variant is before the `Vec`.
const [, someBlock, someIndex] = c.Vec_Option_Vec_u8_at(maybes, 1);
const some = new VecRef<"u8">(someBlock, someIndex + 1);
const pairs = c.pairs();
c.Vec_Array2_Option_Vec_u8_push(pairs, [0, [], 0, 0, 0, 1, ...bytes(6).header]);
const [, pairBlock, pairIndex] = c.Vec_Array2_Option_Vec_u8_at(pairs, 0);
const second = new VecRef<"u8">(pairBlock, pairIndex + 6);
console.log(JSON.stringify([
	[seen(() => c.slice(v, ...slice(w))), seen(() => c.slice(v, ...slice(v))), seen(() => c.slice(v, slice(v)[0], 2, 1)), seen(() => c.slice(empty, ...slice(empty)))],
	[seen(() => c.slice(own, array, 0, 1)), seen(() => c.slice(own, array, 2, 2)), seen(() => c.slice(own, std.Vec_u8_view_js(own), 0, 1))],
	[seen(() => c.before(...slice(w), v)), seen(() => c.before(...slice(v), v))],
	[seen(() => c.str(text, ...std.RattleString_as_str(more))), seen(() => c.str(text, ...std.RattleString_as_str(text)))],
	[seen(() => c.maybe_slice(v, 0, ...none)), seen(() => c.maybe_slice(v, 1, ...slice(w))), seen(() => c.maybe_slice(v, 1, ...slice(v)))],
	[seen(() => c.deep(deep, v)), seen(() => c.deep(deep, leaf)), seen(() => c.deep(deep, popped))],
	[seen(() => c.deep_slice(deep, ...slice(v))), seen(() => c.deep_slice(deep, ...slice(leaf))), seen(() => c.deep_slice(deep, ...slice(popped)))],
	[seen(() => c.in_deep(v, deep)), seen(() => c.in_deep(leaf as std.VecRefMut<"u8">, deep))],
	[seen(() => c.in_maybes(maybes, ...slice(v))), seen(() => c.in_maybes(maybes, ...slice(some)))],
	[seen(() => c.in_pairs(pairs, ...slice(v))), seen(() => c.in_pairs(pairs, ...slice(second)))],
]));
"#;

/// Rattle's own code never lends a value twice if one of the two is a `&mut`, and only the export can see that a caller does.
#[test]
fn no_call_borrows_a_value_twice() {
    const VEC: &str = "\"alloc::vec::Vec\"";
    const STRING: &str = "\"std::string::String\"";
    let list = |it: &str| format!("\"{it}Vec<Vec<u8>>\" {VEC} {VEC}");
    let bytes = |it: &str| format!("\"{it}Vec<u8>\" {VEC}");
    let text = |it: &str| format!("\"{it}String\" {STRING}");
    let maybe = format!("\"Option<&mut Vec<u8>>\" {VEC}");
    let deep = |it: &str| format!("\"{it}Vec<Vec<Vec<u8>>>\" {VEC} {VEC} {VEC}");
    let maybes = |it: &str| format!("\"{it}Vec<Option<Vec<u8>>>\" {VEC} {VEC}");
    let pairs = |it: &str| format!("\"{it}Vec<[Option<Vec<u8>>; 2]>\" {VEC} {VEC}");
    let slice = "\"&[u8]\"".to_string();
    let str = "\"&str\"".to_string();
    let maybe_slice = "\"Option<&[u8]>\"".to_string();
    let functions = [
        ("two", vec![bytes("&mut "), bytes("&mut ")]),
        ("second", vec![bytes("&"), bytes("&mut ")]),
        ("first", vec![bytes("&mut "), bytes("&")]),
        ("shared", vec![bytes("&"), bytes("&")]),
        ("texts", vec![text("&mut "), text("&")]),
        ("maybe", vec![bytes("&mut "), maybe.clone()]),
        ("within", vec![list("&mut "), bytes("&")]),
        ("around", vec![bytes("&"), list("&mut ")]),
        ("three", vec![bytes("&"), bytes("&"), bytes("&mut ")]),
        ("slice", vec![bytes("&mut "), slice.clone()]),
        ("before", vec![slice.clone(), bytes("&mut ")]),
        ("str", vec![text("&mut "), str.clone()]),
        ("maybe_slice", vec![bytes("&mut "), maybe_slice.clone()]),
        ("deep", vec![deep("&mut "), bytes("&")]),
        ("deep_slice", vec![deep("&mut "), slice.clone()]),
        ("in_deep", vec![bytes("&mut "), deep("&")]),
        ("in_maybes", vec![maybes("&mut "), slice.clone()]),
        ("in_pairs", vec![pairs("&mut "), slice.clone()]),
    ];
    // Each `Vec` that a function makes, and its element.
    let makers = [
        ("lists", "t3", list("")),
        ("deep_lists", "t4", deep("")),
        ("maybes", "t5", maybes("")),
        ("pairs", "t6", pairs("")),
    ];
    let mut mir = String::new();
    let mut interface = String::from("crate c \"x86_64-linux\"\n");
    let mut plain = Vec::new();
    for (name, element, ty) in makers {
        mir += &format!(
            "fn c::{name}() -> t7 {{
                 term t0 = u8 term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
                 term t3 = alloc::vec::Vec<t0, t1, t2> term t4 = alloc::vec::Vec<t3, t1, t2>
                 term t5 = core::option::Option<t3> term t6 = [t5; 2] term t7 = alloc::vec::Vec<{element}, t1, t2>
                 let _0: t7 _0 = call js_std::vec::new<{element}>() return _0
             }}\n"
        );
        interface += &format!("public_fn c::{name} {{\nresult {ty}\n}}\n");
        plain.push(format!("c::{name}"));
    }
    for (name, types) in &functions {
        let takes: Vec<String> = (types.iter().enumerate())
            .map(|(at, it)| {
                let of = [&maybe, &slice, &str, &maybe_slice].map(|of| of == it);
                let ty = match of {
                    [true, ..] => "t1",
                    [_, true, ..] => "t3",
                    [_, _, true, _] => "t4",
                    [.., true] => "t5",
                    _ => "t0",
                };
                format!("_{at}: {ty}")
            })
            .collect();
        mir += &format!(
            "fn c::{name}({}) -> u32 {{
                 term t0 = non_null term t1 = core::option::Option<t0> term t2 = u8
                 term t3 = core::slice::RefSlice<t2> term t4 = core::str::RefStr term t5 = core::option::Option<t3>
                 return 7:u32
             }}\n",
            takes.join(", ")
        );
        interface += &format!("public_fn c::{name} {{\n");
        for (name, it) in ["x", "y", "z"].iter().zip(types) {
            interface += &format!("parameter {name} {it}\n");
        }
        interface += "result \"u32\"\n}\n";
        plain.push(format!("c::{name}"));
    }
    let own = Source {
        name: "c".into(),
        package: rattle_fixtures::package("c", &interface, &mir).expect("a package"),
        exports: Exports {
            plain,
            ..Exports::default()
        },
    };
    let wanted = "[[\"7\",\"refused\",\"7\",\"refused\"],[\"7\",\"refused\",\"refused\",\"refused\"],[\"7\",\"7\"],\
                  [\"7\",\"refused\"],[\"7\",\"7\",\"refused\"],[\"7\",\"refused\",\"refused\"],\
                  [\"refused\",\"refused\",\"7\"]]\n\
                  [[\"7\",\"refused\",\"refused\",\"7\"],[\"refused\",\"7\",\"refused\"],[\"7\",\"refused\"],\
                  [\"7\",\"refused\"],[\"7\",\"7\",\"refused\"],[\"7\",\"refused\",\"7\"],[\"7\",\"refused\",\"7\"],\
                  [\"7\",\"refused\"],[\"7\",\"refused\"],[\"7\",\"refused\"]]\n";
    for is_debug in [false, true] {
        let folder = tempfile::tempdir().expect("a folder");
        run::packages(Some(&own), is_debug, folder.path());
        let program = folder.path().join("own.ts");
        std::fs::write(&program, BORROWS).expect("a file");
        run::check_types(folder.path(), "own.ts");
        for engine in run::ENGINES {
            let printed = run::script(engine, program.to_str().expect("UTF-8"), &[]);
            assert_eq!(printed, wanted);
        }
    }
}

/// Two crates have to have been proven with the same library, and their packages written with the same one.
#[test]
fn another_library_is_refused() {
    let mut own = boundary();
    let len = own
        .package
        .program
        .functions
        .get_mut("alloc::vec::impl-Vec-T-A-2::len");
    let body = len.expect("a `len`").body.as_mut().expect("its body");
    let zero = Rvalue::Operand(Operand::Constant(0, Ty::Usize));
    body.insert(0, Statement::Assign(1, zero));
    let error = generate(run::library(), Some(&own), false).map(|_| ());
    let error = error.expect_err("the two aren't one program");
    assert!(
        error.contains("alloc::vec::impl-Vec-T-A-2::len isn't the same in both programs"),
        "{error}"
    );

    // The second takes only the runtime.
    let varint = Source::read(&run::source("varint")).expect("its proof");
    for own in [boundary(), varint] {
        let folder = tempfile::tempdir().expect("a folder");
        run::packages(Some(&own), false, folder.path());
        let text = format!("export * from \"./{}/index.ts\";\n", own.name);
        std::fs::write(folder.path().join("packages.ts"), text).expect("a file");
        run::succeeds(&mut bundle(folder.path()));
        run::packages(None, true, folder.path());
        let output = bundle(folder.path()).output().expect("it starts");
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "a package loads with another library"
        );
        assert!(errors.contains("No matching export"), "{errors}");
    }
}
