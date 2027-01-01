//! Public artifact reads and create-only R2 writes. curl handles TLS, redirects on reads, and SigV4 on writes.

use crate::store::hash;
use anyhow::{Context, Result, bail, ensure};
use std::fs::File;
use std::io::{Read, Write};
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

// The same client fetches the 450 MB compiler + stdlib (toolchain::fetch)
// and the LLVM bundle. Allow a GiB, with 15 minutes for a 10 Mbit/s link.
// The connection limit follows snek-release's index client. A public read
// needs at most the front door, release page and signed object redirect.
const MAX_TRANSFER: u64 = 1 << 30;

fn curl() -> Command {
    let mut cmd = Command::new("curl");
    // Ignore .curlrc, including any credentials, redirects or tracing it might enable.
    let protocols = if cfg!(test) { "=https,http" } else { "=https" };
    cmd.args([
        "--disable",
        "--silent",
        "--show-error",
        "--globoff",
        "--connect-timeout",
        "30",
        "--max-time",
        "900",
        "--max-redirs",
        "3",
        "--proto-redir",
        protocols,
        "--proto",
        protocols,
    ])
    .arg("--max-filesize")
    .arg(MAX_TRANSFER.to_string())
    .arg("--user-agent")
    .arg(format!("snek/{}", crate::VERSION));
    for var in [ENDPOINT, BUCKET, ACCESS, SECRET] {
        cmd.env_remove(var);
    }
    cmd
}

