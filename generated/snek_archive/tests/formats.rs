//! Independent oracles for the translated byte codecs and parsers.
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use flate2::Compression;
use flate2::read::{GzDecoder, GzEncoder, ZlibDecoder, ZlibEncoder};
use semver::{Version, VersionReq};
use sha1::{Digest, Sha1};
use snek_archive as ours;
use std::io::Read;

fn all(mut input: impl Read) -> Vec<u8> {
    let mut data = Vec::new();
    input.read_to_end(&mut data).unwrap();
    data
}

#[test]
fn base64_and_sha1() {
    let data: Vec<u8> = (0..=255).collect();
    for n in 0..=data.len() {
        let src = &data[..n];
        assert_eq!(ours::sha1(src).as_slice(), Sha1::digest(src).as_slice());
        for (engine, url, pad) in [
            (STANDARD, false, true),
            (STANDARD_NO_PAD, false, false),
            (URL_SAFE, true, true),
            (URL_SAFE_NO_PAD, true, false),
        ] {
            let expected = engine.encode(src);
            let mut wire = vec![0; expected.len()];
            assert_eq!(
                ours::encode(src, &mut wire, url, pad).unwrap(),
                expected.len()
            );
            assert_eq!(wire, expected.as_bytes());
            let mut decoded = vec![0; n];
            assert_eq!(ours::decode(&wire, &mut decoded, url, pad).unwrap(), n);
            assert_eq!(decoded, src);
        }
    }
    for bad in ["x", "x===", "Zg=", "Zg===", "Zh==", "Zm9=", "_w==", "AA\nA"] {
        assert!(
            ours::decode(bad.as_bytes(), &mut [0; 8], false, true).is_err(),
            "{bad}"
        );
    }
    assert!(ours::decode(b"Zg==", &mut [0; 8], true, false).is_err());
}

#[test]
fn framing() {
    for size in [0, 1, 31, 257, 65535, 65536, 131073] {
        let data: Vec<_> = (0..size).map(|i| (i % 251) as u8).collect();
        let mut encoded = vec![0; size + 64];
        let n = ours::gzip(&data, &mut encoded).unwrap();
        assert_eq!(all(GzDecoder::new(&encoded[..n])), data);
        let n = ours::zlib(&data, &mut encoded).unwrap();
        assert_eq!(all(ZlibDecoder::new(&encoded[..n])), data);
        for compression in [
            Compression::none(),
            Compression::fast(),
            Compression::best(),
        ] {
            let mut dst = vec![0; size];
            let mut gzip = all(GzEncoder::new(&data[..], compression));
            let mut zlib = all(ZlibEncoder::new(&data[..], compression));
            assert_eq!(ours::gunzip(&gzip, &mut dst).unwrap(), size);
            assert_eq!(dst, data);
            dst.fill(255);
            assert_eq!(ours::unzlib(&zlib, &mut dst).unwrap(), size);
            assert_eq!(dst, data);
            if size != 0 {
                assert!(ours::gunzip(&gzip, &mut dst[..size - 1]).is_err());
                assert!(ours::unzlib(&zlib, &mut dst[..size - 1]).is_err());
            }
            let crc = gzip.len() - 8;
            gzip[crc] ^= 1;
            *zlib.last_mut().unwrap() ^= 1;
            assert!(matches!(
                ours::gunzip(&gzip, &mut dst),
                Err(ours::Error::Checksum)
            ));
            assert!(matches!(
                ours::unzlib(&zlib, &mut dst),
                Err(ours::Error::Checksum)
            ));
        }
    }
    let frame = all(GzEncoder::new(&b"abc"[..], Compression::fast()));
    for n in 0..frame.len() {
        assert!(ours::gunzip(&frame[..n], &mut [0; 3]).is_err());
    }
    let twice = frame.repeat(2);
    assert!(ours::gunzip(&twice, &mut [0; 5]).is_err());
    let mut out = [0; 6];
    assert_eq!(ours::gunzip(&twice, &mut out).unwrap(), 6);
    assert_eq!(&out, b"abcabc");
}

