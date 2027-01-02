use super::*;
use snek::Digest;

/// An archive of these programs, each a script of `sh` with this in it, and its hash.
fn archive(folder: &Path, programs: &[(&str, &str)]) -> (PathBuf, Digest) {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, script) in programs {
        let bytes = format!("#!/bin/sh\n{script}\n");
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o755);
        let path = format!("tools/bin/{name}");
        tar.append_data(&mut header, path, bytes.as_bytes())
            .unwrap();
    }
    let packed = zstd::encode_all(&tar.into_inner().unwrap()[..], 1).unwrap();
    let path = folder.join("tools.tar.zst");
    fs::write(&path, &packed).unwrap();
    (path, Digest::of(&packed))
}

fn bundle(cache: &Path, sha256: Digest, url: &str, is_offline: bool) -> ToolsBundle {
    ToolsBundle {
        pin: Ok(ToolPin {
            sha256,
            url: url.to_owned(),
        }),
        cache: cache.to_owned(),
        is_offline,
        lease: Mutex::new(None),
    }
}

#[test]
fn the_builder_packs_what_mir2llvm_runs() {
    let script = include_str!("../../tools-bundle/bundle.py");
    let (_, list) = script.split_once("\nTOOLS = [\n").unwrap();
    let (list, _) = list.split_once("\n]\n").unwrap();
    let list: Vec<_> = list
        .lines()
        .map(|it| it.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    assert_eq!(list, tools::BUNDLED);
    assert!(script.contains(&format!("\nLLVM = \"{}.", tools::LLVM)));
    assert!(script.contains(&format!("\nBINARYEN = \"{}\"\n", tools::BINARYEN)));
}

#[test]
fn a_bundle_needs_its_pinned_hash() {
    let folder = tempfile::tempdir().unwrap();
    let (path, sha256) = archive(folder.path(), &[("clang", "exit 0")]);
    let pin = |sha256| ToolPin {
        sha256,
        url: "https://example.invalid/".to_owned(),
    };
    let work = folder.path().join("work");
    fs::create_dir(&work).unwrap();
    let refused = unpack(&path, &pin(Digest::of(b"another")), &work).unwrap_err();
    assert!(
        refused.to_string().contains("not the pinned"),
        "{refused:#}"
    );
    assert_eq!(fs::read_dir(&work).unwrap().count(), 0);
    let tools = unpack(&path, &pin(sha256), &work).unwrap();
    assert!(tools.join("bin/clang").is_file());
}

#[test]
fn nothing_is_downloaded_offline_or_without_a_pin() {
    let cache = tempfile::tempdir().unwrap();
    let sha256 = Digest::of(b"none");
    // Nothing answers there, and nothing asks.
    let offline = bundle(cache.path(), sha256, "http://127.0.0.1:1", true);
    let refused = format!("{:#}", offline.prefetch().unwrap_err());
    let archive = format!("http://127.0.0.1:1/tools-{sha256}.tar.zst");
    for it in [NO_DOWNLOAD, &archive, "nix profile add"] {
        assert!(refused.contains(it), "{refused}");
    }
    let unpinned = ToolsBundle {
        pin: Err("no bundle is for riscv64 linux".to_owned()),
        ..offline
    };
    let refused = format!("{:#}", unpinned.prefetch().unwrap_err());
    assert!(refused.contains("no bundle is for riscv64"), "{refused}");
    // Only for what isn't there, so this needs neither.
    unpinned.ready(&[]).unwrap();
}

#[test]
fn a_switch_is_off_as_clap_has_it() {
    for off in ["", "0", "false", "No", "off", " f "] {
        assert!(!is_truthy(Some(OsStr::new(off))), "{off}");
    }
    assert!(!is_truthy(None));
    for on in ["1", "true", "yes", "2"] {
        assert!(is_truthy(Some(OsStr::new(on))), "{on}");
    }
}

#[cfg(unix)]
#[test]
fn a_host_that_cannot_load_the_bundle_is_told_why() {
    let refusal = |bin: &Path| format!("{:#}", starts(bin).unwrap_err());
    // The kernel gives the same error for a loader that isn't there. Another process writes this one, as `stub` explains.
    let folder = tempfile::tempdir().unwrap();
    let written = Command::new("sh")
        .args([
            "-c",
            "echo '#!/lib/there-is-no-ld-linux.so.1' > \"$0\" && chmod +x \"$0\"",
        ])
        .arg(folder.path().join("clang"))
        .status()
        .unwrap();
    assert!(written.success());
    let musl = refusal(folder.path());
    assert!(musl.contains("needs glibc"), "{musl}");
    let folder = tempfile::tempdir().unwrap();
    let fails = |says: &str| {
        let script = format!("echo \"{says}\" >&2\nexit 1\n");
        crate::stub::install(&folder.path().join("clang"), &script).unwrap();
        refusal(folder.path())
    };
    let old = fails("clang: /lib/libc.so.6: version 'GLIBC_2.35' not found (required by clang)");
    assert!(old.contains("needs GLIBC_2.35, which is newer"), "{old}");
    let lacks = fails(
        "clang: error while loading shared libraries: libstdc++.so.6: cannot open shared object file",
    );
    assert!(lacks.contains("needs libstdc++.so.6, which"), "{lacks}");
    let other = fails("Illegal instruction");
    assert!(other.contains("Illegal instruction"), "{other}");
    for it in [musl, old, lacks, other] {
        assert!(it.contains(INSTEAD), "{it}");
    }
}

/// One process runs only one bundle, and its environment is for all of its threads. So each of these is a process of its own.
#[cfg(unix)]
mod alone {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::os::unix::fs::symlink;

    const URL: &str = "SNEK_TEST_TOOLS_URL";
    const SHA256: &str = "SNEK_TEST_TOOLS_SHA256";

    /// Each says its name and version, as the real ones do, and then what it was called with.
    fn programs() -> Vec<(&'static str, &'static str)> {
        let script = |name: &str| match name {
            "clang" => "echo clang version 23.1.7",
            "wasm-opt" => "echo wasm-opt version 133",
            "llvm-dlltool" => "echo OVERVIEW: llvm-dlltool; exit 1",
            "opt" => {
                "[ \"$1\" = --version ] && echo LLVM version 23.1.7 && exit\necho \"$MIR2LLVM_CLANG\"\necho \"$PATH\""
            }
            _ => "echo LLVM version 23.1.7",
        };
        tools::BUNDLED.map(|it| (it, script(it))).into()
    }

    /// Runs this test again as the only one of a process, with nothing on `PATH` but what is in `bin`.
    fn again(name: &str, bin: &Path, cache: &Path, url: &str, sha256: Digest) -> Output {
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture"])
            .arg(format!("tools_bundle::test::alone::{name}"))
            .env("PATH", bin)
            .env("HOME", cache)
            .env_remove(tools::PLAIN_CLANG)
            .env(URL, url)
            .env(SHA256, sha256.to_string())
            .output()
            .unwrap()
    }

    /// In that process, the bundle that it was told of.
    fn told() -> Option<(ToolsBundle, PathBuf)> {
        let url = std::env::var(URL).ok()?;
        let sha256 = std::env::var(SHA256).unwrap().parse().unwrap();
        let cache = std::env::home_dir().unwrap();
        Some((bundle(&cache, sha256, &url, false), cache))
    }

    fn passed(output: &Output) {
        let says = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && says.contains("1 passed"),
            "{output:?}"
        );
    }

    /// A folder with `curl` alone.
    fn only_curl(folder: &Path) -> PathBuf {
        let path = std::env::var_os("PATH").unwrap();
        let curl = std::env::split_paths(&path).map(|it| it.join("curl"));
        let bin = folder.join("path");
        fs::create_dir(&bin).unwrap();
        let curl = curl.into_iter().find(|it| it.is_file()).unwrap();
        symlink(curl, bin.join("curl")).unwrap();
        bin
    }

    #[test]
    fn an_empty_path_gets_verifies_and_runs_the_bundle() {
        if let Some((bundle, cache)) = told() {
            bundle.ready(&mir2llvm::web::TOOLS).unwrap();
            let error = bundle.ready(&["missing-new-tool"]).unwrap_err();
            assert!(error.to_string().contains("missing-new-tool"));
            let bin = cache
                .join("tools")
                .join(std::env::var(SHA256).unwrap())
                .join("bin");
            let says = tools::run_within(
                tools::command("opt").arg("run"),
                std::time::Duration::from_secs(60),
            )
            .unwrap();
            let [clang, path] = says.lines().collect::<Vec<_>>()[..] else {
                panic!("{says}")
            };
            assert_eq!(Path::new(clang), bin.join("clang"));
            assert_eq!(std::env::split_paths(path).next(), Some(bin.clone()));
            // This process keeps its own.
            assert_ne!(std::env::var("PATH").unwrap(), path);
            // Nobody can change a program that others run.
            let mode = |it: &Path| {
                use std::os::unix::fs::PermissionsExt;
                fs::metadata(it).unwrap().permissions().mode() & 0o777
            };
            assert_eq!((mode(&bin), mode(&bin.join("opt"))), (0o555, 0o555));
            // It is in use, so nothing deletes it.
            let limits = crate::store::Limits {
                age: std::time::Duration::ZERO,
                size: 0,
            };
            let later = SystemTime::now() + std::time::Duration::from_secs(9);
            crate::store::collect(&cache, limits, later, false).unwrap();
            assert!(bin.is_dir());
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let (path, sha256) = archive(folder.path(), &programs());
        let bytes = fs::read(path).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let (mut head, mut byte) = (Vec::new(), [0]);
            while !head.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                head.extend(byte);
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
                bytes.len()
            )
            .unwrap();
            stream.write_all(&bytes).unwrap();
            String::from_utf8(head).unwrap()
        });
        let (bin, cache) = (only_curl(folder.path()), folder.path().join("cache"));
        let name = "an_empty_path_gets_verifies_and_runs_the_bundle";
        passed(&again(name, &bin, &cache, &url, sha256));
        let asked = server.join().unwrap();
        assert!(
            asked.starts_with(&format!("GET /tools-{sha256}.tar.zst ")),
            "{asked}"
        );
        // Nobody listens any more, so the second run has it from the cache.
        passed(&again(name, &bin, &cache, &url, sha256));
        crate::store::thaw(&cache).unwrap();
    }

    #[test]
    fn fitting_tools_on_the_path_need_no_bundle() {
        if let Some((bundle, cache)) = told() {
            bundle.ready(&tools::BUNDLED).unwrap();
            assert_eq!(tools::command("opt").get_program(), "opt");
            assert!(!cache.exists());
            return;
        }
        let folder = tempfile::tempdir().unwrap();
        let bin = folder.path().join("bin");
        fs::create_dir(&bin).unwrap();
        // Other tests start processes meanwhile, so this can't run what it wrote itself.
        for (name, script) in programs() {
            crate::stub::install(&bin.join(name), &format!("{script}\n")).unwrap();
        }
        passed(&again(
            "fitting_tools_on_the_path_need_no_bundle",
            &bin,
            &folder.path().join("cache"),
            "http://127.0.0.1:1",
            Digest::of(b"no bundle"),
        ));
    }
}

