//! Random inputs, which the proven programs, `rind` and `aws-lc` have to answer alike.

use crate::{
    driver::{answers, encode_hex, hex, unhex},
    libraries::{ALL, AwsLc, Library},
};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use rand::{Rng, RngExt, SeedableRng, rngs::StdRng};
use serde_json::json;

fn bytes(rng: &mut StdRng, most: usize) -> Vec<u8> {
    let mut found = vec![0; rng.random_range(0..=most)];
    rng.fill_bytes(&mut found);
    found
}

/// Asks for all, and compares each answer with what both libraries say.
fn compare(kind: &str, program: &str, cases: Vec<(String, [String; 2])>) {
    let (lines, right): (Vec<_>, Vec<_>) = cases.into_iter().unzip();
    let found = answers(program, lines);
    for (answer, right) in found.iter().zip(&right) {
        for (library, right) in ALL.iter().zip(right) {
            assert_eq!(answer, right, "{kind} differs from {}", library.name());
        }
    }
    println!(
        "random {kind}: {} as rind and aws-lc have them",
        found.len()
    );
}

/// What the program has to say of a signature, from each library.
fn verdicts(public: &[u8], message: &[u8], signature: &[u8]) -> [String; 2] {
    ALL.map(|it| {
        if it.verify(public, message, signature) {
            "valid"
        } else {
            "invalid"
        }
        .into()
    })
}

/// This program reads nothing at all as no bytes, such as for the context here.
fn ml_dsa(rng: &mut StdRng, count: usize) {
    let mut asked = vec![];
    for _ in 0..count {
        let (seed, message, random) = (
            rng.random::<[u8; 32]>(),
            bytes(rng, 300),
            rng.random::<[u8; 32]>(),
        );
        asked.push((seed, message, random));
    }
    let lines = |it: &([u8; 32], Vec<u8>, [u8; 32])| {
        format!(
            "sign-seed 65 {} {}  {}",
            hex(&it.0),
            encode_hex(&it.1),
            hex(&it.2)
        )
    };
    let signed = answers("mldsacli", asked.iter().map(lines).collect());
    let mut cases = vec![];
    for ((seed, message, _), signature) in asked.iter().zip(&signed) {
        let public = ALL.map(|it| it.public_key(seed));
        assert_eq!(public[0], public[1]);
        let ours = unhex(signature);
        assert_eq!(
            verdicts(&public[0], message, &ours),
            ["valid", "valid"],
            "its signature"
        );
        for library in ALL {
            let mut theirs = library.sign(seed, message);
            for is_damaged in [false, true] {
                if is_damaged {
                    let at = rng.random_range(0..theirs.len());
                    theirs[at] ^= 1 << rng.random_range(0..8);
                }
                let right = verdicts(&public[0], message, &theirs);
                assert_eq!(right[0] == "valid", !is_damaged);
                let ask = format!(
                    "verify 65 {} {}  {}",
                    hex(&public[0]),
                    encode_hex(message),
                    hex(&theirs)
                );
                cases.push((ask, right));
            }
        }
    }
    println!(
        "random ML-DSA-65 signatures: rind and aws-lc accept {}",
        signed.len()
    );
    compare("ML-DSA-65 verdicts", "mldsacli", cases);
}

