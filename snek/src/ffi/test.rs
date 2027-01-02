use super::*;
use crate::external;
use crate::repo::write as write_bytes;
use snek_ffi::collect::Sources;
use snek_ffi::ir::{Access, Api, Form, Function, Int, Object, Param, Type};
use std::process::Command;
use tempfile::TempDir;

const MID_URL: &str = "https://example.com/mid.git";
const LEAF_URL: &str = "https://example.com/leaf.git";

struct World {
    folder: TempDir,
}

impl World {
    fn new() -> Self {
        let it = World {
            #[cfg(unix)]
            folder: TempDir::new_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap(),
            #[cfg(not(unix))]
            folder: TempDir::new().unwrap(),
        };
        for name in ["mid", "leaf"] {
            let work = it.path(name);
            fs::create_dir(&work).unwrap();
            run_git(&work, &["init", "-q", "-b", "main"]);
            let bare = it.path(&format!("{name}.git"));
            run_git(
                &work,
                &["init", "-q", "--bare", "-b", "main", bare.to_str().unwrap()],
            );
        }
        it
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }

    fn commit(&self, name: &str, files: &[(&str, &str)]) -> String {
        let work = self.path(name);
        for (path, text) in files {
            write_bytes(&work.join(path), text.as_bytes()).unwrap();
        }
        run_git(&work, &["add", "-Af"]);
        run_git(&work, &["commit", "-q", "--allow-empty", "-m", "commit"]);
        let bare = self.path(&format!("{name}.git"));
        run_git(&work, &["push", "-q", bare.to_str().unwrap(), "main"]);
        run_git(&work, &["rev-parse", "HEAD"]).trim().to_owned()
    }

    fn config(&self) -> Vec<String> {
        let of = |url: &str, name: &str| {
            let bare = self.path(name);
            format!("url.{}.insteadOf={url}", bare.display())
        };
        vec![of(MID_URL, "mid.git"), of(LEAF_URL, "leaf.git")]
    }

    fn repo(&self, name: &str, external_toml: &str, extra_files: &[(&str, &str)]) -> Repo {
        let root = self.path(name);
        fs::create_dir_all(&root).unwrap();
        run_git(&root, &["init", "-q"]);
        let root_toml = format!(
            "targets = []\nrepository = \"a/b\"\nupstream = {{}}\n[rattle]\ncommit = \"{}\"\nhosts = {{}}\n{external_toml}",
            "0".repeat(40)
        );
        write_bytes(&root.join("snek.toml"), root_toml.as_bytes()).unwrap();
        for (path, text) in extra_files {
            write_bytes(&root.join(path), text.as_bytes()).unwrap();
        }
        Repo::at(fs::canonicalize(root).unwrap()).unwrap()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let cache = self.path("cache");
        if cache.exists() {
            let _ = make_writable(&cache);
        }
    }
}

fn make_writable(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = fs::symlink_metadata(path)?;
        if meta.is_dir() {
            fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
            for entry in fs::read_dir(path)? {
                make_writable(&entry?.path())?;
            }
        } else if meta.is_file() {
            fs::set_permissions(path, fs::Permissions::from_mode(0o644))?;
        }
    }
    let _ = path;
    Ok(())
}

