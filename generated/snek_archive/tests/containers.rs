//! Use the same entry model for both directions and for archives from the toolchain.
use snek_archive::{Entry, Error, tar, untar, unzip, zip as pack_zip};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Write},
};

type Files = BTreeMap<Vec<u8>, Vec<u8>>;
const EMPTY: Entry = Entry {
    mode: 0o644,
    name_end: 0,
    hard_link: false,
    start: 0,
    data: 0,
    end: 0,
};

fn flatten(files: &Files) -> (Vec<u8>, Vec<Entry>) {
    let mut bytes = Vec::new();
    let mut entries = Vec::new();
    for (path, body) in files {
        let start = bytes.len();
        bytes.extend(path);
        let data = bytes.len();
        bytes.extend(body);
        entries.push(Entry {
            mode: if path.ends_with(b"/") { 0o755 } else { 0o644 },
            name_end: data,
            hard_link: false,
            start,
            data,
            end: bytes.len(),
        });
    }
    (bytes, entries)
}

// Largest fixture is the semver 1.0.28 tar (150,528 bytes and 25 entries).
// These test-only budgets also cover the synthetic multiblock round trip.
const FIXTURE_BYTES: usize = 150_528;
const FIXTURE_ENTRIES: usize = 25;

fn bounded(mut source: impl Read, limit: usize) -> Vec<u8> {
    let mut data = Vec::new();
    source
        .by_ref()
        .take(limit as u64)
        .read_to_end(&mut data)
        .unwrap();
    assert_eq!(source.read(&mut [0]).unwrap(), 0, "fixture exceeds budget");
    data
}

fn oracle(bytes: &[u8], zipped: bool) -> Files {
    let mut result = Files::new();
    let mut room = FIXTURE_BYTES;
    let mut insert = |name: Vec<u8>, entry: &mut dyn Read| {
        assert!(result.len() < FIXTURE_ENTRIES);
        room = room.checked_sub(name.len()).unwrap();
        let body = bounded(entry, room);
        room -= body.len();
        assert!(result.insert(name, body).is_none());
    };
    if zipped {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).unwrap();
            insert(entry.name().unwrap().as_bytes().to_vec(), &mut entry);
        }
    } else {
        let mut archive = tar::Archive::new(bytes);
        for entry in archive.entries().unwrap() {
            let mut entry = entry.unwrap();
            insert(entry.path_bytes().into_owned(), &mut entry);
        }
    }
    result
}

fn read(bytes: &[u8], zipped: bool, size: usize, count: usize) -> Result<Files, Error> {
    let mut data = vec![0; size];
    let mut slots = vec![EMPTY; count];
    let n = if zipped {
        unzip(bytes, &mut data, &mut slots)?
    } else {
        untar(bytes, &mut data, &mut slots)?
    };
    let mut result = Files::new();
    for e in &slots[..n] {
        assert!(
            result
                .insert(
                    data[e.start..e.name_end].to_vec(),
                    data[e.data..e.end].to_vec()
                )
                .is_none()
        );
    }
    Ok(result)
}

fn compare(bytes: &[u8], zipped: bool) {
    let files = oracle(bytes, zipped);
    let (data, slots) = flatten(&files);
    let len = data.len();
    let n = slots.len();
    assert_eq!(read(bytes, zipped, len, n).unwrap(), files);
    assert!(read(bytes, zipped, len - 1, n).is_err());
    assert!(read(bytes, zipped, len, n - 1).is_err());
    for end in [0, 1, 15, bytes.len() - 1] {
        assert!(read(&bytes[..end], zipped, len, n).is_err());
    }
}

fn write(files: &Files, method: u8, reverse: bool) -> Result<Vec<u8>, Error> {
    let (data, mut slots) = flatten(files);
    if reverse {
        slots.reverse();
    }
    let mut buf = vec![0; data.len() * 2 + 4096 * (files.len() + 1)];
    let n = if method == 0 {
        tar(&data, &mut slots, &mut buf)?
    } else {
        pack_zip(&data, &mut slots, &mut buf, method == 2)?
    };
    buf.truncate(n);
    Ok(buf)
}

