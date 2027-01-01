use super::*;
use crate::manifest::{Entry, Root};
use alloc::string::ToString;

const COMMIT: &str = "3237c1496bb7566637d2bacf51c67d8c984d4e56";

fn host(arch: &'static str, os: &'static str) -> Host {
    Host {
        arch,
        os,
        triple: format!("{arch}-of-{os}"),
        has_aarch32: false,
        has_simd128: true,
    }
}

/// `plain` is tested where the root says, `wide` is `spike`, and `kernel` is also tested on vector registers.
fn manifest() -> Manifest {
    manifest_without("")
}

fn manifest_without(left_out: &str) -> Manifest {
    let root: Root = toml::from_str(&format!(
        "targets = [\"host\", \"asan\", \"wasm32\", \"armv7\"]\nrepository = \"a/b\"\n[rattle]\ncommit = \"{COMMIT}\"\n\
         hosts = {{}}\n[upstream]\n"
    ))
    .unwrap();
    let entry = |text: &str| -> Entry { toml::from_str(text).unwrap() };
    let entries = [
        (
            "plain",
            "[rs]\nexports = ['p::f']\n[rs.wrappers]\nwrapper = [\"host\"]",
        ),
        (
            "spike",
            "[rs]\ntargets = [\"host\", \"asan\"]\nexports = ['p::f']",
        ),
        (
            "kernel",
            "[rs]\ntargets = [\"host\", \"asan\", \"wasm32\", \"armv7\", \"simd\"]\nexports = ['p::f']\navx2 = true",
        ),
        (
            "shared",
            "[rs]\ntargets = [\"host\", \"tsan\"]\nexports = ['p::f']",
        ),
    ];
    let entries = entries.into_iter().filter(|it| it.0 != left_out);
    let entries = entries.map(|(folder, text)| (folder.to_owned(), entry(text)));
    Manifest::new(root, entries.collect()).unwrap()
}

fn members(more: &[&str]) -> BTreeSet<String> {
    let all = [
        "plain",
        "wrapper",
        "spike",
        "kernel",
        "shared",
        "unlisted",
        "snek",
        "mir2rs",
        "stand-ins",
    ];
    all.iter().chain(more).map(ToString::to_string).collect()
}

fn crates(name: &str) -> Vec<String> {
    let mut all = all(&host("x86_64", "linux")).into_iter();
    let target = all.find(|it| it.name == name).unwrap();
    let tools = ["snek", "mir2rs"]
        .into_iter()
        .map(ToString::to_string)
        .collect();
    let all_members = members(&[]);
    let without: BTreeSet<_> = if ["wasm32", "armv7"].contains(&target.name) {
        ["stand-ins"].into_iter().map(ToString::to_string).collect()
    } else {
        BTreeSet::new()
    };
    let found = target
        .crates_with_tools(&manifest(), &all_members, &tools, &without)
        .unwrap();
    found.into_iter().collect()
}

#[test]
fn a_crate_is_tested_where_its_file_says_and_one_without_a_file_everywhere() {
    let everything = [
        "kernel",
        "plain",
        "shared",
        "spike",
        "stand-ins",
        "unlisted",
        "wrapper",
    ];
    assert_eq!(crates("debug"), everything);
    let without = |names: &[&str]| -> Vec<_> {
        let left = everything.iter().filter(|it| !names.contains(it));
        left.map(ToString::to_string).collect()
    };
    assert_eq!(crates("release"), everything);
    // Those that a file has for no other target than the host are left out.
    let asan = ["shared", "wrapper"];
    assert_eq!(crates("asan"), without(&asan));
    let narrow = ["shared", "spike", "stand-ins", "wrapper"];
    assert_eq!(crates("wasm32"), without(&narrow));
    assert_eq!(crates("armv7"), without(&narrow));
    // What only has to build has the crates by hand around the others too.
    let built = ["shared", "spike"];
    assert_eq!(crates("web"), without(&built));
    // These are only for the crates that ask.
    assert_eq!(crates("tsan"), ["shared"]);
    assert_eq!(crates("avx2"), ["kernel"]);
    assert_eq!(crates("no-avx2"), ["kernel"]);
    assert_eq!(crates("no-fma"), ["kernel"]);
    assert_eq!(crates("miri"), everything);
}