/// JWS that we made, one way right and others wrong. The program takes only the form that ACME needs.
fn jose(rng: &mut StdRng, count: usize) {
    let url = "https://relay.test/token";
    let text = |data: &[u8]| BASE64_URL_SAFE_NO_PAD.encode(data);
    let (mut lines, mut right) = (vec![], vec![]);
    for _ in 0..count {
        let (seed, payload) = (rng.random::<[u8; 32]>(), bytes(rng, 300));
        let public = AwsLc.public_key(&seed);
        let nonce = text(&bytes(rng, 16));
        let make = |alg: &str, at: &str, damage: usize| {
            let header = json!({ "alg": alg, "kid": "k", "nonce": nonce, "url": at });
            let (header, body) = (text(header.to_string().as_bytes()), text(&payload));
            let mut signature = AwsLc.sign(&seed, format!("{header}.{body}").as_bytes());
            signature[100] ^= damage as u8;
            let whole =
                json!({ "protected": header, "payload": body, "signature": text(&signature) })
                    .to_string();
            let compact = format!("{header}.{body}.{}", text(&signature));
            let ask = |it: &str| {
                format!(
                    "jwsverify 0 {} {} kid {} {}",
                    hex(it.as_bytes()),
                    hex(url.as_bytes()),
                    hex(b"k"),
                    hex(&public)
                )
            };
            (ask(&whole), ask(&compact))
        };
        let (whole, compact) = make("ML-DSA-65", url, 0);
        let ok = format!(
            "ok kid {} {} {} {} 0 1",
            hex(b"k"),
            hex(nonce.as_bytes()),
            hex(url.as_bytes()),
            hex(&payload)
        );
        for (line, answer) in [
            (whole, ok),
            (compact, "unreadable 0".into()),
            (make("ML-DSA-65", url, 1).0, "badsig 1".into()),
            (make("ES256", url, 0).0, "badalg 0".into()),
            (make("none", url, 0).0, "badalg 0".into()),
            (
                make("ML-DSA-65", "https://relay.test/other", 0).0,
                "wrongurl 0".into(),
            ),
        ] {
            lines.push(line);
            right.push(answer);
        }
    }
    let found = answers("josecli", lines);
    assert_eq!(found, right);
    println!(
        "JWS that we signed with aws-lc, damaged, or wrote another way: {} answers as we expect",
        found.len()
    );
}

pub fn check(count: usize, seed: u64) {
    println!("seed {seed}");
    let rng = &mut StdRng::seed_from_u64(seed);
    let mut cases = vec![];
    for _ in 0..count {
        let (secret, point) = (rng.random::<[u8; 32]>(), rng.random::<[u8; 32]>());
        let ask = format!("ecdh {} {}", hex(&secret), hex(&point));
        cases.push((
            ask,
            ALL.map(|it| {
                it.x25519(&secret, &point)
                    .map_or("zero".into(), |it| hex(&it))
            }),
        ));
    }
    compare("X25519", "x25519cli", cases);
    let mut cases = vec![];
    for _ in 0..count {
        let (key, data) = (bytes(rng, 300), bytes(rng, 2000));
        for bits in [256, 384, 512] {
            cases.push((
                format!("sha {bits} {}", hex(&data)),
                ALL.map(|it| hex(&it.sha(bits, &data))),
            ));
        }
        for bits in [384, 512] {
            cases.push((
                format!("hmac {bits} {} {}", hex(&key), hex(&data)),
                ALL.map(|it| hex(&it.hmac(bits, &key, &data))),
            ));
        }
    }
    compare("SHA-2 and HMAC", "sha2cli", cases);
    let mut cases = vec![];
    for _ in 0..count {
        let (key, iv) = (rng.random::<[u8; 32]>(), rng.random::<[u8; 12]>());
        let (aad, data) = (bytes(rng, 40), bytes(rng, 2000));
        let given = format!("{} {} {}", hex(&key), hex(&iv), hex(&aad));
        let mut sealed = ALL.map(|it| it.seal(&key, iv, &aad, &data));
        cases.push((
            format!("seal {given} {}", hex(&data)),
            sealed.each_ref().map(|it| hex(it)),
        ));
        cases.push((
            format!("open {given} {}", hex(&sealed[0])),
            [format!("ok {}", hex(&data)), format!("ok {}", hex(&data))],
        ));
        let at = rng.random_range(0..sealed[0].len());
        sealed[0][at] ^= 1 << rng.random_range(0..8);
        cases.push((
            format!("open {given} {}", hex(&sealed[0])),
            ["fail".into(), "fail".into()],
        ));
    }
    compare("AES-256-GCM", "tlscli", cases);
    // Each needs several signatures.
    ml_dsa(rng, count.div_ceil(20));
    jose(rng, count.div_ceil(20));
}
