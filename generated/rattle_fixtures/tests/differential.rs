//! The same structural observer runs on Rust's AST and inside the Rattle program.
#![cfg(not(miri))]

use std::path::{Path, PathBuf};
use std::process::Command;

use rattle_ir::pkg::Package;
use rattle_ir::proof;
use rattle_ir::syntax::{CalleeId, OpenedId, StmtId};

#[path = "../../../rattle/rattle_fixtures/src/snapshot.rt"]
mod snapshot;

// The Rust reader keeps the site index private but shows it in Debug.
macro_rules! site {
    ($ty:ty) => {
        impl snapshot::Emit for $ty {
            fn emit(&self, out: &mut Vec<u8>) {
                let debug = format!("{self:?}");
                let index = debug
                    .strip_prefix(concat!(stringify!($ty), "("))
                    .unwrap()
                    .strip_suffix(')')
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
                index.emit(out);
            }
        }
    };
}
site!(CalleeId);
site!(OpenedId);
site!(StmtId);

fn canonical(types: &mut rattle_ir::types::Types<'_>, id: rattle_ir::types::Id) -> Option<String> {
    let same = types.in_rattle(id);
    Some(types.name(same))
}

fn files(pattern: &str) -> Vec<PathBuf> {
    let root = Path::new("../..");
    let output = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-zco", "--exclude-standard", "--", pattern])
        .output()
        .unwrap();
    assert!(output.status.success());
    let paths: Vec<_> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .split_terminator('\0')
        .map(|file| root.join(file))
        .collect();
    assert!(!paths.is_empty(), "no inputs matched {pattern}");
    paths
}

fn agree(name: &Path, request: &[u8], expected: &Package) {
    let want = snapshot::snapshot(&expected.program, &expected.interface);
    let got = rattle_fixtures::replay(request);
    assert!(!got.is_empty(), "refused {}", name.display());
    let first = want.iter().zip(&got).position(|(a, b)| a != b);
    assert_eq!(first, None, "first differing byte in {}", name.display());
    assert_eq!(
        got.len(),
        want.len(),
        "truncated or extra data in {}",
        name.display()
    );
}

#[test]
fn packages() {
    let store = proof::store().unwrap();
    let paths = files("rattle/*/mir/rpkg.sha256");
    for path in &paths {
        let folder = path.parent().unwrap().parent().unwrap();
        let digest = proof::committed(folder).unwrap();
        let packed = std::fs::read(store.join(proof::file_name(&digest))).unwrap();
        let json = proof::json(folder).unwrap();
        let package = Package::read(&json).unwrap();
        let mut request = format!("z{}\0{digest}\0", json.len()).into_bytes();
        request.extend(packed);
        agree(path, &request, &package);

        let mut print = vec![b't'];
        print.extend_from_slice(&json);
        let text = rattle_ir::pkg::text(&json, &[]).unwrap();
        assert!(
            rattle_fixtures::replay(&print) == text.as_bytes(),
            "MIR text differs for {}",
            path.display()
        );
    }
    eprintln!("compared {} committed packages", paths.len());
}

#[test]
fn mir() {
    let paths = files("mir2llvm/tests/*.mir");
    for path in &paths {
        let mir = std::fs::read_to_string(path).unwrap();
        let pkg = oracle::package("fixture", "", &mir).unwrap();
        agree(path, format!("m{mir}").as_bytes(), &pkg);
    }
    eprintln!("compared {} MIR fixtures", paths.len());
}

#[test]
fn selected_mir() {
    let json = proof::json(Path::new("../../rattle/boundary")).unwrap();
    let pkg = Package::read(&json).unwrap();
    let name = pkg.interface.types["boundary::direct::Stride"]
        .equality
        .as_ref()
        .unwrap()
        .method_path
        .clone();
    let expected = rattle_ir::pkg::text(&json, std::slice::from_ref(&name)).unwrap();
    assert!(!expected.is_empty());
    let mut input = format!("s{name}\0").into_bytes();
    input.extend_from_slice(&json);
    assert!(rattle_fixtures::replay(&input) == expected.as_bytes());
    assert!(rattle_ir::pkg::text(&json, &["absent".into()]).is_err());
    assert!(rattle_fixtures::replay(&[&b"sabsent\0"[..], &json].concat()).is_empty());
}