#[test]
fn versions() {
    let versions = [
        "0.0.0",
        "0.0.1",
        "0.0.2",
        "0.1.0",
        "0.2.0",
        "1.0.0-0",
        "1.0.0-1",
        "1.0.0-alpha.2",
        "1.0.0-alpha.10",
        "1.0.0-beta",
        "1.0.0",
        "1.0.0+build.009",
        "1.1.0",
        "1.2.3-pre",
        "1.2.3",
        "2.0.0",
        "18446744073709551615.0.0",
    ];
    for text in versions {
        let v = Version::parse(text).unwrap();
        for other in versions {
            let w = Version::parse(other).unwrap();
            assert_eq!(
                ours::compare(text.as_bytes(), other.as_bytes()).unwrap(),
                v.cmp_precedence(&w) as i8,
                "{v} vs {w}"
            );
        }
        for req in [
            "*",
            "x",
            "1",
            "0.0",
            "1.0",
            "1.*",
            "1.x.*",
            "1.0.*",
            "=1",
            "=1.0.0+build",
            "~1",
            "~1.0.0",
            "^1.0",
            "^0.0.1",
            "^0.1.0",
            "=1.0.0-alpha.2",
            ">= 1.0.0-alpha, < 2",
            ">1.0, <=1.2.3",
            ">=1.2.3-pre",
            "0.*",
            "",
            "1..0",
            ">=1,",
            "1.2 || 2",
            "1.*.2",
            "01.0.0",
            ">= 1.0.0-01",
        ] {
            let oracle = VersionReq::parse(req).ok().map(|r| r.matches(&v));
            assert_eq!(
                ours::satisfies(req.as_bytes(), text.as_bytes()).ok(),
                oracle,
                "{req} vs {v}"
            );
        }
    }
    for bad in [
        "",
        " 1.2.3",
        "1.2",
        "1.2.3.4",
        "1.02.3",
        "v1.0.0",
        "1.0.0-",
        "1.0.0+",
        "1.0.0-01",
        "1.2.3+a..b",
        "1.2.3-a_b",
        "18446744073709551616.0.0",
    ] {
        assert!(Version::parse(bad).is_err());
        assert!(ours::compare(bad.as_bytes(), b"1.0.0").is_err(), "{bad}");
    }
}

fn xml(doc: &str, path: &str) {
    let parsed = roxmltree::Document::parse(doc).unwrap();
    let mut nodes = vec![parsed.root()];
    for element in path.split('/') {
        nodes = nodes
            .into_iter()
            .flat_map(|n| n.children())
            .filter(|n| n.has_tag_name(element))
            .collect();
    }
    let mut expected = Vec::new();
    for node in nodes {
        expected.extend(node.text().unwrap_or("").as_bytes());
        expected.push(0);
    }
    let mut out = vec![0; doc.len()];
    let n = ours::read(doc.as_bytes(), path.as_bytes(), &mut out, &mut [0; 32]).unwrap();
    assert_eq!(&out[..n], expected);
}

#[test]
fn maven() {
    assert!(
        ours::read(
            b"<project><version>1<!--note-->.2</version></project>",
            b"project/version",
            &mut [0; 8],
            &mut [0; 2]
        )
        .is_err()
    );
    xml(
        r#"<?xml version="1.0" encoding="UTF-8"?><project xmlns="http://maven.apache.org/POM/4.0.0"><version>1.2.3</version><dependencies><dependency><version>4</version></dependency></dependencies></project>"#,
        "project/version",
    );
    xml(
        "<metadata><versioning><versions><!-- releases --><version>1</version><version>2&amp;3</version></versions></versioning></metadata>",
        "metadata/versioning/versions/version",
    );
    xml(
        "<metadata><version>1\r\n2\r3</version></metadata>",
        "metadata/version",
    );
    assert!(matches!(
        ours::read(
            b"<project><a>b</a></project>",
            b"project/a",
            &mut [0; 1],
            &mut [0; 2]
        ),
        Err(ours::Error::Limit)
    ));
    assert!(matches!(
        ours::read(
            b"<project><a>b</a></project>",
            b"project/a",
            &mut [0; 2],
            &mut [0; 1]
        ),
        Err(ours::Error::Limit)
    ));
    for bad in [
        "<project xsi:schemaLocation='x'/>",
        "<metadata>\u{ffff}</metadata>",
        "<!DOCTYPE metadata><metadata/>",
        "<metadata><a></metadata>",
        "<project>&x;</project>",
        "<project/><project/>",
        "<metadata>",
        "<other/>",
        "<project><!--\u{ffff}--></project>",
        "<metadata modelVersion='\u{fffe}'/>",
        "<project><a></a></project>x",
    ] {
        assert!(
            ours::read(bad.as_bytes(), b"project", &mut [0; 64], &mut [0; 8]).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn comparators() {
    for (text, expected) in [
        (">=1.2.3, <2", 13341),
        ("1.*", 181),
        ("=1.2, ~2.3.4", 11273),
        ("1.2", 162),
        ("*", 1),
    ] {
        let mut query = vec![9];
        query.extend(text.as_bytes());
        assert_eq!(ours::replay(&query), expected, "{text}");
    }
}

#[test]
fn compressible_and_incompressible() {
    let mut state = 12345u32;
    let random: Vec<_> = (0..70000)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .collect();
    let mut data = random[..32768].repeat(2);
    data.extend(vec![7; 10000]);
    for src in [data, random] {
        let mut buf = vec![0; src.len() + 32];
        let n = ours::gzip(&src, &mut buf).unwrap();
        assert_eq!(all(GzDecoder::new(&buf[..n])), src);
        if src.len() > 70000 {
            assert!(n < src.len());
        }
        let n = ours::zlib(&src, &mut buf).unwrap();
        assert_eq!(all(ZlibDecoder::new(&buf[..n])), src);
        if src.len() > 70000 {
            assert!(n < src.len());
        }
    }
}
