//! Offline publication checks with platform commands replaced by deterministic stubs.
#![cfg(feature = "ffi")]

use base64::Engine as _;
use flate2::{Compression, write::GzEncoder};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use tar::Builder;
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn executable(path: &Path, body: &str) {
    fs::write(path, body).expect("write stub");
    let mut permissions = fs::metadata(path).expect("stub metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("make stub executable");
}

fn git_binary() -> String {
    std::env::var_os("PATH")
        .expect("PATH")
        .to_string_lossy()
        .split(':')
        .map(Path::new)
        .map(|path| path.join("git"))
        .find(|path| path.is_file())
        .expect("git on PATH")
        .display()
        .to_string()
}

// Independently hash the API inputs listed in the committed lock and the
// language-specific glue crates. C and Go share the same glue.
fn mir(root: &Path, glue: &[&str]) -> Value {
    let lock: Value =
        serde_json::from_slice(&fs::read(root.join("ffi/api.json")).unwrap()).expect("API lock");
    let names = lock["api"]["crates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap());
    let mut mir = json!({});
    for name in names.chain(glue.iter().copied()) {
        let bytes =
            fs::read(root.join("rattle").join(name).join("mir/rpkg.sha256")).expect("MIR digest");
        mir[name] = json!(snek::Digest::of(&bytes).to_string());
    }
    mir
}

fn package_tar(
    attestation: &Value,
    file: &str,
    body: &[u8],
    link: Option<(tar::EntryType, &str)>,
) -> Vec<u8> {
    let attestation = attestation.to_string();
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::best()));
    for (path, bytes) in [
        ("package/snek-ffi.json", attestation.as_bytes()),
        (file, body),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_size(bytes.len() as u64);
        tar.append_data(&mut header, path, bytes).expect("entry");
    }
    if let Some((kind, target)) = link {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(0);
        tar.append_link(&mut header, "package/unattested", target)
            .expect("link");
    }
    tar.into_inner().expect("tar").finish().expect("gzip")
}