#[test]
fn the_run_that_comes_second_can_delete_its_copy() {
    let folder = tempfile::tempdir().unwrap();
    let [first, second, to] = ["first", "second", "to"].map(|it| folder.path().join(it));
    for from in [&first, &second] {
        fs::create_dir_all(from.join("bin")).unwrap();
        fs::write(from.join("bin/clang"), "").unwrap();
        toolchain::settle(from, &to).unwrap();
    }
    assert!(!first.exists() && to.join("bin/clang").exists());
    fs::remove_dir_all(&second).unwrap();
    crate::store::thaw(&to).unwrap();
}

#[test]
fn supply_is_read_only_and_classifies_cache_state() {
    use crate::toolchain::ToolsSupply;
    let folder = tempfile::tempdir().unwrap();
    let cache = folder.path().join("cache");
    let sha256 = Digest::of(b"pinned-tools");

    let unpinned = ToolsBundle {
        pin: Err("no bundle".to_owned()),
        cache: cache.clone(),
        is_offline: false,
        lease: Mutex::new(None),
    };
    assert_eq!(unpinned.supply(), ToolsSupply::PathOnly);
    assert_eq!(unpinned.pinned_digest(), None);

    let online = bundle(&cache, sha256, "https://example.invalid", false);
    assert_eq!(online.pinned_digest(), Some(sha256));
    assert_eq!(online.supply(), ToolsSupply::Downloadable);

    let offline = bundle(&cache, sha256, "https://example.invalid", true);
    assert_eq!(offline.supply(), ToolsSupply::PathOnly);
    // Read-only classification must never create the cache dir, opening lock, or orphaned .used stamps.
    assert!(!cache.exists());

    fs::create_dir_all(cache.join("tools").join(sha256.to_string())).unwrap();
    assert_eq!(online.supply(), ToolsSupply::Cached);
    assert_eq!(offline.supply(), ToolsSupply::Cached);
    assert!(!cache.join("tools").join(format!("{sha256}.used")).exists());
    assert!(!cache.join("opening").exists());
}
