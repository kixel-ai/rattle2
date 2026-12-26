//! Public artifact reads and create-only R2 writes. curl handles TLS, redirects on reads, and SigV4 on writes.

use crate::store::hash;
use anyhow::{Context, Result, bail, ensure};
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const ENDPOINT: &str = "SNEK_R2_ENDPOINT";
const BUCKET: &str = "SNEK_R2_BUCKET";
const ACCESS: &str = "SNEK_R2_ACCESS_KEY_ID";
const SECRET: &str = "SNEK_R2_SECRET_ACCESS_KEY";

/// No userinfo, queries, fragments, globbing or escapes. The object name is always appended as a path segment.
pub fn base(url: &str) -> Result<&str> {
    let url = url.trim_end_matches('/');
    let plain =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~' | ':' | '/');
    let rest = url.strip_prefix("https://").or_else(|| {
        cfg!(test)
            .then(|| url.strip_prefix("http://127.0.0.1:"))
            .flatten()
    });
    let valid = rest.is_some_and(|rest| {
        rest.starts_with(|c: char| c.is_ascii_alphanumeric()) && rest.chars().all(plain)
    });
    ensure!(valid, "expected a plain HTTPS base URL");
    Ok(url)
}

fn curl() -> Command {
    let mut cmd = Command::new("curl");
    // Ignore .curlrc, including any credentials, redirects or tracing it might enable.
    let protocols = if cfg!(test) { "=https,http" } else { "=https" };
    cmd.args([
        "--disable",
        "--silent",
        "--show-error",
        "--proto",
        protocols,
    ])
    .arg("--user-agent")
    .arg(format!("snek/{}", crate::VERSION))
    .args(["--write-out", "%{http_code}"]);
    for var in [ENDPOINT, BUCKET, ACCESS, SECRET] {
        cmd.env_remove(var);
    }
    cmd
}

fn read(url: &str, to: Option<&Path>) -> Result<u16> {
    let mut cmd = curl();
    cmd.arg("--location");
    if to.is_none() {
        cmd.arg("--head");
    }
    cmd.arg("--output")
        .arg(to.unwrap_or(Path::new(NULL)))
        .arg(url);
    let status = crate::repo::output(&mut cmd)?;
    Ok(status.trim().parse()?)
}

const NULL: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };

pub fn has(url: &str) -> Result<bool> {
    // A CDN may cache a negative response. Keep probes out of that cache so a newly uploaded
    // object is visible to the next check even when the plain URL was previously missing.
    static PROBE: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |it| it.as_nanos());
    let url = format!(
        "{url}?snek_probe={now}-{}-{}",
        std::process::id(),
        PROBE.fetch_add(1, Ordering::Relaxed)
    );
    match read(&url, None)? {
        200 => Ok(true),
        404 => Ok(false),
        status => bail!("HEAD {url} returned HTTP {status}"),
    }
}

/// The caller owns the temporary path and checks the digest before publishing anything.
pub fn get(url: &str, to: &Path) -> Result<()> {
    let status = read(url, Some(to))?;
    ensure!(status == 200, "GET {url} returned HTTP {status}");
    Ok(())
}

/// Sign only against the endpoint from the environment, never a URL supplied by a checkout or a redirect.
/// Returns whether this write created the key.
pub fn put(key: &str, file: &Path) -> Result<bool> {
    let required = |name: &str| {
        std::env::var(name)
            .ok()
            .filter(|it| !it.is_empty())
            .with_context(|| format!("R2 upload needs {name}"))
    };
    let endpoint = required(ENDPOINT)?;
    let bucket = required(BUCKET)?;
    let access = required(ACCESS)?;
    let secret = required(SECRET)?;
    put_with(&endpoint, &bucket, &access, &secret, key, file)
}

fn put_with(
    endpoint: &str,
    bucket: &str,
    access: &str,
    secret: &str,
    key: &str,
    file: &Path,
) -> Result<bool> {
    let endpoint = base(endpoint).context(ENDPOINT)?;
    ensure!(
        bucket
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
        "invalid {BUCKET}"
    );
    // Keep credentials out of argv and reject anything that could change curl's config syntax.
    for (name, value) in [(ACCESS, access), (SECRET, secret)] {
        ensure!(
            value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=_-".contains(&b)),
            "invalid {name}"
        );
    }
    let digest = hash(&File::open(file)?)?;
    let mut child = curl()
        .args([
            "--aws-sigv4",
            "aws:amz:auto:s3",
            "--config",
            "-",
            "--header",
            "If-None-Match: *",
        ])
        .arg("--header")
        .arg(format!("x-amz-content-sha256: {digest}"))
        .args(["--output", NULL, "--upload-file"])
        .arg(file)
        .arg(format!("{endpoint}/{bucket}/{key}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("can't start curl for R2 upload")?;
    let mut input = child.stdin.take().context("curl has no stdin")?;
    let sent = writeln!(input, "user = \"{access}:{secret}\"");
    drop(input);
    let done = child.wait_with_output()?;
    ensure!(
        done.status.success(),
        "curl failed to PUT {key} ({})",
        done.status
    );
    sent?;
    let status = std::str::from_utf8(&done.stdout)?.parse::<u16>()?;
    match status {
        200 => Ok(true),
        // The create-only condition found an existing object, even though the public HEAD saw a miss.
        412 => Ok(false),
        _ => bail!("PUT {key} returned HTTP {status}"),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn r2_put_signs_requests_and_handles_create_only_and_errors() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("obj.rpkg.zst");
        let payload = b"hello r2 payload";
        std::fs::write(&file, payload).unwrap();
        let expected_sha = hash(&File::open(&file).unwrap()).unwrap().to_string();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            for status in ["200 OK", "412 Precondition Failed", "403 Forbidden"] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut head = Vec::new();
                let mut byte = [0; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    stream.read_exact(&mut byte).unwrap();
                    head.extend(byte);
                }
                let text = String::from_utf8(head).unwrap();
                let lower = text.to_ascii_lowercase();
                assert!(text.starts_with("PUT /bucket/obj.rpkg.zst "), "{text}");
                assert!(lower.contains("if-none-match: *"), "{text}");
                assert!(
                    lower.contains(&format!("x-amz-content-sha256: {expected_sha}")),
                    "{text}"
                );
                assert!(
                    text.contains("Authorization: AWS4-HMAC-SHA256 Credential=testid/"),
                    "{text}"
                );
                assert!(lower.contains("user-agent: snek/"), "{text}");
                let len: usize = lower
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:"))
                    .unwrap()
                    .trim()
                    .parse()
                    .unwrap();
                let mut body = vec![0; len];
                stream.read_exact(&mut body).unwrap();
                assert_eq!(body, payload);
                write!(stream, "HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n").unwrap();
            }
        });

        let endpoint = format!("http://{addr}");
        assert!(
            put_with(
                &endpoint,
                "bucket",
                "testid",
                "testsecret",
                "obj.rpkg.zst",
                &file
            )
            .unwrap()
        );
        assert!(
            !put_with(
                &endpoint,
                "bucket",
                "testid",
                "testsecret",
                "obj.rpkg.zst",
                &file
            )
            .unwrap()
        );
        let err = put_with(
            &endpoint,
            "bucket",
            "testid",
            "testsecret",
            "obj.rpkg.zst",
            &file,
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("HTTP 403"), "{err}");
        assert!(
            !err.contains("testsecret") && !err.contains("testid"),
            "{err}"
        );
        worker.join().unwrap();
    }
}