#[test]
fn web_publish_dry_run_uses_offline_cli_stubs() {
    let cwd = std::env::current_dir().expect("current directory");
    let root = cwd
        .ancestors()
        .find(|path| path.join("ffi/library.toml").is_file())
        .expect("workspace root");
    let artifacts = TempDir::new().expect("artifacts");
    let source_commit = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .expect("git");
    let source_commit = String::from_utf8(source_commit.stdout)
        .expect("git utf8")
        .trim()
        .to_owned();
    let archive = artifacts.path().join("snek_moq-web-0.0.0.tgz");
    let package = br#"{"name":"snek_moq-web","version":"0.0.0"}"#;
    let web_attestation = json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": mir(root, &[]),
        "files": {"package/package.json": snek::Digest::of(package).to_string()}
    });
    let web_tar = |attestation: &Value, link| {
        fs::write(
            &archive,
            package_tar(attestation, "package/package.json", package, link),
        )
        .expect("web archive");
    };
    web_tar(&web_attestation, None);

    let c_archive = artifacts.path().join("snek_moq-0.0.0-c.tar.gz");
    let c_body = b"static library";
    let c_attestation = json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": mir(root, &["snek_moq_c"]),
        "targets": [
            "android-arm64", "android-x64", "ios-arm64", "ios-simulator-arm64",
            "linux-arm64", "linux-x64", "mac-arm64", "mac-x64", "windows-arm64", "windows-x64"
        ],
        "files": {"libdemo.a": snek::Digest::of(c_body).to_string()}
    });
    fs::write(
        &c_archive,
        package_tar(&c_attestation, "package/libdemo.a", c_body, None),
    )
    .expect("C archive");

    let go_archive = artifacts.path().join("snek_moq-0.0.0-go.tar.gz");
    let mut go_attestation = c_attestation.clone();
    go_attestation["targets"]
        .as_array_mut()
        .unwrap()
        .retain(|it| {
            let it = it.as_str().unwrap();
            !it.starts_with("ios") && !it.starts_with("android")
        });
    fs::write(
        &go_archive,
        package_tar(&go_attestation, "package/libdemo.a", c_body, None),
    )
    .expect("Go archive");

    let wheel = artifacts.path().join("snek_moq-0.0.0-py3-none-any.whl");
    let mut writer = ZipWriter::new(File::create(&wheel).expect("wheel"));
    let options = SimpleFileOptions::default();
    let body = b"print('snek')\n";
    writer
        .start_file("snek_moq/file.py", options)
        .expect("wheel file");
    std::io::Write::write_all(&mut writer, body).expect("wheel body");
    let attestation = json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": mir(root, &["snek_moq_py"]),
        "targets": [
            "linux-arm64",
            "linux-x64",
            "mac-arm64",
            "mac-x64",
            "windows-arm64",
            "windows-x64"
        ],
        "files": {"snek_moq/file.py": snek::Digest::of(body).to_string()}
    })
    .to_string();
    let digest =
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(snek::Digest::of(body).as_bytes());
    let attestation_digest = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .encode(snek::Digest::of(attestation.as_bytes()).as_bytes());
    let record = format!(
        "snek_moq/file.py,sha256={digest},{}\nsnek_moq-0.0.0.dist-info/snek-ffi.json,sha256={attestation_digest},{}\nsnek_moq-0.0.0.dist-info/RECORD,,\n",
        body.len(),
        attestation.len()
    );
    writer
        .start_file("snek_moq-0.0.0.dist-info/snek-ffi.json", options)
        .expect("wheel attestation");
    std::io::Write::write_all(&mut writer, attestation.as_bytes()).expect("attestation body");
    writer
        .start_file("snek_moq-0.0.0.dist-info/RECORD", options)
        .expect("wheel record");
    std::io::Write::write_all(&mut writer, record.as_bytes()).expect("record body");
    writer.finish().expect("wheel finish");

    let rattle_commit = fs::read_to_string(root.join("snek.toml"))
        .expect("snek.toml")
        .lines()
        .find_map(|line| {
            line.strip_prefix("commit = \"")
                .and_then(|it| it.strip_suffix('"'))
        })
        .expect("rattle commit")
        .to_owned();
    let metadata = json!({
        "schema": 1,
        "name": "snek_moq",
        "cargo_name": "snek-moq",
        "version": "0.0.0",
        "source_commit": source_commit,
        "rattle_commit": rattle_commit,
        "mir": mir(root, &["snek_moq_c", "snek_moq_py"]),
        "artifacts": [
            "snek_moq-web-0.0.0.tgz",
            "snek_moq-0.0.0-py3-none-any.whl",
            "snek_moq-0.0.0-c.tar.gz",
            "snek_moq-0.0.0-go.tar.gz"
        ]
    });
    let write_metadata = |value: &Value| {
        fs::write(artifacts.path().join("metadata.json"), value.to_string()).expect("metadata");
    };
    write_metadata(&metadata);

    let stubs = TempDir::new().expect("stubs");
    let real_git = git_binary();
    executable(
        &stubs.path().join("git"),
        &format!(
            "#!/bin/sh\nif [ \"$1\" = archive ] && [ -n \"$FFI_BASELINE\" ]; then exec cat \"$FFI_BASELINE\"; fi\nif [ \"$1\" = ls-remote ] && {{ [ \"$2\" = origin ] || [ \"$3\" = origin ]; }}; then exit 0; fi\nif [ \"$1\" = push ] || [ \"$1\" = tag ] || [ \"$1\" = update-ref ]; then printf 'git %s\\n' \"$*\" >> \"$FFI_LOG\"; exit 0; fi\nexec {real_git} \"$@\"\n"
        ),
    );
    executable(
        &stubs.path().join("npm"),
        "#!/bin/sh\nprintf 'npm %s\\n' \"$*\" >> \"$FFI_LOG\"\ncase \"$1\" in view) printf '[]\\n';; *) exit 0;; esac\n",
    );
    executable(
        &stubs.path().join("curl"),
        "#!/bin/sh\nprintf 'curl %s\\n' \"$*\" >> \"$FFI_LOG\"\nprintf '404\\n' >&2\nexit 1\n",
    );
    executable(
        &stubs.path().join("uv"),
        "#!/bin/sh\nprintf 'uv %s\\n' \"$*\" >> \"$FFI_LOG\"\nexit 0\n",
    );
    let log = artifacts.path().join("commands.log");
    let existing = TempDir::new().expect("existing release");
    executable(
        &stubs.path().join("gh"),
        "#!/bin/sh\nprintf 'gh %s\\n' \"$*\" >> \"$FFI_LOG\"\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"${FFI_RESUME:-0}\" = 0 ]; then exit 1; fi\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"$4\" = --json ] && [ \"$5\" = isDraft ]; then printf 'false\\n'; exit 0; fi\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"$4\" = --json ] && [ \"$5\" = assets ]; then printf '%s\\n' snek_moq-0.0.0-c.tar.gz SHA256SUMS; exit 0; fi\nif [ \"$1\" = release ] && [ \"$2\" = download ]; then while [ \"$#\" -gt 0 ]; do case \"$1\" in --pattern) name=\"$2\"; shift;; --dir) dir=\"$2\"; shift;; esac; shift; done; cp \"$FFI_EXISTING/$name\" \"$dir/$name\"; exit 0; fi\nexit 0\n",
    );
    let old_path = std::env::var("PATH").expect("PATH");
    let publish = |language: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_snek"));
        cmd.args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            language,
            "--artifacts",
        ])
        .arg(artifacts.path())
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .env("FFI_LOG", &log);
        cmd
    };
    // Exercise the live path against stubs. Even a registry query would show
    // that malformed inputs got past the local checks.
    let reject = |language: &str, reason: &str| {
        fs::write(&log, "").expect("reset log");
        let output = publish(language).output().expect("run publish");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains(reason),
            "expected {reason}: {error}"
        );
        assert_eq!(fs::read_to_string(&log).unwrap(), "");
    };

    let mut bad = metadata.clone();
    bad["mir"] = json!({});
    write_metadata(&bad);
    reject("python", "no MIR inputs");
    for name in ["slab", "snek_moq_py"] {
        let mut bad = metadata.clone();
        bad["mir"].as_object_mut().unwrap().remove(name);
        write_metadata(&bad);
        reject("python", &format!("lacks MIR input {name}"));
    }
    let mut bad = metadata.clone();
    bad["mir"]["snek_moq_c"] = json!("stale");
    write_metadata(&bad);
    reject("python", "snek_moq_c differs");
    let mut bad = metadata.clone();
    bad["source_commit"] = json!("stale");
    write_metadata(&bad);
    reject("web", "came from");
    write_metadata(&metadata);

    let mut partial = web_attestation["mir"].clone();
    partial.as_object_mut().unwrap().remove("slab");
    let mut wrong = web_attestation["mir"].clone();
    wrong["slab"] = json!("stale");
    let mut invalid = web_attestation["mir"].clone();
    invalid["slab"] = json!(42);
    for (inputs, reason) in [
        (json!({}), "invalid snek-ffi.json"),
        (partial, "from the wrong MIR"),
        (c_attestation["mir"].clone(), "from the wrong MIR"),
        (wrong, "from the wrong MIR"),
        (invalid, "invalid snek-ffi.json"),
    ] {
        let mut bad = web_attestation.clone();
        bad["mir"] = inputs;
        web_tar(&bad, None);
        reject("web", reason);
    }
    let mut bad = c_attestation.clone();
    bad["crate"] = json!("snek_moq_c");
    bad["mir"] = metadata["mir"]["snek_moq_c"].clone();
    fs::write(
        &c_archive,
        package_tar(&bad, "package/libdemo.a", c_body, None),
    )
    .unwrap();
    reject("c", "invalid snek-ffi.json");
    fs::write(
        &c_archive,
        package_tar(&c_attestation, "package/libdemo.a", c_body, None),
    )
    .unwrap();

    for (kind, target) in [
        (tar::EntryType::Symlink, "package.json"),
        (tar::EntryType::Symlink, "/absolute"),
        (tar::EntryType::Symlink, "../outside"),
        (tar::EntryType::Link, "package/package.json"),
    ] {
        web_tar(&web_attestation, Some((kind, target)));
        reject("web", "unsupported tar entry package/unattested");
    }
    web_tar(&web_attestation, None);

    let original = fs::read(&wheel).unwrap();
    let file = File::options().read(true).write(true).open(&wheel).unwrap();
    let mut writer = ZipWriter::new_append(file).unwrap();
    writer
        .add_symlink("snek_moq/link", "file.py", options)
        .unwrap();
    writer.finish().unwrap();
    reject("python", "unsupported zip entry snek_moq/link");
    fs::write(&wheel, original).unwrap();

    // A Git baseline can include unrelated links, but none in the crate tree.
    for kind in [tar::EntryType::Symlink, tar::EntryType::Link] {
        let baseline = artifacts.path().join("baseline.tar");
        let mut tar = Builder::new(File::create(&baseline).unwrap());
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(0);
        tar.append_link(&mut header, "rattle/demo/link", "other")
            .unwrap();
        tar.finish().unwrap();
        let output = publish("c")
            .args(["--baseline", "HEAD"])
            .env("FFI_BASELINE", baseline)
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success() && error.contains("rattle/demo/link"),
            "{error}"
        );
        assert_eq!(fs::read_to_string(&log).unwrap(), "");
    }

    // One multi-language pack can be published a language at a time.
    for lang in ["web", "python"] {
        let output = publish(lang).arg("--dry-run").output().expect("dry run");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("dry run"));
    }

    // The same commit, read as an older release, changes nothing.
    let output = publish("web,python")
        .args(["--dry-run", "--baseline", "HEAD", "--max", "fix"])
        .output()
        .expect("run publish against a baseline");
    let (out, error) = (
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(output.status.success(), "{error}");
    assert!(out.contains("MIR unchecked: "), "{out}");
    assert!(!out.contains("MIR: "), "{out}");

    // The repository of one language can't be reached, so nothing is uploaded for another either.
    fs::write(&log, "").unwrap();
    let output = publish("c,go")
        .args(["--go-repo", "https://missing.invalid/a/b.git"])
        .output()
        .expect("run C and Go publish");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(error.contains("checking destination repository"), "{error}");
    assert_eq!(fs::read_to_string(&log).unwrap(), "");

    let output = publish("c").output().expect("run C publish");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log_text = fs::read_to_string(&log).expect("command log");
    assert!(log_text.contains("gh release create"), "{log_text}");
    assert!(log_text.contains("git push origin"), "{log_text}");

    let checksum = Command::new("sha256sum")
        .arg(&c_archive)
        .output()
        .expect("sha256sum");
    let checksum = String::from_utf8(checksum.stdout).expect("checksum utf8");
    fs::copy(&c_archive, existing.path().join("snek_moq-0.0.0-c.tar.gz"))
        .expect("existing archive");
    fs::write(existing.path().join("SHA256SUMS"), checksum).expect("existing checksums");
    let output = publish("c")
        .env("FFI_RESUME", "1")
        .env("FFI_EXISTING", existing.path())
        .output()
        .expect("resume C publish");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log_text = fs::read_to_string(&log).expect("command log");
    assert_eq!(
        log_text.matches("gh release create").count(),
        1,
        "{log_text}"
    );
}