#[test]
fn deterministic_writers() {
    let files = Files::from([
        (b"a/".to_vec(), vec![]),
        (b"a/b".to_vec(), vec![42; 70000]),
        (b"z".to_vec(), vec![]),
        (vec![b'p'; 127], b"extended name".to_vec()),
    ]);
    for method in 0..=2 {
        let wire = write(&files, method, false).unwrap();
        assert_eq!(write(&files, method, true).unwrap(), wire);
        if method == 2 {
            assert!(wire.len() < 70000);
        }
        assert_eq!(oracle(&wire, method != 0), files);
        compare(&wire, method != 0);
    }
}

fn rust_tar(names: &[&str], kind: tar::EntryType) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for name in names {
        let mut h = tar::Header::new_ustar();
        h.set_mode(0o644);
        h.set_entry_type(kind);
        h.set_size(0);
        h.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        if kind.is_symlink() {
            h.set_link_name("../escape").unwrap();
        }
        h.set_cksum();
        builder.append(&h, &b""[..]).unwrap();
    }
    builder.into_inner().unwrap()
}

fn rust_zip(name: &str) -> Vec<u8> {
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    archive.start_file(name, options).unwrap();
    archive.write_all(&vec![1; 4096]).unwrap();
    archive.finish().unwrap().into_inner()
}

#[test]
fn refusal() {
    compare(&rust_tar(&["a", "b"], tar::EntryType::Regular), false);
    compare(&rust_zip("a/b"), true);
    for name in [
        "../x",
        "/tmp/b",
        "a/../b",
        "a//b",
        "a/./b",
        "a\\b",
        "C:/x",
        "NUL.txt",
        "con   .exe",
        "Com2 .dll",
        "file:stream",
        "b/aux/",
    ] {
        let files = Files::from([(name.as_bytes().to_vec(), vec![1])]);
        assert!(matches!(write(&files, 0, false), Err(Error::Path)));
        assert!(matches!(write(&files, 1, false), Err(Error::Path)));
        assert!(matches!(
            read(&rust_tar(&[name], tar::EntryType::Regular), false, 128, 1),
            Err(Error::Path)
        ));
        let mut packed = rust_zip(&"q".repeat(name.len()));
        let central = packed.len() - 22 - 46 - name.len();
        packed[30..30 + name.len()].copy_from_slice(name.as_bytes());
        packed[central + 46..central + 46 + name.len()].copy_from_slice(name.as_bytes());
        assert!(matches!(read(&packed, true, 8192, 1), Err(Error::Path)));
    }
    let mut header = rust_tar(&["valid"], tar::EntryType::Regular);
    header[0] ^= 1;
    assert!(matches!(read(&header, false, 128, 1), Err(Error::Checksum)));
    let mut pax = write(&Files::from([(vec![b'a'; 120], vec![])]), 0, false).unwrap();
    let at = pax.windows(5).position(|part| part == b"path=").unwrap() + 5;
    pax[at..at + 3].copy_from_slice(b"../");
    assert!(matches!(read(&pax, false, 512, 1), Err(Error::Path)));
    for pair in [["a", "a"], ["a", "A"], ["a", "a/b"]] {
        assert!(matches!(
            read(&rust_tar(&pair, tar::EntryType::Regular), false, 128, 2),
            Err(Error::Duplicate)
        ));
    }
    assert!(matches!(
        read(&rust_tar(&["a"], tar::EntryType::Symlink), false, 128, 1),
        Err(Error::Unsupported)
    ));
    let mut packed = rust_zip("abc");
    let central = packed.len() - 22 - 46 - 3;
    // Lie consistently in both headers. Bound the inflater by the declared length
    // even when the caller has spare room for the actual expansion.
    packed[22..26].copy_from_slice(&1u32.to_le_bytes());
    packed[central + 24..central + 28].copy_from_slice(&1u32.to_le_bytes());
    let mut dst = [0xaa; 8192];
    assert!(matches!(
        unzip(&packed, &mut dst, &mut [EMPTY]),
        Err(Error::Limit)
    ));
    assert!(dst[4..].iter().all(|&b| b == 0xaa));
    let mut packed = rust_zip("abc");
    packed[central + 41] = 0xa1;
    assert!(matches!(read(&packed, true, 8192, 1), Err(Error::Path)));
    let mut packed = rust_zip("abc");
    packed[30..33].copy_from_slice(b"../");
    assert!(matches!(read(&packed, true, 8192, 1), Err(Error::Path)));
    let mut packed = rust_zip("abc");
    packed[14] ^= 1;
    packed[central + 16] ^= 1;
    assert!(matches!(read(&packed, true, 8192, 1), Err(Error::Checksum)));
    let files = Files::from([(b"aaa".to_vec(), vec![]), (b"bbb".to_vec(), vec![])]);
    let mut packed = write(&files, 1, false).unwrap();
    packed[33 + 30..33 + 33].fill(b'a');
    let dir = packed.len() - 22 - 3;
    packed[dir..dir + 3].copy_from_slice(b"aaa");
    assert!(matches!(read(&packed, true, 128, 2), Err(Error::Duplicate)));
}

