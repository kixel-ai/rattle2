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