#[test]
fn cargo_targets_keep_parallel_directories_and_share_simd_fallbacks() {
    let targets = all(&host("x86_64", "linux"));
    for name in ["no-avx2", "no-fma"] {
        assert!(targets.iter().any(|target| target.name == name));
    }
    for target in targets {
        if target.name == "no-avx2" || target.name == "no-fma" {
            assert_eq!(target.cargo_dir_name(), "no-avx2-fma");
        } else {
            assert_eq!(target.cargo_dir_name(), target.name);
        }
    }
}

#[test]
fn a_crate_that_only_a_file_knows_is_an_error() {
    let debug = all(&host("x86_64", "linux")).remove(0);
    let mut fewer = members(&[]);
    fewer.remove("wrapper");
    let error = debug.crates(&manifest(), &fewer).unwrap_err();
    assert!(error.to_string().contains("`wrapper`"), "{error}");
    // As are Miri's own.
    let mut all = all(&host("x86_64", "linux")).into_iter();
    let scalar = all.find(|it| it.name == "miri-scalar").unwrap();
    let error = scalar.crates(&manifest(), &members(&[])).unwrap_err();
    assert!(error.to_string().contains("`h264_transform`"), "{error}");
    let own = members(&["h264_transform", "wire_simd"]);
    assert_eq!(scalar.crates(&manifest(), &own).unwrap().len(), 2);
}

#[test]
fn few_crates_run_on_32_bits_and_the_others_have_to_build() {
    let run_names = [
        "boundary",
        "h264_transform",
        "kuic_base",
        "moq_auth",
        "moq_mux_core",
        "moq_mux_fmp4",
        "moq_wire",
        "slab",
        "wire_simd",
    ];
    let crates = members(&run_names);
    let run: BTreeSet<_> = run_names.into_iter().map(ToString::to_string).collect();
    for target in all(&host("x86_64", "linux")) {
        let run_here = if ["wasm32", "armv7"].contains(&target.name) {
            &run
        } else {
            &BTreeSet::new()
        };
        let built = target.only_built(&crates, run_here).unwrap();
        if ["wasm32", "armv7"].contains(&target.name) {
            assert_eq!(built, members(&[]), "{}", target.name);
            // One that isn't tested there can't be among those that run.
            let error = target.only_built(&members(&[]), &run).unwrap_err();
            assert!(error.to_string().contains("`boundary`"), "{error}");
        } else {
            assert_eq!(built, BTreeSet::new(), "{}", target.name);
        }
    }
}

#[test]
fn only_slow_builds_have_few_random_inputs() {
    let all = all(&host("x86_64", "linux"));
    let smoked = all
        .iter()
        .filter(|it| it.environment.contains_key("SNEK_SMOKE"));
    let smoked: Vec<_> = smoked.map(|it| it.name).collect();
    assert_eq!(smoked, ["debug", "wasm32", "armv7"]);
    let documented = all.iter().filter(|it| it.has_docs);
    let documented: Vec<_> = documented.map(|it| it.name).collect();
    assert_eq!(documented, ["debug"]);
}

#[test]
fn a_target_that_no_crate_has_is_an_error() {
    let mut all = all(&host("x86_64", "linux")).into_iter();
    let tsan = all.find(|it| it.name == "tsan").unwrap();
    let error = tsan.crates(&manifest_without("shared"), &members(&[]));
    let error = error.unwrap_err().to_string();
    assert!(error.contains("no snek.toml has the target"), "{error}");
}

#[test]
fn a_key_has_how_a_target_tests_and_not_which_crates() {
    let own = all(&host("x86_64", "linux")).remove(0);
    let settings = own.settings();
    let mut same = own.clone();
    same.listed = Runner::Simd;
    same.is_chosen = true;
    same.without = &["plain"];
    same.only = Some(&["plain"]);
    same.refuses = &["plain"];
    assert_eq!(same.settings(), settings);
    let others: [fn(&mut Target); 11] = [
        |it| it.name = "other",
        |it| it.tool = Tool::Miri,
        |it| it.arguments.push("--release"),
        |it| it.triple = Some("other".to_owned()),
        |it| *it = it.clone().set("a", "b"),
        |it| it.emulator = Some("wasmtime"),
        |it| it.cpu = Some("qemu64"),
        |it| it.select = vec!["--lib"],
        |it| it.has_docs = false,
        |it| it.runtime = Some(""),
        |it| it.is_only_built = true,
    ];
    let mut seen = BTreeSet::from([settings]);
    for change in others {
        let mut other = own.clone();
        change(&mut other);
        assert!(seen.insert(other.settings()), "{other:?}");
    }
    // Each target has its own.
    let all = all(&host("x86_64", "linux"));
    let distinct: BTreeSet<_> = all.iter().map(Target::settings).collect();
    assert_eq!(distinct.len(), all.len());
}