// The external corpus is only mounted by the offline sandbox invocation in the README.
#[test]
#[ignore = "requires /fixtures in rattle/sandbox.sh --offline --empty-home"]
fn external() {
    let fixture = |name: &str| {
        bounded(
            std::fs::File::open(format!("/fixtures/{name}")).unwrap(),
            FIXTURE_BYTES,
        )
    };
    for name in ["package.whl", "package.aar", "package.jar"] {
        compare(&fixture(name), true);
    }
    let src = fixture("package.crate");
    let tar = bounded(flate2::read::GzDecoder::new(src.as_slice()), FIXTURE_BYTES);
    let mut output = vec![0; tar.len()];
    assert_eq!(snek_archive::gunzip(&src, &mut output).unwrap(), tar.len());
    assert_eq!(output, tar);
    compare(&tar, false);
    let pom = String::from_utf8(fixture("package.pom")).unwrap();
    let doc = roxmltree::Document::parse(&pom).unwrap();
    let version = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("version"))
        .unwrap()
        .text()
        .unwrap();
    let mut out = vec![0; pom.len()];
    let n = snek_archive::read(pom.as_bytes(), b"project/version", &mut out, &mut [0; 32]).unwrap();
    assert_eq!(&out[..n], format!("{version}\0").as_bytes());
}

fn bundles(format: bool, link: &str) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let header_for_bundle = || {
        if format {
            tar::Header::new_gnu()
        } else {
            tar::Header::new_ustar()
        }
    };
    let mut header = header_for_bundle();
    header.set_mode(0o755);
    header.set_size(64);
    header.set_entry_type(tar::EntryType::Regular);
    builder
        .append_data(&mut header, "tools/bin/clang", &[12; 64][..])
        .unwrap();
    let mut header = header_for_bundle();
    header.set_mode(0o755);
    header.set_entry_type(tar::EntryType::Link);
    header.set_size(0);
    header.set_link_name(link).unwrap();
    builder
        .append_data(&mut header, "tools/bin/cc", &[][..])
        .unwrap();
    builder.into_inner().unwrap()
}

#[test]
fn bundle_links_and_modes() {
    for gnu in [false, true] {
        let wire = bundles(gnu, "tools/bin/clang");
        let mut bytes = [0; 160];
        let mut entries = [EMPTY; 2];
        assert_eq!(untar(&wire, &mut bytes, &mut entries).unwrap(), 2);
        assert!(entries[0].hard_link && !entries[1].hard_link);
        for entry in entries {
            assert_eq!(entry.mode, 0o755);
            assert_eq!(&bytes[entry.data..entry.end], &[12; 64]);
        }
        assert!(matches!(
            untar(&wire, &mut bytes[..120], &mut entries),
            Err(Error::Limit)
        ));
        for target in ["../out", "tools/bin/cc", "tools/bin/Clang", "missing"] {
            assert!(
                untar(&bundles(gnu, target), &mut bytes, &mut entries).is_err(),
                "{target}"
            );
        }
    }
    let files = Files::from([(b"script".to_vec(), b"echo".to_vec())]);
    for mode in [0o644, 0o755] {
        let (data, mut entries) = flatten(&files);
        entries[0].mode = mode;
        let mut wire = vec![0; 2048];
        let size = tar(&data, &mut entries, &mut wire).unwrap();
        let mut archive = tar::Archive::new(&wire[..size]);
        let entry = archive.entries().unwrap().next().unwrap().unwrap();
        assert_eq!(entry.header().mode().unwrap() as usize, mode);
        let mut got = [EMPTY];
        untar(&wire[..size], &mut [0; 64], &mut got).unwrap();
        assert_eq!(got[0].mode, mode);
    }
}