#[test]
fn interfaces() {
    for text in [
        "public_fn c::f {\nparameter it \"Option<&[u8]>\"\nresult \"u32\"\nclause \"ensures\"\n}",
        "public_type c::Point {\nderive \"Copy\"\nfield \"x\" \"u32\" public\n}",
        "public_impl c \"From<u32>\" for \"T\"",
    ] {
        let pkg = oracle::package("fixture", text, "").unwrap();
        agree(Path::new(text), format!("f{text}").as_bytes(), &pkg);
    }
}

#[test]
fn reject_bad_inputs() {
    for text in [
        "mtype Bad { variant (u8, u32) order [0, 0] }",
        "fpublic_fn c::f {",
        "p{}",
    ] {
        assert!(rattle_fixtures::replay(text.as_bytes()).is_empty());
    }
}

fn compare(op: u8, input: &[u8], expected: &impl snapshot::Emit) {
    let mut want = Vec::new();
    expected.emit(&mut want);
    let got = rattle_fixtures::replay(&[&[op], input].concat());
    assert!(!want.is_empty());
    assert!(got == want, "different response to {}", char::from(op));
}

#[test]
fn shims() {
    use serde_json::{Value, json};
    let bytes = include_bytes!("../../../mir2llvm/tests/shims/example.json");
    let program = rattle_ir::pkg::hosted(bytes).unwrap();
    assert_eq!(program.shims.len(), 21);
    compare(b'h', bytes, &program);
    let whole: Value = serde_json::from_slice(bytes).unwrap();
    let reject = |input: &Value| {
        let bytes = serde_json::to_vec(input).unwrap();
        assert!(rattle_ir::pkg::hosted(&bytes).is_err());
        assert!(rattle_fixtures::replay(&[&b"h"[..], &bytes].concat()).is_empty());
    };
    for (key, value) in [
        ("function", json!("hosted_example::other")),
        ("function", json!("hosted_example::mix")),
        ("adapter", json!("#1")),
        ("slices", json!([])),
        ("symbol", json!("abort")),
        ("symbol", json!("rattle_shim_a\" b")),
        ("more", json!(true)),
    ] {
        let mut changed = whole.clone();
        let own = changed["shims"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|it| it["function"] == "hosted_example::spill")
            .unwrap();
        own[key] = value;
        reject(&changed);
    }
    let mut duplicated = whole.clone();
    duplicated["shims"][1] = whole["shims"][0].clone();
    reject(&duplicated);
    let mut changed = whole;
    changed["hosted_version"] = json!(rattle_ir::pkg::HOSTED_VERSION + 1);
    reject(&changed);
}

#[test]
fn joins_and_marks() {
    use rattle_ir::parse::parse;
    let left = "fn f(_0: usize) -> usize { return _0 }";
    let right = "fn g() -> usize { return 7:usize }";
    let mut joined = parse(left).unwrap();
    joined.join(parse(right).unwrap()).unwrap();
    compare(b'j', format!("{left}\0{right}").as_bytes(), &joined);
    let conflict = "fn f(_0: usize) -> usize { return 7:usize }";
    assert!(joined.join(parse(conflict).unwrap()).is_err());
    assert!(rattle_fixtures::replay(format!("j{left}\0{conflict}").as_bytes()).is_empty());

    let public = "public_fn c::f {\nresult \"u32\"\n}";
    let more = "public_fn c::g {\nresult \"u32\"\n}";
    let mut api = oracle::interface("c", public).unwrap();
    api.join(oracle::interface("c", more).unwrap()).unwrap();
    compare(b'i', format!("{public}\0{more}").as_bytes(), &api);
    let conflict = public.replace("u32", "u64");
    assert!(
        api.join(oracle::interface("c", &conflict).unwrap())
            .is_err()
    );
    assert!(rattle_fixtures::replay(format!("i{public}\0{conflict}").as_bytes()).is_empty());

    let marked = "fn f(_0: usize) -> usize { _0 = 9223372036854775809:usize return _0 }";
    for original in [left, right] {
        let marks = rattle_ir::marks::marks(parse(marked).unwrap(), &parse(original).unwrap());
        assert_eq!(marks.contains_key("f"), original == left);
        compare(b'l', format!("{marked}\0{original}").as_bytes(), &marks);
    }
}

