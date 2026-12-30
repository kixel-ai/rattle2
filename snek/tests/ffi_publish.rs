//! Offline publication checks with platform commands replaced by deterministic stubs.
#![cfg(feature = "ffi")]

use base64::Engine as _;
use flate2::{Compression, write::GzEncoder};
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

/// An archive for the desktops alone, with this library and what the attestation of one for all says.
fn archive_without_phones(attestation: &str, body: &[u8]) -> Vec<u8> {
    let mut attestation: serde_json::Value =
        serde_json::from_str(attestation).expect("attestation");
    let targets = attestation["targets"].as_array_mut().expect("targets");
    targets.retain(|it| {
        let it = it.as_str().expect("target");
        !it.starts_with("ios") && !it.starts_with("android")
    });
    let attestation = attestation.to_string();
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::best()));
    for (path, bytes) in [
        ("package/snek-ffi.json", attestation.as_bytes()),
        ("package/libdemo.a", body),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_mtime(0);
        header.set_size(bytes.len() as u64);
        tar.append_data(&mut header, path, bytes).expect("entry");
    }
    tar.into_inner().expect("tar").finish().expect("gzip")
}

#[test]
fn web_publish_dry_run_uses_offline_cli_stubs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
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
    let attestation = serde_json::json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": {},
        "files": {"package/package.json": snek::Digest::of(package).to_string()}
    })
    .to_string();
    let gzip = GzEncoder::new(
        File::create(&archive).expect("archive"),
        Compression::best(),
    );
    let mut tar = Builder::new(gzip);
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_size(attestation.len() as u64);
    tar.append_data(&mut header, "package/snek-ffi.json", attestation.as_bytes())
        .expect("attestation entry");
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_size(package.len() as u64);
    tar.append_data(&mut header, "package/package.json", &package[..])
        .expect("package entry");
    tar.into_inner()
        .expect("tar finish")
        .finish()
        .expect("gzip finish");

    let c_archive = artifacts.path().join("snek_moq-0.0.0-c.tar.gz");
    let c_body = b"static library";
    let c_attestation = serde_json::json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": {},
        "targets": [
            "android-arm64", "android-x64", "ios-arm64", "ios-simulator-arm64",
            "linux-arm64", "linux-x64", "mac-arm64", "mac-x64", "windows-arm64", "windows-x64"
        ],
        "files": {"libdemo.a": snek::Digest::of(c_body).to_string()}
    })
    .to_string();
    let gzip = GzEncoder::new(
        File::create(&c_archive).expect("C archive"),
        Compression::best(),
    );
    let mut tar = Builder::new(gzip);
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_size(c_attestation.len() as u64);
    tar.append_data(
        &mut header,
        "package/snek-ffi.json",
        c_attestation.as_bytes(),
    )
    .expect("C attestation");
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_mtime(0);
    header.set_size(c_body.len() as u64);
    tar.append_data(&mut header, "package/libdemo.a", &c_body[..])
        .expect("C library");
    tar.into_inner()
        .expect("C tar finish")
        .finish()
        .expect("C gzip finish");

    // What `pack` gives Go has the same shape.
    let go_archive = artifacts.path().join("snek_moq-0.0.0-go.tar.gz");
    fs::write(&go_archive, archive_without_phones(&c_attestation, c_body)).expect("Go archive");

    let wheel = artifacts.path().join("snek_moq-0.0.0-py3-none-any.whl");
    let mut writer = ZipWriter::new(File::create(&wheel).expect("wheel"));
    let options = SimpleFileOptions::default();
    let body = b"print('snek')\n";
    writer
        .start_file("snek_moq/file.py", options)
        .expect("wheel file");
    std::io::Write::write_all(&mut writer, body).expect("wheel body");
    let attestation = serde_json::json!({
        "name": "snek_moq",
        "version": "0.0.0",
        "source_commit": source_commit.clone(),
        "mir": {},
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
    let metadata = serde_json::json!({
        "schema": 1,
        "name": "snek_moq",
        "cargo_name": "snek-moq",
        "version": "0.0.0",
        "source_commit": source_commit,
        "rattle_commit": rattle_commit,
        "mir": {},
        "artifacts": [
            "snek_moq-web-0.0.0.tgz",
            "snek_moq-0.0.0-py3-none-any.whl",
            "snek_moq-0.0.0-c.tar.gz",
            "snek_moq-0.0.0-go.tar.gz"
        ]
    });
    fs::write(
        artifacts.path().join("metadata.json"),
        serde_json::to_vec(&metadata).expect("metadata json"),
    )
    .expect("metadata");

    let stubs = TempDir::new().expect("stubs");
    let real_git = git_binary();
    executable(
        &stubs.path().join("git"),
        &format!(
            "#!/bin/sh\nif [ \"$1\" = ls-remote ] && {{ [ \"$2\" = origin ] || [ \"$3\" = origin ]; }}; then exit 0; fi\nif [ \"$1\" = push ]; then printf 'git %s\\n' \"$*\" >> \"$FFI_LOG\"; exit 0; fi\nexec {real_git} \"$@\"\n"
        ),
    );
    executable(
        &stubs.path().join("npm"),
        "#!/bin/sh\ncase \"$1\" in view) printf '[]\\n';; *) exit 0;; esac\n",
    );
    executable(
        &stubs.path().join("curl"),
        "#!/bin/sh\nprintf '404\\n' >&2\nexit 1\n",
    );
    executable(&stubs.path().join("uv"), "#!/bin/sh\nexit 0\n");
    let log = artifacts.path().join("commands.log");
    let existing = TempDir::new().expect("existing release");
    executable(
        &stubs.path().join("gh"),
        "#!/bin/sh\nprintf 'gh %s\\n' \"$*\" >> \"$FFI_LOG\"\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"${FFI_RESUME:-0}\" = 0 ]; then exit 1; fi\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"$4\" = --json ] && [ \"$5\" = isDraft ]; then printf 'false\\n'; exit 0; fi\nif [ \"$1\" = release ] && [ \"$2\" = view ] && [ \"$4\" = --json ] && [ \"$5\" = assets ]; then printf '%s\\n' snek_moq-0.0.0-c.tar.gz SHA256SUMS; exit 0; fi\nif [ \"$1\" = release ] && [ \"$2\" = download ]; then while [ \"$#\" -gt 0 ]; do case \"$1\" in --pattern) name=\"$2\"; shift;; --dir) dir=\"$2\"; shift;; esac; shift; done; cp \"$FFI_EXISTING/$name\" \"$dir/$name\"; exit 0; fi\nexit 0\n",
    );
    let old_path = std::env::var("PATH").expect("PATH");
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            "web",
            "--artifacts",
            artifacts.path().to_str().expect("artifact path"),
            "--dry-run",
        ])
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .output()
        .expect("run publish");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("dry run"));

    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            "python",
            "--artifacts",
            artifacts.path().to_str().expect("artifact path"),
            "--dry-run",
        ])
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .output()
        .expect("run python publish");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    // The same commit, read as an older release, changes nothing.
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["ffi", "publish", "ffi", "--version", "0.0.0"])
        .args(["--lang", "web,python", "--dry-run", "--baseline", "HEAD"])
        .args(["--max", "fix", "--artifacts"])
        .arg(artifacts.path())
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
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
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args(["ffi", "publish", "ffi", "--version", "0.0.0"])
        .args(["--lang", "c,go", "--go-repo"])
        .arg("https://missing.invalid/a/b.git")
        .arg("--artifacts")
        .arg(artifacts.path())
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .env("FFI_LOG", &log)
        .output()
        .expect("run C and Go publish");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(error.contains("checking destination repository"), "{error}");
    let log_text = fs::read_to_string(&log).unwrap_or_default();
    assert!(
        !log_text.contains("release create") && !log_text.contains("git push"),
        "{log_text}"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            "c",
            "--artifacts",
            artifacts.path().to_str().expect("artifact path"),
        ])
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .env("FFI_LOG", &log)
        .output()
        .expect("run C publish");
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
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            "c",
            "--artifacts",
            artifacts.path().to_str().expect("artifact path"),
        ])
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .env("FFI_LOG", &log)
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

    let metadata_path = artifacts.path().join("metadata.json");
    let mut metadata: serde_json::Value =
        serde_json::from_slice(&fs::read(&metadata_path).expect("metadata"))
            .expect("metadata json");
    metadata["source_commit"] = serde_json::Value::String("stale".into());
    fs::write(
        &metadata_path,
        serde_json::to_vec(&metadata).expect("stale metadata"),
    )
    .expect("write stale metadata");
    let output = Command::new(env!("CARGO_BIN_EXE_snek"))
        .args([
            "ffi",
            "publish",
            "ffi",
            "--version",
            "0.0.0",
            "--lang",
            "web",
            "--artifacts",
            artifacts.path().to_str().expect("artifact path"),
            "--dry-run",
        ])
        .current_dir(root)
        .env("PATH", format!("{}:{old_path}", stubs.path().display()))
        .output()
        .expect("stale publish");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("came from"));
}