#[test]
fn tar_metadata() {
    let mut builder = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_ustar();
    let global = b"52 comment=0123456789012345678901234567890123456789\n";
    header.set_size(global.len() as u64);
    header.set_entry_type(tar::EntryType::XGlobalHeader);
    builder
        .append_data(&mut header, "pax_global_header", &global[..])
        .unwrap();
    let mut header = tar::Header::new_gnu();
    header.set_size(2);
    header.set_mode(0o644);
    let path = format!("dir/{}/package", "a".repeat(110));
    builder.append_data(&mut header, &path, &b"ok"[..]).unwrap();
    let mut wire = builder.into_inner().unwrap();
    let files = read(&wire, false, 256, 1).unwrap();
    assert_eq!(files[path.as_bytes()], b"ok");
    let at = wire
        .windows(path.len())
        .position(|x| x == path.as_bytes())
        .unwrap();
    wire[at..at + 3].copy_from_slice(b"../");
    assert!(matches!(read(&wire, false, 256, 1), Err(Error::Path)));
}

// Read the trusted, digest-pinned stdlib tar after decompressing it as documented.
#[test]
#[ignore = "requires SNEK_STDLIB_TAR, about 7 GB of RAM"]
fn stdlib() {
    let tar = bounded(
        std::fs::File::open(std::env::var_os("SNEK_STDLIB_TAR").unwrap()).unwrap(),
        3_216_670_720,
    );
    let mut bytes = vec![0; 3_211_056_609 + 465_522 + 155_819_285];
    let mut slots = vec![EMPTY; 8389];
    assert_eq!(untar(&tar, &mut bytes, &mut slots).unwrap(), 8389);
    assert_eq!(slots.iter().filter(|s| s.hard_link).count(), 3109);
    assert_eq!(
        slots.iter().map(|s| s.end - s.data).sum::<usize>(),
        3_211_056_609 + 155_819_285
    );
    assert!(
        slots
            .iter()
            .any(|s| &bytes[s.start..s.name_end] == b"stdlib/antt" && s.mode == 0o755)
    );
}

#[test]
fn jar_marker_is_empty() {
    // JarOutputStream tags its first member in both the local and central headers.
    for marker in [&[][..], &[1][..]] {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let mut options = zip::write::FullFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        // The Rust writer reserves Java's ID. Give it a private field and retag
        // both headers after writing, without changing any offsets or lengths.
        options.add_extra_field(0xabcd, marker, false).unwrap();
        writer.start_file("META-INF/MANIFEST.MF", options).unwrap();
        writer.write_all(b"Manifest-Version: 1.0\r\n\r\n").unwrap();
        let mut wire = writer.finish().unwrap().into_inner();
        let offsets: Vec<_> = wire
            .windows(2)
            .enumerate()
            .filter(|(_, w)| *w == [0xcd, 0xab])
            .map(|(i, _)| i)
            .collect();
        assert_eq!(offsets.len(), 2);
        for at in offsets {
            wire[at..at + 2].copy_from_slice(&0xcafe_u16.to_le_bytes());
        }
        if marker.is_empty() {
            compare(&wire, true);
        } else {
            assert!(matches!(read(&wire, true, 128, 1), Err(Error::Unsupported)));
        }
    }
}
