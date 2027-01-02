use super::*;
use tempfile::TempDir;

fn words(dir: PathBuf) -> Init {
    Init {
        dir,
        name: None,
        repository: None,
        mir_url: None,
    }
}

fn git(folder: &Path, words: &[&str]) -> String {
    output(toolchain::git().arg("-C").arg(folder).args(words)).unwrap()
}

fn read(folder: &Path, path: &str) -> String {
    fs::read_to_string(folder.join(path)).unwrap()
}

#[test]
fn a_new_folder_becomes_a_repository() {
    let folder = TempDir::new().unwrap();
    let dir = folder.path().join("deep/My-Codec");
    let made = init(&words(dir.clone())).unwrap();
    assert_eq!(made.name, "my_codec");
    assert_eq!(made.repository, "local/my_codec");
    assert!(dir.join(".git").is_dir());
    assert_eq!(read(&dir, ".gitignore"), ".tmp/\n");
    assert_eq!(read(&dir, ".gitattributes"), "rattle/** -text\n");

    let repo = Repo::at(fs::canonicalize(&dir).unwrap()).unwrap();
    let manifest = repo.manifest().unwrap();
    let (root, ours) = (manifest.root(), bundle::root().unwrap());
    assert_eq!(root.repository.as_deref(), Some("local/my_codec"));
    assert_eq!(root.mir_url, ours.mir_url);
    assert_eq!(
        manifest.chain("my_codec").unwrap(),
        ["rattle/record", "rattle/my_codec"]
    );
    // Git lists them before any commit, so a proof sees them.
    let files: Vec<_> = repo.listed("rattle").unwrap().into_iter().collect();
    let own = [
        "proofs/Lib.antt",
        "snek.toml",
        "src/calls.rt",
        "src/lib.rt",
        "src/main.rt",
        "src/numbers.rt",
    ];
    assert_eq!(files, own.map(|it| format!("rattle/my_codec/{it}")));
}

#[test]
fn a_checkout_stays_the_same_one() {
    let folder = TempDir::new().unwrap();
    let root = folder.path();
    git(root, &["init", "-q"]);
    git(root, &["remote", "add", "origin", "git@github.com:o/r.git"]);
    fs::write(root.join(".gitignore"), "target").unwrap();
    fs::write(root.join(".gitattributes"), "rattle/**  -text\n").unwrap();
    // One in a folder of it is still in it.
    let dir = root.join("inside");
    let mut asked = words(dir.clone());
    asked.name = Some("demo".to_owned());
    assert_eq!(init(&asked).unwrap().repository, "o/r");
    assert!(!dir.join(".git").exists());

    asked.dir = root.to_owned();
    asked.repository = Some("other/name".to_owned());
    asked.mir_url = Some("https://store.test/mir/".to_owned());
    assert_eq!(init(&asked).unwrap().repository, "other/name");
    assert!(read(root, "snek.toml").contains("mir-url = \"https://store.test/mir\""));
    assert_eq!(read(root, ".gitignore"), "target\n.tmp/\n");
    assert_eq!(read(root, ".gitattributes"), "rattle/**  -text\n");
}

#[test]
fn it_replaces_nothing() {
    let folder = TempDir::new().unwrap();
    let mut asked = words(folder.path().join("a"));
    asked.name = Some("demo".to_owned());
    init(&asked).unwrap();
    let main = asked.dir.join("rattle/demo/src/main.rt");
    fs::write(&main, "mine").unwrap();
    let refused = init(&asked).unwrap_err().to_string();
    assert!(refused.contains("snek.toml is there already"), "{refused}");
    fs::remove_file(asked.dir.join("snek.toml")).unwrap();
    let refused = init(&asked).unwrap_err().to_string();
    assert!(refused.contains("demo is there already"), "{refused}");
    assert!(!asked.dir.join("snek.toml").exists());
    assert_eq!(fs::read_to_string(main).unwrap(), "mine");

    // Empty ones hold nothing.
    asked.dir = folder.path().join("b");
    fs::create_dir_all(asked.dir.join("rattle/demo")).unwrap();
    fs::write(asked.dir.join("snek.toml"), "").unwrap();
    init(&asked).unwrap();
}

#[test]
fn what_it_refuses_leaves_nothing() {
    let folder = TempDir::new().unwrap();
    let dir = folder.path().join("a");
    let mut all = Vec::new();
    for name in [
        "", "A", "a-b", "_a", "1a", "a/b", "é", "core", "std", "alloc", "arena", "record",
        "mirtext", "fn", "ghost",
    ] {
        let mut it = words(dir.clone());
        it.name = Some(name.to_owned());
        all.push(it);
    }
    for repository in [
        "",
        "o",
        "o/r/s",
        "o/",
        "/r",
        "o/..",
        "o/r\"",
        "o /r",
        "https://a.test/o/r",
    ] {
        let mut it = words(dir.clone());
        it.repository = Some(repository.to_owned());
        all.push(it);
    }
    for url in ["", "http://a.test", "https://a.test/\"", "https://u@a.test"] {
        let mut it = words(dir.clone());
        it.mir_url = Some(url.to_owned());
        all.push(it);
    }
    for it in all {
        let shown = (&it.name, &it.repository, &it.mir_url);
        assert!(init(&it).is_err(), "{shown:?}");
        assert!(!dir.exists(), "{shown:?}");
    }
}

