use super::*;

#[test]
fn only_the_tested_versions_are_supported() {
    for (name, says) in [
        ("clang", "clang version 23.1.6 (https://github.com/llvm)\n"),
        ("opt", "LLVM (http://llvm.org/):\n  LLVM version 23.1.7\n"),
        (
            "llvm-nm",
            "llvm-nm, compatible with GNU nm\nLLVM version 23.1.6",
        ),
        ("ld.lld", "LLD 23.1.6 (compatible with GNU linkers)"),
        ("wasm-opt", "wasm-opt version 133\r\n"),
        ("wasm-opt", "wasm-opt version 133 (version_133)\r\n"),
    ] {
        assert!(is_supported(name, says), "{name}: {says}");
    }
    for (name, says) in [
        ("clang", "Ubuntu clang version 18.1.3 (23.1)"),
        ("clang", "Apple clang version 23.0.0 (clang-2300.0.1)"),
        ("clang", ""),
        ("opt", "LLVM version 230.1.0"),
        ("wasm-opt", "wasm-opt version 132\n"),
        ("wasm-opt", "wasm-opt version 133 (version_132)\r\n"),
        ("wasm-opt", "wasm-opt version 1330"),
        // Not LLVM's.
        ("wasm-opt", "LLVM version 23.1.7"),
    ] {
        assert!(!is_supported(name, says), "{name}: {says}");
    }
}

#[test]
fn a_missing_tool_is_named() {
    let folder = tempfile::tempdir().unwrap();
    for name in BUNDLED {
        let error = probe(name, Some(folder.path())).unwrap_err();
        assert_eq!(error, format!("{name} is missing"));
    }
}

#[cfg(unix)]
#[test]
fn a_tool_of_another_version_says_which() {
    let folder = tempfile::tempdir().unwrap();
    let write = |name: &str, script: &str| {
        // Write and chmod in a short-lived child so this multi-threaded test process never holds a
        // writable descriptor to the script inode across another test's fork (which causes ETXTBSY).
        let path = folder.path().join(name);
        let status = Command::new("/bin/sh")
            .args([
                "-c",
                "printf '#!/bin/sh\\n%s\\n' \"$2\" > \"$1\" && chmod 0755 \"$1\"",
                "sh",
            ])
            .arg(&path)
            .arg(script)
            .status()
            .unwrap();
        assert!(status.success(), "write {name}: {status}");
    };
    write("opt", "echo LLVM version 22.1.0");
    write("llc", "exit 3");
    write("clang", "echo clang version 23.1.7");
    // The only one without a version.
    write(
        "llvm-dlltool",
        "[ \"$1\" = --help ] && echo OVERVIEW: llvm-dlltool; exit 1",
    );
    let check = |name| probe(name, Some(folder.path()));
    assert!(check("opt").unwrap_err().contains("LLVM version 22.1.0"));
    assert!(check("llc").unwrap_err().contains("fails with"));
    for name in ["clang", PLAIN_CLANG, "llvm-dlltool"] {
        check(name).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn an_sdk_is_found_only_if_the_caller_has_none() {
    let folder = tempfile::tempdir().unwrap();
    let sdk = folder.path().to_str().unwrap();
    let find = |own: Option<&str>, says: &str| {
        sdk_root(own.map(Into::into), Command::new("echo").arg(says))
    };
    assert_eq!(find(None, sdk), Ok(Some(sdk.into())));
    assert_eq!(find(Some(""), sdk), Ok(Some(sdk.into())));
    assert_eq!(find(Some("/own"), "/none"), Ok(None));
    for refused in [
        find(None, "/there/is/none"),
        find(None, ""),
        sdk_root(None, &mut Command::new("false")),
        sdk_root(None, &mut Command::new("/there/is/no/xcrun")),
    ] {
        let error = refused.unwrap_err();
        assert!(error.contains("xcode-select --install"), "{error}");
    }
}
