use super::*;

/// A folder of its own, which goes with it.
pub(crate) struct Folder(PathBuf);

impl Folder {
    pub(crate) fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let folder = std::env::temp_dir().join(format!("migrate-{}-{name}", std::process::id()));
        for (path, text) in files {
            let path = folder.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Folder(folder)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    /// The files below it with their text.
    pub(crate) fn all(&self, folder: &str) -> Vec<(String, String)> {
        let folder = self.0.join(folder);
        let name = |it: &PathBuf| it.strip_prefix(&folder).unwrap().display().to_string();
        files::below(&folder)
            .unwrap()
            .iter()
            .map(|it| (name(it), files::read(it).unwrap()))
            .collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_crate_becomes_rt_files() {
    let lib = "#![warn(missing_docs)]\n#[cfg(feature = \"lab\")]\nmod lab;\nmod a;\n#[cfg(test)]\nmod test;\n";
    let a = "mod b;\n#[must_use]\npub fn f(x: u8) -> u8 {\n    debug_assert!(x > 1);\n    x\n}\n";
    let kept = "#[inline]\nfn allow() {}\n";
    let folder = Folder::new(
        "rt-files",
        &[
            ("src/lib.rs", lib),
            ("src/a/mod.rs", a),
            ("src/a/b.rs", kept),
            ("src/lab.rs", "#![cfg(feature = \"lab\")]\n"),
            ("src/data.bin", "1"),
        ],
    );
    let (from, to) = (folder.path().join("src"), folder.path().join("new"));
    assert!(
        run(&from, &to, &[])
            .unwrap_err()
            .contains("the crate has no feature `lab`")
    );
    assert!(!to.exists());

    let outcome = run(&from, &to, &["--off", "feature=lab"]).unwrap();
    assert_eq!((outcome.changes, outcome.left.len()), (4, 1));
    let expected = [
        ("a/b.rt", kept),
        ("a.rt", "mod b;\npub fn f(x: u8) -> u8 {\n    x\n}\n"),
        ("data.bin", "1"),
        ("lib.rt", "mod a;\n"),
    ];
    assert_eq!(
        folder.all("new"),
        expected.map(|(path, text)| (path.to_owned(), text.to_owned()))
    );
    assert!(
        run(&from, &to, &["--off", "feature=lab"])
            .unwrap_err()
            .ends_with("is already there")
    );
}

#[test]
fn what_would_get_lost_is_refused() {
    let refused = |name: &str, files: &[(&str, &str)]| {
        let folder = Folder::new(name, files);
        let error = run(&folder.path().join("src"), &folder.path().join("new"), &[]).unwrap_err();
        assert!(!folder.path().join("new").exists());
        error
    };
    assert!(
        refused("path", &[("src/lib.rs", "#[path = \"b.rs\"]\nmod a;\n")])
            .contains("lib.rs:1: a .rt file can't")
    );
    assert!(
        refused("twice", &[("src/a.rs", ""), ("src/a/mod.rs", "")])
            .starts_with("two files would become")
    );
    assert!(refused("kani", &[("src/lib.rs", "\n#[cfg(kani)]\nmod a;\n")]).contains("lib.rs:2: "));
}

#[test]
fn conditions_are_names_or_features() {
    assert!(conditions(&["--on", "feature=a", "--off", "kani"]).is_ok());
    assert!(conditions(&["--on"]).is_err());
    assert!(conditions(&["--on", "target_os=\"macos\""]).is_err());
    assert!(conditions(&["--off", "unix"]).is_err());
    assert!(conditions(&["--on", "test"]).is_err());
}

#[test]
fn neither_lints_of_other_builds_nor_sized_stay() {
    let stripped = |text: &str| {
        let conditions = conditions(&["--off", "feature=async"]).unwrap();
        let options = conditions::Options {
            conditions: &conditions,
            removes_debug_asserts: true,
        };
        without_lints_and_sized(&conditions::run(text, &options).unwrap().unwrap()).unwrap()
    };
    // As in moq-net.
    let lint =
        "#[cfg_attr(not(any(feature = \"async\", test)), expect(dead_code, reason = \"a\"))]\n";
    assert_eq!(stripped(&format!("{lint}fn f() {{}}\n")), "fn f() {}\n");
    assert_eq!(
        stripped("#![cfg_attr(not(test), warn(clippy::panic))]\nfn f() {}\n"),
        "fn f() {}\n"
    );
    assert_eq!(
        stripped("#[cfg_attr(not(test), allow(dead_code), derive(Clone))]\nstruct A;\n"),
        "#[derive(Clone)]\nstruct A;\n"
    );

    for (old, new) in [
        ("trait A<V>: Sized {}", "trait A<V> {}"),
        ("trait A: Sized + B {}", "trait A: B {}"),
        ("trait A: B + Sized + C + Sized {}", "trait A: B + C {}"),
        ("trait A: Sized + Sized {}", "trait A {}"),
        ("fn f<T: Sized>() {}", "fn f<T>() {}"),
        ("fn f<T: ?Sized>() {}", "fn f<T>() {}"),
        ("struct A<T: B + ?Sized>(T);", "struct A<T: B>(T);"),
        ("trait A { type B: ?Sized; }", "trait A { type B; }"),
        (
            "fn f(a: &(impl Fn(u8) + ?Sized), b: impl ?Sized + A) {}",
            "fn f(a: &(impl Fn(u8)), b: impl A) {}",
        ),
        ("fn f() where A: Sized {}", "fn f() where A: Sized {}"),
    ] {
        assert_eq!(stripped(old), new);
    }
}

/// As in kuic, whose tests have fixtures with `#[path]` and `#[kio::test]`.
#[test]
fn files_only_of_tests_go() {
    let lib = "mod a;\nmod shared;\nmod whole;\nmod b {\n    mod c;\n    #[cfg(test)]\n    mod d;\n}\n#[cfg(test)]\nmod test;\n";
    let a = "fn f() {}\n#[cfg(test)]\n#[path = \"a/fixture/model.rs\"]\nmod model;\n";
    let folder = Folder::new(
        "tests",
        &[
            ("src/lib.rs", lib),
            ("src/a.rs", a),
            // Its conditions and paths would be errors.
            ("src/a/fixture/model.rs", "#[path = \"x.rs\"]\nmod next;\n"),
            ("src/a/fixture/x.rs", "#[cfg(loom)]\nfn f() {}\n"),
            ("src/shared.rs", "fn shared() {}\n"),
            ("src/whole.rs", "#![cfg(test)]\nmod inner;\n"),
            ("src/whole/inner.rs", "#[cfg(loom)]\nfn f() {}\n"),
            ("src/b/c.rs", "fn c() {}\n"),
            ("src/b/d.rs", "#[kio::test]\nfn d() {}\n"),
            (
                "src/test/mod.rs",
                "#[path = \"../shared.rs\"]\nmod shared;\nmod more;\n",
            ),
            ("src/test/more.rs", ""),
            ("src/bin/tool.rs", "fn main() {}\n"),
            ("src/unnamed.rs", "fn f() {}\n"),
        ],
    );
    let (from, to) = (folder.path().join("src"), folder.path().join("new"));
    let outcome = run(&from, &to, &[]).unwrap();
    let expected = [
        ("a.rt", "fn f() {}\n"),
        ("b/c.rt", "fn c() {}\n"),
        ("bin/tool.rt", "fn main() {}\n"),
        ("lib.rt", "mod a;\nmod shared;\nmod b {\n    mod c;\n}\n"),
        ("shared.rt", "fn shared() {}\n"),
        ("unnamed.rt", "fn f() {}\n"),
    ];
    assert_eq!(
        folder.all("new"),
        expected.map(|(path, text)| (path.to_owned(), text.to_owned()))
    );
    let left: Vec<_> = outcome
        .left
        .iter()
        .map(|it| it.rsplit_once("src/").unwrap().1)
        .collect();
    let gone = "only a module that goes has it";
    assert_eq!(
        left,
        [
            format!("a/fixture/model.rs: {gone}"),
            format!("a/fixture/x.rs: {gone}"),
            format!("b/d.rs: {gone}"),
            format!("test/mod.rs: {gone}"),
            format!("test/more.rs: {gone}"),
            format!("whole/inner.rs: {gone}"),
            "whole.rs: its `#![cfg]` is false".to_owned(),
        ]
    );
}
