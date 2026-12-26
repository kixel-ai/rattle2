use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use tempfile::TempDir;

/// GitHub's command line, with a folder for each release.
const GH: &str = include_str!("gh.sh");

struct GitHub {
    folder: TempDir,
    gh: PathBuf,
}

impl GitHub {
    fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let gh = folder.path().join("gh");
        fs::write(&gh, GH).unwrap();
        fs::write(folder.path().join("state"), "uploaded").unwrap();
        GitHub { folder, gh }
    }

    fn releases(&self) -> Releases<'_> {
        Releases {
            repository: "o/r",
            base: None,
            // A test that runs a file that it wrote fails if another one forks in between.
            gh: ["bash".into(), self.gh.clone().into()].into(),
        }
    }

    fn asset(&self, digest: Digest) -> PathBuf {
        let release = self.folder.path().join(release_of(digest));
        release.join(Kind::Mir.asset(digest))
    }
}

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
    let releases = Releases {
        repository: "o/r",
        base: Some(&base),
        gh: vec![],
    };
    let wanted = Named::from([("p".to_owned(), digest)]);
    assert_eq!(releases.fetch(&wanted, &mirs).unwrap(), ["p"]);
    worker.join().unwrap();
    assert_eq!(mirs.read(digest).unwrap(), bytes);
    // A valid cache hit does not create another network request.
    assert!(releases.fetch(&wanted, &mirs).unwrap().is_empty());
}

#[test]
fn lines_are_no_mir_even_with_the_same_hash() {
    let (github, ([first, second], named, folder)) = (GitHub::new(), hosts(&["p"]));
    let releases = github.releases();
    releases.upload(&named, &first).unwrap();
    let ours = Mirs::new(&folder.path().join("a"), Kind::Lines);
    assert!(ours.read(named["p"]).is_none());
    ours.add(b"the MIR of p").unwrap();
    assert_eq!(releases.upload(&named, &ours).unwrap(), ["p"]);
    assert!(second.read(named["p"]).is_none());
    let lines = github
        .asset(named["p"])
        .with_file_name(Kind::Lines.asset(named["p"]));
    verify(&lines, named["p"], std::io::sink()).unwrap();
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
fn an_upload_replaces_nothing() {
    let (github, ([first, _], named, _folder)) = (GitHub::new(), hosts(&["p"]));
    let releases = github.releases();
    releases.upload(&named, &first).unwrap();
    fs::write(github.asset(named["p"]), "another's").unwrap();
    assert!(releases.upload(&named, &first).unwrap().is_empty());
    assert_eq!(fs::read(github.asset(named["p"])).unwrap(), b"another's");
}

#[test]
fn a_changed_byte_is_refused() {
    let (github, ([first, _], named, _folder)) = (GitHub::new(), hosts(&["p"]));
    let releases = github.releases();
    releases.upload(&named, &first).unwrap();
    let asset = github.asset(named["p"]);
    let whole = fs::read(&asset).unwrap();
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
fn an_upload_that_was_cut_off_counts_as_none() {
    let (github, ([first, _], named, _folder)) = (GitHub::new(), hosts(&["p"]));
    fs::write(github.folder.path().join("state"), "starter").unwrap();
    let releases = github.releases();
    let refused = format!("{:#}", releases.upload(&named, &first).unwrap_err());
    assert!(
        refused.contains("isn't whole in the release mir-"),
        "{refused}"
    );
    assert_eq!(
        releases.assets(&release_of(named["p"])).unwrap().unwrap()[&Kind::Mir.asset(named["p"])]
            .state,
        "starter"
    );
    // Nor does the next one take what that left for whole.
    let refused = format!("{:#}", releases.upload(&named, &first).unwrap_err());
    assert!(refused.contains("delete it there"), "{refused}");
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
    let alone = hash_file(digest, &BTreeMap::new());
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
        crate::seen::test::settle(&path);
        assert!(!open().is_seen(digest));
        assert!(open().renew(digest));
        assert!(open().is_seen(digest), "a run noted that it read it");
        assert!(open().renew(digest));
        assert!(open().is_seen(digest), "a renewal keeps that");

        // After a day, a use is noted, and it is read once more.
        let old = SystemTime::now() - RENEWED * 2;
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(old).unwrap();
        crate::seen::test::settle(&path);
        assert!(open().renew(digest));
        let used = fs::metadata(&path).unwrap().modified().unwrap();
        assert!(used > old);
        crate::seen::test::settle(&path);
        assert!(open().renew(digest));
        assert!(open().is_seen(digest));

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
    let hashes = hash_file(digest, &BTreeMap::new());
    let place = folder.path().join("mir").join(HASH_FILE);
    crate::repo::write(&place, hashes.as_bytes()).unwrap();
    assert!(mirs.is_committed(folder.path(), digest));
    assert!(!mirs.is_committed(folder.path(), other));
    fs::remove_file(mirs.path(digest)).unwrap();
    assert!(!mirs.is_committed(folder.path(), digest), "no package");
}
