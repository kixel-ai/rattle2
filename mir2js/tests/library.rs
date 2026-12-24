//! The package that all others import: that it does what Rattle's interpreter did with its MIR, and that a value goes from it into
//! another package and back.

mod run;

use mir2js::{Exports, Source, generate};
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
        let left = run::replays(&module, &run::source(run::LIBRARY), &[]);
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

/// All of the above and each crate's calls once more, in headless Chromium.
#[test]
fn in_chromium() {
    let folder = tempfile::tempdir().expect("a folder");
    let names = ["js_std", "boundary", "comb", "kuic_base", "spike", "varint"];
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
    let source = |name: &str, function: &str, body: &str, interface: &str| {
        Source {
        name: name.into(),
        mir: format!(
            "fn js_std::more(_0: u64) -> u64 {{ let _1: u64 _1 = add.wrapping u64 _0, 5:u64 return _1 }}
             fn {name}::{function}(_0: u64) -> u64 {{ let _1: u64 {body} return _1 }}"
        ),
        interface: format!(
            "crate {name} \"x86_64-linux\"\n{interface}public_fn {name}::{function} {{\n\
             parameter x \"u64\"\nresult \"u64\"\n}}\n"
        ),
        exports: Exports {
            plain: vec![format!("{name}::{function}")],
            ..Exports::default()
        },
    }
    };
    let object = "public_type js_std::Object {\nfield \"number\" \"u32\" private\n}\n";
    let library = source("js_std", "seven", "_1 = call js_std::more(7:u64)", object);
    let own = source("c", "most", "_1 = call js_std::more(_0)", "");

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
    let left = run::replays(&folder.path().join("c"), &crate_, &[]);
    assert_eq!(left, run::Left::default());
}

/// Two packages have a `Vec` of the same struct, and each has the functions for it.
#[test]
fn a_vec_of_another_crates_type() {
    const ONE: &str = "public_type a::One {\nlifetime \"'a\"\nderive \"Clone\"\nderive \"Copy\"\nfield \"it\" \"u32\" public\n}\n";
    const SAME: &str = "
        type a::One { variant(u32) }
        fn NAME {
            term t0 = a::One term t1 = alloc::alloc::Global term t2 = impl \"alloc::alloc::impl-Allocator-for-Global\"
            term t3 = alloc::vec::Vec<t0, t1, t2>";
    let source = |name: &str, function: &str, types: &str, body: &str, interface: &str| {
        let head = format!("{name}::{function}{types}");
        Source {
            name: name.into(),
            mir: format!("{} {body} }}", SAME.replace("NAME", &head)),
            interface: format!(
                "crate {name} \"x86_64-linux\"\npublic_fn {name}::{function} {{\n{interface}}}\n{ONE}"
            ),
            exports: Exports {
                plain: vec![format!("{name}::{function}")],
                ..Exports::default()
            },
        }
    };
    let vec = "\"Vec<One<'_>>\" \"alloc::vec::Vec\" \"a::One\"\n";
    let made = "let _0: t3 _0 = call js_std::vec::new<t0>() return _0";
    let own = source("a", "made", "() -> t3", made, &format!("result {vec}"));
    let count = "let _1: usize _1 = call js_std::vec::len<t0>(_0) return _1";
    let taken = format!("parameter all \"&{}result \"usize\"\n", &vec[1..]);
    let other = source("b", "count", "(_0: non_null) -> usize", count, &taken);

    let folder = tempfile::tempdir().expect("a folder");
    for own in [own, other] {
        run::packages(Some(&own), false, folder.path());
    }
    let text = "\
        import * as a from \"./a/index.ts\";\nimport * as b from \"./b/index.ts\";\n\
        const all = a.made();\nb.Vec_One_push(all, 7);\na.Vec_One_push(all, 8);\n\
        const [, last]: [number, number] = a.Vec_One_pop(all);\n\
        console.log(b.count(all), last, b.Vec_One_get(all, 0)[1]);\n";
    std::fs::write(folder.path().join("both.ts"), text).expect("a file");
    run::check_types(folder.path(), "both.ts");
    let program = folder.path().join("both.ts");
    let printed = run::script(run::ENGINES[0], program.to_str().expect("UTF-8"), &[]);
    assert_eq!(printed, "1 8 7\n");
}

/// Two crates have to have been proven with the same library, and their packages written with the same one.
#[test]
fn another_library_is_refused() {
    let mut own = boundary();
    let len = own
        .mir
        .find("fn \"alloc::vec::impl-Vec-T-A-2::len\"")
        .expect("a `len`");
    let end = len + own.mir[len..].find("    return ").expect("its end");
    own.mir.insert_str(end, "    _1 = 0:usize\n");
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

/// A `Vec` that no package has functions for has no use for a caller.
#[test]
fn a_vec_that_nobody_has() {
    let mut own = boundary();
    own.exports = Exports {
        plain: vec!["boundary::aliases::logged".into()],
        ..Exports::default()
    };
    let error = generate(run::library(), Some(&own), false).map(|_| ());
    let error = error.expect_err("nobody has a `Vec` of these");
    assert_eq!(
        error, "in boundary::aliases::logged: no package has the functions of a `Vec<(u16, bool)>`",
        "a `Vec` that nobody has"
    );
}