#[test]
fn a_folder_names_its_crate() {
    for (folder, name) in [
        ("demo", "demo"),
        ("/x/My.Codec-2", "my_codec_2"),
        ("2fast", "fast"),
        ("std", "hello"),
        ("bump", "bump"),
        ("match", "hello"),
        ("123", "hello"),
        ("été", "t"),
        ("/", "hello"),
    ] {
        assert_eq!(named_as(Path::new(folder)), name, "{folder}");
    }
}

#[test]
fn an_origin_names_its_repository() {
    for (url, repository) in [
        ("https://github.com/o/r.git", Some("o/r")),
        ("https://user@github.com/o/r/", Some("o/r")),
        ("ssh://git@github.com:22/o/r.git", Some("o/r")),
        ("git@github.com:o/r.git", Some("o/r")),
        ("work:o/r.js", Some("o/r.js")),
        ("https://gitlab.test/a/b/c", None),
        ("file:///o/r", None),
        ("/o/r", None),
        ("../o/r", None),
        ("C:/o", None),
        ("./a:o/r", None),
        ("git@github.com:o/r s", None),
    ] {
        assert_eq!(repository_of(url).as_deref(), repository, "{url}");
    }
}

#[test]
fn it_says_what_to_run() {
    let made = Made {
        name: "demo".to_owned(),
        repository: "o/r".to_owned(),
    };
    let here = next_steps(Path::new("."), &made, true);
    for command in [
        "snek toolchain ",
        "snek check demo ",
        "snek prove --write demo ",
        "snek rs emit demo ",
        "snek ffi demo --lang python ",
    ] {
        assert!(here.contains(command), "{here}");
    }
    assert!(!here.contains("cd ") && !here.contains("can't prove"));
    let there = next_steps(Path::new("a/b"), &made, false);
    assert!(there.contains("cd a/b ") && there.contains("can't prove on this host"));
}

#[test]
fn a_place_where_the_crate_could_not_be_used_is_refused() {
    let folder = TempDir::new().unwrap();
    let outer = folder.path().join("outer");
    let mut asked = words(outer.clone());
    asked.name = Some("demo".to_owned());
    init(&asked).unwrap();
    asked.dir = outer.join("rattle");
    let refused = init(&asked).unwrap_err().to_string();
    assert!(refused.contains("each snek.toml is a crate's"), "{refused}");
    assert!(!asked.dir.join("snek.toml").exists());
    asked.dir = outer.join("rattle/other");
    let refused = init(&asked).unwrap_err().to_string();
    assert!(refused.contains("each snek.toml is a crate's"), "{refused}");
    assert!(!asked.dir.exists());
    assert_eq!(
        Repo::at(outer.clone())
            .unwrap()
            .manifest()
            .unwrap()
            .crates()
            .count(),
        2
    );
    // Beside the crates it is a repository of its own.
    asked.dir = outer.join("examples");
    init(&asked).unwrap();

    let home = folder.path().join("home");
    fs::create_dir(&home).unwrap();
    git(&home, &["init", "-q"]);
    fs::write(home.join(".gitignore"), "*\n").unwrap();
    asked.dir = home.join("demo");
    let refused = init(&asked).unwrap_err().to_string();
    assert!(
        refused.contains("ignores rattle/demo/snek.toml"),
        "{refused}"
    );
    assert!(!asked.dir.exists());
}

#[cfg(unix)]
#[test]
fn a_file_that_gets_a_line_stays_the_same_file() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let folder = TempDir::new().unwrap();
    let shared = folder.path().join("shared");
    fs::write(&shared, "target\n").unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o640)).unwrap();
    let asked = words(folder.path().join("a"));
    fs::create_dir(&asked.dir).unwrap();
    symlink(&shared, asked.dir.join(".gitignore")).unwrap();
    init(&asked).unwrap();
    assert!(asked.dir.join(".gitignore").is_symlink());
    assert_eq!(fs::read_to_string(&shared).unwrap(), "target\n.tmp/\n");
    assert_eq!(
        shared.metadata().unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn a_path_is_one_word() {
    for (path, word) in [
        ("a/b-c.d", "a/b-c.d"),
        ("My Codec", "'My Codec'"),
        ("$HOME", "'$HOME'"),
        ("it's", "'it'\\''s'"),
    ] {
        assert_eq!(quoted(path), word);
    }
}