fn names(chosen: &Chosen) -> Vec<&str> {
    chosen.targets.iter().map(|it| it.name).collect()
}

fn asked(words: &[&str]) -> Vec<String> {
    words.iter().map(ToString::to_string).collect()
}

#[test]
fn all_but_miri_and_the_interpreter_run_unasked() {
    let chosen = choose(&host("x86_64", "linux"), &[]).unwrap();
    let expected = [
        "debug",
        "release",
        "scalar",
        "avx2",
        "no-avx2",
        "no-fma",
        "simd128",
        "asan",
        "tsan",
        "wasm32",
        "web",
        "armv7-gnu",
    ];
    assert_eq!(names(&chosen), expected);
    let skipped: Vec<_> = chosen.skipped.iter().map(|it| it.0).collect();
    assert_eq!(skipped, ["neon", "armv7"]);
    assert!(!chosen.is_interpreted);
}

#[test]
fn a_host_names_what_it_cannot_run() {
    for arm in [host("aarch64", "macos"), host("aarch64", "linux")] {
        let chosen = choose(&arm, &[]).unwrap();
        let skipped: Vec<_> = chosen.skipped.iter().map(|it| it.0).collect();
        assert_eq!(skipped, ["avx2", "no-avx2", "no-fma", "armv7"]);
        assert!(names(&chosen).contains(&"armv7-gnu"));
        for word in skipped {
            let error = choose(&arm, &asked(&["asan", word])).unwrap_err();
            assert!(
                error.to_string().contains(&format!("can't run {word}")),
                "{error}"
            );
        }
        // A group still runs its native targets.
        let chosen = choose(&arm, &asked(&["host"])).unwrap();
        assert_eq!(
            names(&chosen),
            ["debug", "release", "scalar", "simd128", "neon"]
        );
        let neon = named(&arm, "neon").unwrap();
        assert_eq!(neon.emulator, None);
        assert_eq!(neon.triple, None);
        assert_eq!(known(&arm, "armv7").unwrap().name, "armv7");
    }

    let pi = Host {
        has_aarch32: true,
        ..host("aarch64", "linux")
    };
    let chosen = choose(&pi, &asked(&["neon", "armv7"])).unwrap();
    assert_eq!(names(&chosen), ["neon", "armv7", "armv7-gnu"]);
    assert!(chosen.targets.iter().all(|it| it.emulator.is_none()));
    let armv7 = named(&pi, "armv7").unwrap();
    assert_eq!(
        armv7.triple.as_deref(),
        Some("armv7-unknown-linux-musleabihf")
    );
    assert!(!armv7.is_only_built);
    assert!(armv7.refuses.is_empty());

    let x86 = host("x86_64", "linux");
    for word in ["neon", "armv7"] {
        let error = choose(&x86, &asked(&[word])).unwrap_err();
        assert!(
            error.to_string().contains(&format!("can't run {word}")),
            "{error}"
        );
    }
    let gnu = choose(&x86, &asked(&["armv7-gnu"])).unwrap();
    assert_eq!(names(&gnu), ["armv7-gnu"]);
    assert!(gnu.targets[0].is_only_built);
    assert_eq!(gnu.targets[0].refuses, ["spike"]);
}

#[test]
fn a_word_is_a_target_or_a_group() {
    let host = host("x86_64", "linux");
    for (words, expected) in [
        (
            &["miri"][..],
            &[
                "miri",
                "miri-scalar",
                "miri-i686",
                "miri-s390x",
                "miri-i586",
                "miri-aarch64",
            ][..],
        ),
        (&["miri-scalar"], &["miri-scalar"]),
        (&["asan", "web"], &["asan", "web"]),
        (&["wasm32", "web"], &["wasm32", "web"]),
        (&["interp"], &[]),
    ] {
        let chosen = choose(&host, &asked(words)).unwrap();
        assert_eq!(names(&chosen), expected);
        assert_eq!(chosen.is_interpreted, words == ["interp"]);
    }
    let error = choose(&host, &asked(&["asan", "riscv"])).unwrap_err();
    assert!(error.to_string().contains("`riscv`"), "{error}");
    assert_eq!(named(&host, "miri").unwrap().name, "miri");
    assert!(named(&host, "host").is_err());
    assert!(
        named(
            &super::Host {
                arch: "aarch64",
                ..host
            },
            "avx2"
        )
        .is_err()
    );
}
