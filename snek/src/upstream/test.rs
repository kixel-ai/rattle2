use super::*;
use snek::manifest::{Entry, Root};

/// A checkout with one upstream, whose repository is beside it.
pub struct Fixture {
    folder: tempfile::TempDir,
    /// The commits of the upstream, by the names of their pins.
    pins: BTreeMap<&'static str, String>,
    crates: BTreeMap<&'static str, String>,
}

impl Fixture {
    pub fn new() -> Self {
        let it = Fixture {
            folder: tempfile::tempdir().unwrap(),
            pins: BTreeMap::new(),
            crates: BTreeMap::new(),
        };
        fs::create_dir_all(it.upstream()).unwrap();
        fs::create_dir_all(it.root().join("rattle")).unwrap();
        it.git(&["init", "-q", "-b", "main"]);
        // As GitHub does.
        it.git(&["config", "uploadpack.allowFilter", "true"]);
        it.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
        it
    }

    pub fn root(&self) -> PathBuf {
        self.folder.path().join("ours")
    }

    fn upstream(&self) -> PathBuf {
        self.folder.path().join("theirs")
    }

    fn git(&self, words: &[&str]) -> String {
        let name = [
            "user.name=t",
            "user.email=t@example.com",
            "commit.gpgsign=false",
        ];
        let name = name.iter().flat_map(|it| ["-c", it]);
        let text = output(git(&self.upstream()).args(name).args(words)).unwrap();
        text.trim().to_owned()
    }

    /// Commits these files upstream, or deletes those without a text, and pins that.
    pub fn commit(&mut self, pin: &'static str, files: &[(&str, Option<&str>)]) {
        for (path, text) in files {
            let path = self.upstream().join(path);
            match text {
                Some(text) => {
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    fs::write(path, text).unwrap();
                }
                None => fs::remove_file(path).unwrap(),
            }
        }
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", pin]);
        self.pins.insert(pin, self.git(&["rev-parse", "HEAD"]));
    }

    pub fn blob(&self, pin: &str, path: &str) -> String {
        self.git(&["rev-parse", &format!("{}:{path}", self.pins[pin])])
    }

    /// Writes a crate's snek.toml.
    pub fn port(&mut self, name: &'static str, text: String) {
        self.crates.insert(name, text);
    }

    /// Writes a file of the checkout.
    pub fn write(&self, path: &str, text: &str) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.root().join(path)).ok()
    }

    fn root_text(&self) -> String {
        let pins = self
            .pins
            .iter()
            .map(|it| format!("{} = \"{}\"\n", it.0, it.1));
        let digest = "0".repeat(64);
        format!(
            "targets = []\nrepository = \"a/b\"\n[rattle]\ncommit = \"{}\"\ncompiler = \"{digest}\"\n\
             stdlib = {{ release = \"r\", sha256 = \"{digest}\" }}\n[upstream.moq]\nurl = \"{}\"\n[upstream.moq.pins]\n{}",
            "0".repeat(40),
            self.upstream().display(),
            pins.collect::<String>()
        )
    }

    pub fn manifest(&self) -> Manifest {
        let root: Root = toml::from_str(&self.root_text()).unwrap();
        let entry = |it: (&&str, &String)| -> (String, Entry) {
            ((*it.0).to_owned(), toml::from_str(it.1).unwrap())
        };
        Manifest::new(root, self.crates.iter().map(entry).collect()).unwrap()
    }

    /// Writes all of them, for what reads the checkout itself.
    pub fn save(&self) {
        self.write("snek.toml", &self.root_text());
        for (name, text) in &self.crates {
            self.write(&format!("rattle/{name}/snek.toml"), text);
        }
    }
}

/// Two crates that port a file each, from two commits.
fn fixture() -> Fixture {
    let mut it = Fixture::new();
    it.commit(
        "old",
        &[("src/a.rs", Some("a 1")), ("src/b.rs", Some("b 1"))],
    );
    it.commit(
        "new",
        &[("src/a.rs", Some("a 2")), ("src/b.rs", Some("b 2"))],
    );
    for (name, pin) in [("a", "old"), ("b", "new")] {
        let path = format!("src/{name}.rs");
        let blob = it.blob(pin, &path);
        it.port(
            name,
            format!("[oracle.files.\"moq.{pin}\"]\n\"{path}\" = \"{blob}\"\n"),
        );
    }
    it
}

fn harness(it: &mut Fixture, sources: &str) {
    it.port(
        "c",
        format!("[oracle]\nharness = \"parity/c\"\n{sources}\n"),
    );
}

