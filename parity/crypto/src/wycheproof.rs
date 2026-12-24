//! Wycheproof's vectors, from C2SP's own repository. `parity/crypto/fetch.sh` downloads them.

use crate::driver::answers;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    number_of_tests: usize,
    test_groups: Vec<Group>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[derive(Default)]
struct Group {
    key_size: usize,
    iv_size: usize,
    tag_size: usize,
    public_key: String,
    tests: Vec<Test>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Test {
    tc_id: usize,
    result: String,
    public: String,
    private: String,
    shared: String,
    key: String,
    iv: String,
    aad: String,
    msg: String,
    ct: String,
    tag: String,
    ctx: String,
    sig: String,
}

/// A request, and whether an answer to it is right.
type Case = (String, Box<dyn Fn(&str) -> bool>);

fn or_none(text: &str) -> &str {
    if text.is_empty() { "-" } else { text }
}

fn x25519(_: &Group, test: &Test) -> Vec<Case> {
    let shared = test.shared.clone();
    let is_zero = shared.chars().all(|it| it == '0');
    // "acceptable" is for points that some libraries refuse, and RFC 7748 gives them a value too.
    let value = (
        format!("x25519 {} {}", test.private, test.public),
        shared.clone(),
    );
    let agreed = (
        format!("ecdh {} {}", test.private, test.public),
        if is_zero { "zero".into() } else { shared },
    );
    [value, agreed]
        .into_iter()
        .map(|(ask, right)| -> Case { (ask, Box::new(move |it| it == right)) })
        .collect()
}

fn aes_gcm(group: &Group, test: &Test) -> Vec<Case> {
    if (group.key_size, group.iv_size, group.tag_size) != (256, 96, 128) {
        return vec![];
    }
    let sealed = format!("{}{}", test.ct, test.tag);
    let given = format!("{} {} {}", test.key, test.iv, or_none(&test.aad));
    let is_valid = test.result == "valid";
    let opened = if is_valid {
        format!("ok {}", or_none(&test.msg))
    } else {
        "fail".into()
    };
    let mut cases: Vec<Case> = vec![(
        format!("open {given} {sealed}"),
        Box::new(move |it| it == opened),
    )];
    if is_valid {
        cases.push((
            format!("seal {given} {}", or_none(&test.msg)),
            Box::new(move |it| it == sealed),
        ));
    }
    cases
}

fn hmac(size: &'static str) -> impl Fn(&Group, &Test) -> Vec<Case> {
    move |_, test| {
        let (tag, is_valid) = (test.tag.clone(), test.result == "valid");
        let ask = format!("hmac {size} {} {}", or_none(&test.key), or_none(&test.msg));
        vec![(ask, Box::new(move |it| it.starts_with(&tag) == is_valid))]
    }
}

fn ml_dsa(group: &Group, test: &Test) -> Vec<Case> {
    let right = if test.result == "valid" {
        "valid"
    } else {
        "invalid"
    };
    // This program reads nothing at all as no bytes.
    vec![(
        format!(
            "verify 65 {} {} {} {}",
            group.public_key, test.msg, test.ctx, test.sig
        ),
        Box::new(move |it| it == right),
    )]
}

fn check_file(name: &str, program: &str, cases: impl Fn(&Group, &Test) -> Vec<Case>) {
    let path = format!(".tmp/wycheproof/{name}-cb2308fa39a7.json");
    let file: File = serde_json::from_slice(&std::fs::read(&path).expect("fetch.sh got it"))
        .expect("it is Wycheproof's");
    assert_eq!(
        file.number_of_tests,
        file.test_groups
            .iter()
            .map(|it| it.tests.len())
            .sum::<usize>()
    );
    let (mut ids, mut lines, mut checks) = (vec![], vec![], vec![]);
    for group in &file.test_groups {
        for test in &group.tests {
            for (line, check) in cases(group, test) {
                ids.push(test.tc_id);
                lines.push(line);
                checks.push(check);
            }
        }
    }
    let found = answers(program, lines);
    for ((id, check), answer) in ids.iter().zip(&checks).zip(&found) {
        assert!(check(answer), "{name}, test {id}: {answer:.200}");
    }
    ids.dedup();
    println!(
        "Wycheproof {name}: {} of its {} tests, as {} requests",
        ids.len(),
        file.number_of_tests,
        found.len()
    );
}

pub fn check() {
    check_file("x25519", "x25519cli", x25519);
    check_file("aes_gcm", "tlscli", aes_gcm);
    check_file("hmac_sha384", "sha2cli", hmac("384"));
    check_file("hmac_sha512", "sha2cli", hmac("512"));
    check_file("mldsa_65_verify", "mldsacli", ml_dsa);
}
