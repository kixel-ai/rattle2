use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use tempfile::TempDir;

/// The caches of two hosts, the first with the MIR of these programs.
fn hosts(programs: &[&str]) -> ([Mirs; 2], Named, TempDir) {
    let folder = TempDir::new().unwrap();
    let [first, second] = ["a", "b"].map(|it| Mirs::new(&folder.path().join(it), Kind::Mir));
    let named = programs.iter().map(|it| {
        let mir = format!("the MIR of {it}");
        ((*it).to_owned(), first.add(mir.as_bytes()).unwrap())
    });
    let named = named.collect();
    ([first, second], named, folder)
}

#[test]
fn public_fetch_verifies_and_uses_user_agent_then_cache_is_offline() {
    let folder = TempDir::new().unwrap();
    let mirs = Mirs::new(folder.path(), Kind::Mir);
    let bytes = b"public MIR";
    let digest = Digest::of(bytes);
    let packed = zstd::encode_all(&bytes[..], 1).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0; 1];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.extend(byte);
        }
        let request = String::from_utf8(request).unwrap();
        assert!(request.contains("GET /"));
        assert!(request.to_ascii_lowercase().contains("user-agent: snek/"));
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
            packed.len()
        )
        .unwrap();
        stream.write_all(&packed).unwrap();
    });
    let base = format!("http://{address}");
    let releases = Releases { base: None }.or_base(Some(&base));
    let wanted = Named::from([("p".to_owned(), digest)]);
    assert_eq!(releases.fetch(&wanted, &mirs).unwrap(), ["p"]);
    worker.join().unwrap();
    assert_eq!(mirs.read(digest).unwrap(), bytes);
    // A valid cache hit does not create another network request.
    assert!(releases.fetch(&wanted, &mirs).unwrap().is_empty());
}

#[test]
fn missing_mir_url_is_refused() {
    let folder = TempDir::new().unwrap();
    let mirs = Mirs::new(folder.path(), Kind::Mir);
    let digest = Digest::of(b"missing");
    let wanted = Named::from([("p".to_owned(), digest)]);
    let releases = Releases { base: None };
    for err in [
        releases.fetch(&wanted, &mirs).unwrap_err(),
        releases.check(&wanted, Kind::Mir).unwrap_err(),
        releases.upload(&wanted, &mirs).unwrap_err(),
    ] {
        assert!(err.to_string().contains("mir-url"), "{err:#}");
    }
}

#[test]
fn lines_are_no_mir_even_with_the_same_hash() {
    let ([first, second], named, folder) = hosts(&["p"]);
    let ours = Mirs::new(&folder.path().join("a"), Kind::Lines);
    assert!(ours.read(named["p"]).is_none());
    ours.add(b"the MIR of p").unwrap();
    assert_eq!(ours.read(named["p"]).unwrap(), b"the MIR of p");
    assert_eq!(first.read(named["p"]).unwrap(), b"the MIR of p");
    assert!(second.read(named["p"]).is_none());
    assert_ne!(Kind::Mir.asset(named["p"]), Kind::Lines.asset(named["p"]));
}

#[test]
fn shared_objects_transfer_once() {
    let digest = Digest::of(b"same");
    let wanted = Named::from([("one".into(), digest), ("two".into(), digest)]);
    let calls = std::sync::atomic::AtomicUsize::new(0);
    let names = each_object(&wanted, |_| {
        calls.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(true)
    })
    .unwrap();
    assert_eq!(names, ["one", "two"]);
    assert_eq!(calls.into_inner(), 1);
}

#[test]
fn decoded_limit_checks_eof_including_following_frames() {
    let bytes = b"1234";
    let digest = Digest::of(bytes);
    let mut packed = zstd::encode_all(&bytes[..], 1).unwrap();
    decode(&packed[..], digest, std::io::sink(), 4).unwrap();
    packed.extend(zstd::encode_all(&b"x"[..], 1).unwrap());
    let mut out = Vec::new();
    let error = decode(&packed[..], digest, &mut out, 4).unwrap_err();
    assert!(error.to_string().contains("exceeds 4"), "{error}");
    assert_eq!(out, bytes);
    assert!(decode(&packed[..packed.len() - 1], digest, std::io::sink(), 4).is_err());
}

#[test]
fn a_changed_byte_is_refused() {
    let ([first, _], named, folder) = hosts(&["p"]);
    let asset = folder.path().join("asset.rpkg.zst");
    let whole = fs::read(first.path(named["p"])).unwrap();
    for index in 0..whole.len() {
        let mut bytes = whole.clone();
        bytes[index] ^= 1;
        fs::write(&asset, bytes).unwrap();
        // Some bits of zstd's header mean nothing, and then the MIR is the right one.
        let mut decoded = Vec::new();
        if verify(&asset, named["p"], &mut decoded).is_ok() {
            assert_eq!(decoded, b"the MIR of p");
        }
    }
    for length in 0..whole.len() {
        fs::write(&asset, &whole[..length]).unwrap();
        assert!(verify(&asset, named["p"], std::io::sink()).is_err());
    }
    fs::write(&asset, zstd::encode_all(&b"the MIR of q"[..], 1).unwrap()).unwrap();
    let refused = verify(&asset, named["p"], std::io::sink()).unwrap_err();
    assert!(refused.to_string().contains("SHA-256"));
}