fn read(url: &str, to: Option<&Path>) -> Result<u16> {
    let mut cmd = curl();
    ensure!(
        url.starts_with("https://") || (cfg!(test) && url.starts_with("http://127.0.0.1:")),
        "expected an HTTPS URL"
    );
    cmd.arg("--location");
    let Some(path) = to else {
        let status = crate::repo::output(
            cmd.args(["--head", "--output", NULL, "--write-out", "%{http_code}"])
                .arg(url),
        )?;
        return Ok(status.trim().parse()?);
    };
    // Before curl 8.4 --max-filesize did not limit chunked responses.
    // Stream to the caller's temporary file and close stdout on overflow.
    let mut file = File::create(path)?;
    let mut child = cmd
        .args(["--write-out", "%{stderr}%{http_code}"])
        .arg(url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("can't start curl for GET")?;
    let stdout = child.stdout.take().context("curl has no stdout")?;
    let copied = std::io::copy(&mut stdout.take(MAX_TRANSFER + 1), &mut file);
    let done = child.wait_with_output()?;
    ensure!(
        copied? <= MAX_TRANSFER,
        "GET {url} exceeds {MAX_TRANSFER} bytes"
    );
    let message = String::from_utf8_lossy(&done.stderr);
    ensure!(
        done.status.success(),
        "curl GET {url} failed: {}",
        message.trim()
    );
    Ok(message.trim().parse()?)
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
    // All keys are single ASCII object names, never paths or URL syntax.
    // S3 permits at most 1024 bytes in a key.
    ensure!(
        !matches!(key, "" | "." | "..")
            && key.len() <= 1024
            && key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)),
        "invalid S3 object key"
    );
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
    let source = File::open(file)?;
    ensure!(
        source.metadata()?.len() <= MAX_TRANSFER,
        "PUT {key} exceeds {MAX_TRANSFER} bytes"
    );
    let digest = hash(&source)?;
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
        .args([
            "--write-out",
            "%{http_code}",
            "--output",
            NULL,
            "--upload-file",
        ])
        .arg(file)
        .arg(format!("{endpoint}/{bucket}/{key}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("can't start curl for R2 upload")?;
    let mut input = child.stdin.take().context("curl has no stdin")?;
    let sent = writeln!(input, "user = \"{access}:{secret}\"");
    drop(input);
    let done = child.wait_with_output()?;
    if !done.status.success() {
        let message = String::from_utf8_lossy(&done.stderr)
            .replace(access, "[redacted]")
            .replace(secret, "[redacted]");
        bail!(
            "curl failed to PUT {key} ({}): {}",
            done.status,
            message.trim()
        );
    }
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
    use snek::Digest;
    use std::collections::BTreeMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
        let mut block = [0u8; 64];
        if key.len() > 64 {
            block[..32].copy_from_slice(Digest::of(key).as_bytes());
        } else {
            block[..key.len()].copy_from_slice(key);
        }
        let mut ipad = [0x36u8; 64];
        let mut opad = [0x5cu8; 64];
        for i in 0..64 {
            ipad[i] ^= block[i];
            opad[i] ^= block[i];
        }
        let inner = Digest::of(&[&ipad[..], msg].concat());
        Digest::of(&[&opad[..], inner.as_bytes()].concat())
            .as_bytes()
            .try_into()
            .unwrap()
    }

    fn verify_sigv4(head: &str, expected_sha: &str, access: &str, secret: &str) {
        let mut lines = head.split("\r\n");
        let request_line = lines.next().unwrap();
        let parts: Vec<_> = request_line.split_whitespace().collect();
        assert_eq!(parts[0], "PUT", "{request_line}");
        let path = parts[1];
        assert_eq!(path, "/bucket/obj.rpkg.zst");

        let mut headers = BTreeMap::new();
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                headers.insert(k.to_ascii_lowercase(), v.trim().to_owned());
            }
        }
        assert_eq!(headers["if-none-match"], "*");
        assert_eq!(headers["x-amz-content-sha256"], expected_sha);
        assert!(headers["user-agent"].starts_with("snek/"));

        let stamp = &headers["x-amz-date"];
        let scope = format!("{}/auto/s3/aws4_request", &stamp[..8]);
        let auth = &headers["authorization"];
        let prefix = format!("AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders=");
        let rest = auth.strip_prefix(&prefix).expect(auth);
        let (signed_headers, signature) = rest.split_once(", Signature=").expect(auth);
        let canonical_headers: String = signed_headers
            .split(';')
            .map(|name| format!("{name}:{}\n", headers[name]))
            .collect();
        let canonical =
            format!("PUT\n{path}\n\n{canonical_headers}\n{signed_headers}\n{expected_sha}");
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}",
            Digest::of(canonical.as_bytes())
        );
        let mut key = format!("AWS4{secret}").into_bytes();
        for field in scope.split('/') {
            key = hmac_sha256(&key, field.as_bytes()).to_vec();
        }
        let expected_sig = hmac_sha256(&key, string_to_sign.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        assert_eq!(signature, expected_sig);
    }

    #[test]
    fn put_rejects_url_syntax_before_opening_the_source() {
        for key in [
            "",
            ".",
            "..",
            "../x",
            "/x",
            "x?query",
            "x#hash",
            "%2f",
            "{a,b}",
            "a\nb",
            &"x".repeat(1025),
        ] {
            let error = put_with(
                "https://example.org",
                "bucket",
                "id",
                "secret",
                key,
                Path::new("absent"),
            )
            .unwrap_err();
            assert!(
                error.to_string().contains("invalid S3 object key"),
                "{error}"
            );
        }
    }

    #[test]
    fn curl_errors_include_diagnostics_and_omit_credentials() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let error = put_with(
            "http://127.0.0.1:65536",
            "bucket",
            "theid",
            "thesecret",
            "obj",
            file.path(),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("curl:") && !error.contains("theid") && !error.contains("thesecret"),
            "{error}"
        );
    }

    #[test]
    fn refuses_an_oversized_download_without_a_body() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/obj", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 1024];
            assert_ne!(stream.read(&mut request).unwrap(), 0);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                MAX_TRANSFER + 1
            )
            .unwrap();
        });
        let file = tempfile::NamedTempFile::new().unwrap();
        let error = get(&url, file.path()).unwrap_err().to_string();
        server.join().unwrap();
        assert!(error.contains("(63)"), "{error}");
        assert_eq!(file.as_file().metadata().unwrap().len(), 0);
    }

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
                verify_sigv4(&text, &expected_sha, "testid", "testsecret");
                let len: usize = text
                    .to_ascii_lowercase()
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