fn run_git(folder: &Path, words: &[&str]) -> String {
    let mut cmd = Command::new("git");
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        cmd.env_remove(name);
    }
    cmd.current_dir(folder)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            "commit.gpgSign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ]);
    for who in ["AUTHOR", "COMMITTER"] {
        cmd.env(format!("GIT_{who}_NAME"), "a");
        cmd.env(format!("GIT_{who}_EMAIL"), "a@example.com");
    }
    let out = cmd.args(words).output().unwrap();
    assert!(
        out.status.success(),
        "git {} failed: {}",
        words.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Builds a well-formed `Library` for `app` whose exported function returns a handle type
/// defined at `type_source_path` (e.g. `leaf::inner::Leaf` or `app::Local`).
fn library_with_type(type_source_path: &str, type_name: &str) -> Library {
    let api = Api {
        crates: vec!["app".into()],
        objects: vec![Object {
            path: vec!["app".into(), type_name.into()],
            docs: String::new(),
            form: Form::Hidden,
            sync: true,
            lifetimes: 0,
            methods: Vec::new(),
        }],
        functions: vec![Function {
            path: vec!["app".into(), "make".into()],
            docs: String::new(),
            receiver: None,
            params: vec![Param {
                name: "x".into(),
                ty: Type::Int(Int::U32),
            }],
            ok: Type::Object(0),
            err: None,
            holds: false,
            rebuilds: false,
            total: true,
            no_foreign_callback: true,
            no_block: true,
            loans: vec![None],
            access: Access::Call,
        }],
        ..Api::default()
    };
    let mut sources = Sources::default();
    sources.types.insert(
        vec!["app".into(), type_name.into()],
        type_source_path.to_owned(),
    );
    sources
        .functions
        .insert(vec!["app".into(), "make".into()], "app::make".into());
    Library {
        name: "app".into(),
        api,
        sources,
    }
}

/// A crate with an `[external]` dependency whose FFI surface stays local never touches the Git cache.
#[test]
fn mir_only_host_skips_uncached_external_when_ffi_surface_is_local() {
    let world = World::new();
    let leaf_rev = world.commit(
        "leaf",
        &[
            ("snek.toml", "crates = [\"rattle/*\"]\n"),
            ("rattle/leaf/snek.toml", "deps = []\n"),
            ("rattle/leaf/src/lib.rt", "pub struct Leaf;\n"),
        ],
    );
    let external_toml = format!(
        "[external.leaf]\ngit = \"{LEAF_URL}\"\nrev = \"{leaf_rev}\"\npath = \"rattle/leaf\"\n"
    );
    let repo = world.repo(
        "ours",
        &external_toml,
        &[
            ("rattle/app/snek.toml", "deps = [\"leaf\"]\n"),
            (
                "rattle/app/src/lib.rt",
                "pub struct Local;\npub fn make(_x: u32) -> Local { Local }\n",
            ),
        ],
    );
    let manifest = repo.manifest().unwrap();
    let library = library_with_type("app::Local", "Local");
    assert!(!needs_external_sources(&manifest, &library).unwrap());

    let empty_cache = world.path("empty-cache");
    let resolved_names = names_with_cache(&repo, &manifest, &library, &empty_cache).unwrap();
    assert!(!empty_cache.join("git").exists());
    let files = glue::crossing(&library, &resolved_names, Caller::C).unwrap();
    let manifest_file = files
        .iter()
        .find(|(path, _)| path == "app_c/snek.toml")
        .unwrap();
    assert!(manifest_file.1.contains("\"app\""), "{}", manifest_file.1);
}

/// Transitive external types resolve from commit-verified bytes with byte-for-byte binding parity
/// against local copies, and both missing commits and tampered blobs fail closed.
#[test]
fn transitive_external_type_parity_and_negative_controls() {
    let world = World::new();
    let leaf_lib = "pub mod inner;\n";
    let leaf_inner = "pub struct Leaf;\n";
    let leaf_rev = world.commit(
        "leaf",
        &[
            ("snek.toml", "crates = [\"rattle/*\"]\n"),
            ("rattle/leaf/snek.toml", "deps = []\n"),
            ("rattle/leaf/src/lib.rt", leaf_lib),
            ("rattle/leaf/src/inner.rt", leaf_inner),
        ],
    );
    let mid_lib = "pub use leaf::inner::Leaf;\n";
    let mid_root_toml = format!(
        "crates = [\"rattle/*\"]\n[external.leaf]\ngit = \"{LEAF_URL}\"\nrev = \"{leaf_rev}\"\npath = \"rattle/leaf\"\n"
    );
    let mid_rev = world.commit(
        "mid",
        &[
            ("snek.toml", &mid_root_toml),
            ("rattle/mid/snek.toml", "deps = [\"leaf\"]\n"),
            ("rattle/mid/src/lib.rt", mid_lib),
        ],
    );

    // Note: `ours` pins ONLY `[external.mid]`, NOT `leaf` — `leaf` is transitive-only!
    // `app` does NOT re-export `Leaf`, so glue must name `mid::Leaf` and depend on `mid` (never `leaf`).
    let external_toml = format!(
        "[external.mid]\ngit = \"{MID_URL}\"\nrev = \"{mid_rev}\"\npath = \"rattle/mid\"\n"
    );
    let app_lib = "pub fn make(_x: u32) -> mid::Leaf { loop {} }\n";
    let ext_repo = world.repo(
        "ours-ext",
        &external_toml,
        &[
            ("rattle/app/snek.toml", "deps = [\"mid\"]\n"),
            ("rattle/app/src/lib.rt", app_lib),
        ],
    );
    // Identical local-copy repository where `mid` is local and `leaf` is transitive.
    // Note: if `leaf` were a local crate in the same repo, `Names::public` would pick `leaf::inner::Leaf`
    // (len 3) vs `mid::Leaf` (len 2), so `mid::Leaf` still wins by shortest path!
    let local_repo = world.repo(
        "ours-local",
        "",
        &[
            ("rattle/leaf/snek.toml", "deps = []\n"),
            ("rattle/leaf/src/lib.rt", leaf_lib),
            ("rattle/leaf/src/inner.rt", leaf_inner),
            ("rattle/mid/snek.toml", "deps = [\"leaf\"]\n"),
            ("rattle/mid/src/lib.rt", mid_lib),
            ("rattle/app/snek.toml", "deps = [\"mid\"]\n"),
            ("rattle/app/src/lib.rt", app_lib),
        ],
    );

    let library = library_with_type("leaf::inner::Leaf", "Leaf");
    let ext_manifest = ext_repo.manifest().unwrap();
    assert!(needs_external_sources(&ext_manifest, &library).unwrap());

    // Negative control 1: missing cached commit fails closed with `run snek fetch --sources`.
    let missing_cache = world.path("missing-cache");
    let err = names_with_cache(&ext_repo, &ext_manifest, &library, &missing_cache)
        .err()
        .expect("missing cached commit must fail closed");
    let msg = format!("{err:#}");
    assert!(
        msg.contains("run `snek fetch --sources`"),
        "expected actionable fetch hint, got: {msg}"
    );
    assert!(!missing_cache.join("git").exists());

    // Populate cache via `external::resolve` (simulating `snek fetch --sources`).
    let cache = world.path("cache");
    let (resolved_manifest, _) =
        external::resolve(ext_repo.manifest().unwrap(), &cache, &world.config()).unwrap();

    // Positive check: external glue matches local-copy glue byte-for-byte across C, Python, Kotlin, Node.
    let ext_names = names_with_cache(&ext_repo, &ext_manifest, &library, &cache).unwrap();
    let local_manifest = local_repo.manifest().unwrap();
    let local_names = names_with_cache(&local_repo, &local_manifest, &library, &cache).unwrap();
    assert_eq!(
        ext_names.public("leaf::inner::Leaf").as_deref(),
        Some("mid::Leaf")
    );
    for caller in [
        Caller::C,
        Caller::Python,
        Caller::Kotlin,
        Caller::JavaScript,
    ] {
        let ext_files = glue::crossing(&library, &ext_names, caller).unwrap();
        let local_files = glue::crossing(&library, &local_names, caller).unwrap();
        assert_eq!(ext_files, local_files, "parity mismatch for {caller:?}");
        let toml = ext_files
            .iter()
            .find(|(path, _)| path.ends_with("/snek.toml"))
            .unwrap();
        assert!(toml.1.contains("\"mid\""), "{caller:?}: {}", toml.1);
        assert!(
            !toml.1.contains("\"leaf\""),
            "transitive-only crate leaked into deps for {caller:?}: {}",
            toml.1
        );
    }

    // Already-resolved manifest (as held by `Host` during `snek prove`) still resolves verified bytes.
    let from_resolved = names_with_cache(&ext_repo, &resolved_manifest, &library, &cache).unwrap();
    assert_eq!(
        from_resolved.public("leaf::inner::Leaf").as_deref(),
        Some("mid::Leaf")
    );

    // Negative control 2: tampering a transitive cached blob with valid Rattle text fails closed.
    let leaf_cached = cache
        .join("git")
        .join(&leaf_rev)
        .join("rattle/leaf/src/inner.rt");
    make_writable(leaf_cached.parent().unwrap()).unwrap();
    let original_leaf = fs::read(&leaf_cached).unwrap();
    fs::write(&leaf_cached, format!("{leaf_inner}// tampered\n")).unwrap();
    let err = names_with_cache(&ext_repo, &ext_manifest, &library, &cache)
        .err()
        .expect("tampered transitive blob must fail closed");
    let msg = format!("{err:#}");
    assert!(
        msg.contains("isn't what that commit has"),
        "expected blob verification failure, got: {msg}"
    );
    fs::write(&leaf_cached, &original_leaf).unwrap();

    // Negative control 3: tampering a direct cached blob fails closed too.
    let mid_cached = cache
        .join("git")
        .join(&mid_rev)
        .join("rattle/mid/src/lib.rt");
    make_writable(mid_cached.parent().unwrap()).unwrap();
    let original_mid = fs::read(&mid_cached).unwrap();
    fs::write(&mid_cached, format!("{mid_lib}// tampered\n")).unwrap();
    let err = names_with_cache(&ext_repo, &ext_manifest, &library, &cache)
        .err()
        .expect("tampered direct blob must fail closed");
    let msg = format!("{err:#}");
    assert!(
        msg.contains("isn't what that commit has"),
        "expected blob verification failure, got: {msg}"
    );
    fs::write(&mid_cached, &original_mid).unwrap();

    // Restored bytes pass again.
    let restored = names_with_cache(&ext_repo, &ext_manifest, &library, &cache).unwrap();
    assert_eq!(
        restored.public("leaf::inner::Leaf").as_deref(),
        Some("mid::Leaf")
    );
}

/// Negative control: a transitive external type that is NOT publicly re-exported by any
/// directly-dependable crate is refused instead of leaking an unpinned transitive dep into glue.
#[test]
fn unexported_transitive_external_type_is_refused() {
    let world = World::new();
    let leaf_rev = world.commit(
        "leaf",
        &[
            ("snek.toml", "crates = [\"rattle/*\"]\n"),
            ("rattle/leaf/snek.toml", "deps = []\n"),
            ("rattle/leaf/src/lib.rt", "pub struct Secret;\n"),
        ],
    );
    let mid_root_toml = format!(
        "crates = [\"rattle/*\"]\n[external.leaf]\ngit = \"{LEAF_URL}\"\nrev = \"{leaf_rev}\"\npath = \"rattle/leaf\"\n"
    );
    // `mid` uses `leaf::Secret` privately (no `pub use`), and `leaf` is not pinned in root `snek.toml`.
    let mid_rev = world.commit(
        "mid",
        &[
            ("snek.toml", &mid_root_toml),
            ("rattle/mid/snek.toml", "deps = [\"leaf\"]\n"),
            ("rattle/mid/src/lib.rt", "use leaf::Secret;\n"),
        ],
    );
    let external_toml = format!(
        "[external.mid]\ngit = \"{MID_URL}\"\nrev = \"{mid_rev}\"\npath = \"rattle/mid\"\n"
    );
    let repo = world.repo(
        "ours-private",
        &external_toml,
        &[
            ("rattle/app/snek.toml", "deps = [\"mid\"]\n"),
            ("rattle/app/src/lib.rt", "pub fn make(_x: u32) {}\n"),
        ],
    );
    let cache = world.path("cache");
    external::resolve(repo.manifest().unwrap(), &cache, &world.config()).unwrap();
    let manifest = repo.manifest().unwrap();
    let library = library_with_type("leaf::Secret", "Secret");
    let resolved_names = names_with_cache(&repo, &manifest, &library, &cache).unwrap();
    let err = glue::crossing(&library, &resolved_names, Caller::C)
        .expect_err("unexported transitive external type must fail closed");
    assert!(
        err.contains("no crate exports leaf::Secret"),
        "unexpected error: {err}"
    );
}