#[test]
fn witness_arms() {
    use std::collections::HashSet;
    for name in ["Step", "Other"] {
        let text = format!(
            "impl I {{ trait Step }} fn apply() -> u32 {{ term t0 = impl I let _0: u32 _0 = call method t0.{name}.0() return _0 }}"
        );
        let program = rattle_ir::parse::parse(&text).unwrap();
        let function = &program.functions["apply"];
        let mut types = rattle_ir::types::Types::new(&program);
        let env = types.instantiate(&function.generics, &[], 0).unwrap();
        let fits = rattle_ir::arms::fits(
            &mut types,
            &mut HashSet::new(),
            function.body.as_ref().unwrap(),
            &env,
        );
        assert_eq!(fits, name == "Step");
        compare(b'a', format!("apply\0{text}").as_bytes(), &fits);
    }
}

#[test]
fn modules_and_stdlib() {
    use rattle_ir::modules;
    use snapshot::Emit;
    use std::collections::BTreeMap;
    let files: BTreeMap<String, Vec<u8>> = [
        ("src/lib.rt", "mod shared; // mod program;"),
        ("src/main.rt", "mod program;"),
        ("src/shared.rt", "unsafe extern \"Rattle\" { fn f(); }"),
        ("src/program.rt", "unsafe extern \"C\" { fn g(); }"),
        ("src/test.rt", "/* extern */"),
        ("proofs/ForTests.antt", ""),
    ]
    .map(|(path, text)| (path.to_owned(), text.as_bytes().to_vec()))
    .into();
    let only = modules::of_program(&files);
    assert!(only.contains("src/program.rt") && !only.contains("src/shared.rt"));
    let mut out = Vec::new();
    files
        .keys()
        .map(|path| only.contains(path))
        .collect::<Vec<_>>()
        .emit(&mut out);
    let mut request = vec![b'o'];
    for (path, source) in files {
        if request.len() > 1 {
            request.push(0);
        }
        request.extend(path.as_bytes());
        request.push(b'\n');
        request.extend_from_slice(&source);
        modules::is_for_tests(&path).emit(&mut out);
        modules::may_declare_foreign(&source).emit(&mut out);
        modules::declares_foreign(&source).emit(&mut out);
        modules::needs_image(&source).emit(&mut out);
    }
    assert_eq!(rattle_fixtures::replay(&request), out);
    let steps = include_str!("../../../rattle/steps.py");
    compare(
        b'd',
        steps.as_bytes(),
        &rattle_ir::stdlib::digest(steps).unwrap(),
    );
    let broken = steps.replace("make_stdlib(pool)", "unknown(pool)");
    assert!(rattle_ir::stdlib::digest(&broken).is_err());
    assert!(rattle_fixtures::replay(format!("d{broken}").as_bytes()).is_empty());
}

#[test]
fn schema_requires_private_ownership_and_equality() {
    use serde_json::Value;
    let json = proof::json(Path::new("../../rattle/boundary")).unwrap();
    let mut small: Value = serde_json::from_slice(&json).unwrap();
    let name = "boundary::direct::Stride";
    small["program"] = serde_json::json!([]);
    let api = &mut small["interface"];
    api["types"] = serde_json::json!({name: api["types"][name]});
    assert_eq!(api["types"][name]["equality"]["is_eq"], true);
    let bytes = serde_json::to_vec(&small).unwrap();
    let pkg = Package::read(&bytes).unwrap();
    agree(Path::new(name), &[&b"p"[..], &bytes].concat(), &pkg);

    for (pointer, field) in [
        ("/interface", "private_owns"),
        ("/interface/types/boundary::direct::Stride", "equality"),
        (
            "/interface/types/boundary::direct::Stride/equality",
            "is_eq",
        ),
        (
            "/interface/types/boundary::direct::Stride/equality",
            "method_path",
        ),
    ] {
        let mut changed = small.clone();
        changed
            .pointer_mut(pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(field)
            .unwrap();
        let bytes = serde_json::to_vec(&changed).unwrap();
        assert!(Package::read(&bytes).is_err());
        assert!(rattle_fixtures::replay(&[&b"p"[..], &bytes].concat()).is_empty());
    }
}