#[test]
fn a_damaged_file_here_is_as_good_as_none() {
    let ([first, _], named, _folder) = hosts(&["p"]);
    let other = zstd::encode_all(&b"the MIR of q"[..], 1).unwrap();
    // Another package, and no package.
    for bytes in [&other[..], b"the MIR of p"] {
        fs::write(first.path(named["p"]), bytes).unwrap();
        assert!(first.read(named["p"]).is_none());
    }
    first.add(b"the MIR of p").unwrap();
    assert!(first.read(named["p"]).is_some());

    let folder = TempDir::new().unwrap();
    let lines = Mirs::new(folder.path(), Kind::Lines);
    let digest = lines.add(b"the lines of p").unwrap();
    assert!(lines.read(digest).is_some());
    fs::write(lines.path(digest), b"the lines of q").unwrap();
    assert!(lines.read(digest).is_none());
}

#[test]
fn a_hash_that_was_cut_off_is_refused() {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("mir")).unwrap();
    let path = folder.path().join("mir").join(HASH_FILE);
    let digest = Digest::of(b"");
    fs::write(folder.path().join("mir/sources.sha256"), b"").unwrap();
    let beside = [("sources.sha256".to_owned(), Digest::of(b""))].into();
    let alone = hash_file(digest, &beside);
    fs::write(&path, &alone).unwrap();
    assert_eq!(committed(folder.path()).unwrap(), digest);
    for text in ["", "e3b0  rpkg.json\n", &digest.to_string()] {
        fs::write(&path, text).unwrap();
        assert!(committed(folder.path()).is_err(), "{text}");
    }
}

#[test]
fn files_of_two_proofs_are_refused() {
    let folder = TempDir::new().unwrap();
    let mir = folder.path().join("mir");
    fs::create_dir(&mir).unwrap();
    let write = |name: &str, text: &str| fs::write(mir.join(name), text).unwrap();
    let digest = Digest::of(b"");
    let names = ["shown.mir", "sources.sha256", "f_cases.txt"];
    let beside = names.map(|it| (it.to_owned(), Digest::of(it.as_bytes())));
    write(HASH_FILE, &hash_file(digest, &beside.into()));
    for name in names {
        write(name, name);
    }
    assert_eq!(committed(folder.path()).unwrap(), digest);
    for name in names {
        write(name, "of another proof");
        assert!(committed(folder.path()).is_err(), "{name}");
        fs::remove_file(mir.join(name)).unwrap();
        assert!(committed(folder.path()).is_err(), "no {name}");
        write(name, name);
    }
    write("g_cases.txt", "left behind");
    let refused = committed(folder.path()).unwrap_err().to_string();
    assert!(refused.contains("`snek prove --write`"), "{refused}");
}

#[test]
fn a_file_is_read_again_only_after_a_write() {
    let folder = TempDir::new().unwrap();
    for (kind, digest) in Kind::ALL.map(|it| {
        let digest = Mirs::new(folder.path(), it).add(b"the bytes").unwrap();
        (it, digest)
    }) {
        // Each is another run.
        let open = || Mirs::new(folder.path(), kind);
        let path = open().path(digest);
        #[cfg(unix)]
        crate::seen::test::settle(&path);
        assert!(!open().is_seen(digest));
        assert!(open().renew(digest));
        assert_eq!(open().is_seen(digest), cfg!(unix));
        assert!(open().renew(digest));
        assert_eq!(open().is_seen(digest), cfg!(unix));

        // After a day, a use is noted, and it is read once more.
        let old = SystemTime::now() - RENEWED * 2;
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(old).unwrap();
        #[cfg(unix)]
        crate::seen::test::settle(&path);
        assert!(open().renew(digest));
        let used = fs::metadata(&path).unwrap().modified().unwrap();
        assert!(used > old);
        #[cfg(unix)]
        crate::seen::test::settle(&path);
        assert!(open().renew(digest));
        assert_eq!(open().is_seen(digest), cfg!(unix));

        // In place, of the same size, and with the old time.
        let whole = fs::read(&path).unwrap();
        let mut bytes = whole.clone();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&path, bytes).unwrap();
        file.set_modified(used).unwrap();
        assert!(!open().renew(digest), "another byte");
        fs::write(&path, whole).unwrap();
        assert!(open().renew(digest));
        fs::remove_file(&path).unwrap();
        assert!(!open().renew(digest));
    }
}

#[test]
fn only_what_git_has_of_a_program_is_known() {
    let (cache, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mirs = Mirs::new(cache.path(), Kind::Mir);
    let [digest, other] = [&b"a package"[..], b"another"].map(|it| mirs.add(it).unwrap());
    assert!(!mirs.is_committed(folder.path(), digest), "no file");
    fs::create_dir(folder.path().join("mir")).unwrap();
    fs::write(folder.path().join("mir/sources.sha256"), b"").unwrap();
    let beside = [("sources.sha256".to_owned(), Digest::of(b""))].into();
    let hashes = hash_file(digest, &beside);
    let place = folder.path().join("mir").join(HASH_FILE);
    crate::repo::write(&place, hashes.as_bytes()).unwrap();
    assert!(mirs.is_committed(folder.path(), digest));
    assert!(!mirs.is_committed(folder.path(), other));
    fs::remove_file(mirs.path(digest)).unwrap();
    assert!(!mirs.is_committed(folder.path(), digest), "no package");
}