#[test]
fn a_harness_gets_all_of_a_commit() {
    let mut it = fixture();
    harness(&mut it, "checkout = \"moq.old\"");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert_eq!(it.read(".tmp/c/moq/src/a.rs").unwrap(), "a 1");
    assert_eq!(it.read(".tmp/c/moq/src/b.rs").unwrap(), "b 1");

    // What is there is kept, as long as the pin is the same.
    it.write(".tmp/c/moq/src/a.rs", "patched");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert_eq!(it.read(".tmp/c/moq/src/a.rs").unwrap(), "patched");
    harness(&mut it, "checkout = \"moq.new\"");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert_eq!(it.read(".tmp/c/moq/src/a.rs").unwrap(), "a 2");
}

#[test]
fn a_harness_gets_the_files_that_we_port_of_several_commits() {
    let mut it = fixture();
    harness(&mut it, "ported = [\"moq.old\", \"moq.new\"]");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert_eq!(it.read(".tmp/c/moq/src/a.rs").unwrap(), "a 1");
    assert_eq!(it.read(".tmp/c/moq/src/b.rs").unwrap(), "b 2");

    harness(&mut it, "ported = [\"moq.new\"]");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert_eq!(it.read(".tmp/c/moq/src/a.rs"), None);
}

#[test]
fn a_file_with_another_hash_is_refused() {
    let mut it = fixture();
    let blob = it.blob("old", "src/a.rs");
    it.port(
        "a",
        format!("[oracle.files.\"moq.new\"]\n\"src/a.rs\" = \"{blob}\"\n"),
    );
    for sources in ["checkout = \"moq.new\"", "ported = [\"moq.new\"]"] {
        harness(&mut it, sources);
        // Neither the first time nor again, when the folder is there.
        for _ in 0..2 {
            let error = prepare(&it.root(), &it.manifest(), "parity/c").unwrap_err();
            assert!(format!("{error:#}").contains("src/a.rs isn't"), "{error:#}");
        }
    }
}

#[test]
fn a_patch_runs_each_time_on_what_is_there() {
    let mut it = fixture();
    harness(&mut it, "checkout = \"moq.old\"");
    it.write("parity/c/patch.sh", "echo patched >>.tmp/c/moq/src/a.rs");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    let text = it.read(".tmp/c/moq/src/a.rs").unwrap();
    assert_eq!(text, "a 1patched\npatched\n");
    it.write("parity/c/patch.sh", "exit 1");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap_err();
}

#[test]
fn a_commit_from_before_runs_its_own_script() {
    let mut it = fixture();
    harness(&mut it, "checkout = \"moq.old\"");
    it.write("parity/c/fetch.sh", "touch fetched");
    prepare(&it.root(), &it.manifest(), "parity/c").unwrap();
    assert!(it.root().join("fetched").exists());
    assert!(!it.root().join(".tmp/c/moq").exists());
}

#[test]
fn a_commit_from_before_had_one_script_for_some() {
    for (script, harness) in [("kuic", "kuic_recovery"), ("wire", "flate")] {
        let it = fixture();
        it.save();
        it.write(&format!("parity/{script}/fetch.sh"), "touch fetched");
        prepare(&it.root(), &it.manifest(), &format!("parity/{harness}")).unwrap();
        assert!(it.root().join("fetched").exists());
    }
}

fn drifted(it: &Fixture) -> Vec<String> {
    let manifest = it.manifest();
    let files: Vec<_> = manifest.ported().collect();
    let lines = drift(&it.root(), &manifest, &files).unwrap();
    let words = lines.iter().map(|it| it.split(',').next().unwrap());
    words.map(str::to_owned).collect()
}

#[test]
fn drift_names_what_changed_or_is_gone() {
    let mut it = fixture();
    let manifest = it.manifest();
    let files: Vec<_> = manifest.ported().collect();
    let lines = drift(&it.root(), &manifest, &files).unwrap();
    let expected = format!(
        "src/a.rs, which rattle/a ports, changed since {}, as of {}",
        it.pins["old"], it.pins["new"]
    );
    assert_eq!(lines, [expected]);

    it.commit("later", &[("src/b.rs", None), ("src/a.rs", Some("a 1"))]);
    assert_eq!(drifted(&it), ["src/b.rs"]);
    it.commit("last", &[("src/b.rs", Some("b 2"))]);
    assert_eq!(drifted(&it), [] as [&str; 0]);
}

#[test]
fn drift_fails_if_the_repository_does_not_answer() {
    let it = fixture();
    let manifest = it.manifest();
    let files: Vec<_> = manifest.ported().collect();
    fs::remove_dir_all(it.upstream()).unwrap();
    let error = drift(&it.root(), &manifest, &files).unwrap_err();
    assert!(error.to_string().contains("can't get moq's newest commit"));
}

#[test]
fn git_lists_files_in_one_form() {
    let text = "100644 blob aa\tsrc/a b.rs\x00160000 commit bb\tsub\0";
    let expected = [("src/a b.rs", "aa"), ("sub", "bb")];
    let expected = expected.map(|(path, blob)| (path.to_owned(), blob.to_owned()));
    assert_eq!(listed(text).unwrap(), expected.into());
    listed("100644 blob aa src/a.rs\0").unwrap_err();
}
