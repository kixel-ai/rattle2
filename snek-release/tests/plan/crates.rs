//! Per-package release configuration against a scratch registry.

use super::*;

const PARK: &str = "[release.crates.parked]\nrelease = false\n";
const MATRIX: &str = "[release.crates.codec]\nfeatures = [[\"default\"], [\"session\"]]\n";

#[test]
fn release_crates_refuse_invalid_selections() {
    let fixture = Fixture::new(
        "",
        &[
            ("parked", "0.1.0", ""),
            ("tool", "0.1.0", "publish = false\n"),
        ],
    );
    for (config, reason) in [
        (
            "[release.crates.missing]\nrelease = false",
            "release.crates.missing",
        ),
        ("[release.crates.tool]\nrelease = false", "publish = false"),
        (
            "[release.crates.parked]\nfeatures = [[\"missing\"]]",
            "unknown feature `missing`",
        ),
        (
            "[release.crates.parked]\nfeatures = []",
            "at least one feature set",
        ),
        (
            "[release.crates.parked]\nfeatures = [[\"default\"], [\"default\"]]",
            "duplicate feature set",
        ),
    ] {
        fixture.edit("snek.toml", config);
        let err = fixture.run().unwrap_err();
        assert!(err.contains(reason), "{config}: {err}");
    }
    for entry in [
        "groups = { g = [\"parked\"] }",
        "policy = { parked = \"fix\" }",
    ] {
        fixture.edit("snek.toml", &format!("[release]\n{entry}\n{PARK}"));
        let err = fixture.run().unwrap_err();
        assert!(
            err.contains("parked") && err.contains("release = false"),
            "{err}"
        );
    }
    fixture.edit("snek.toml", PARK);
    let err = plan_with(&fixture, &["--package", "parked"]).unwrap_err();
    assert!(
        err.contains("--package names parked") && err.contains("release = false"),
        "{err}"
    );
}

#[test]
fn release_crates_refuse_packaged_dependencies_on_unpublished_members() {
    for (table, version, kind) in [
        ("dependencies", "0.1", "normal"),
        ("build-dependencies", "0.1", "build"),
        ("dev-dependencies", "0.1", "dev"),
        (
            "target.'cfg(any(unix, windows,))'.dev-dependencies",
            "*",
            "dev",
        ),
    ] {
        let tail = format!(
            "[{table}]\nother = {{ package = \"parked\", path = \"../parked\", version = \"{version}\" }}\n"
        );
        let fixture = Fixture::new("", &[("parked", "0.1.0", ""), ("live", "0.1.0", &tail)]);
        fixture.edit("snek.toml", PARK);
        let err = fixture.run().unwrap_err();
        assert!(
            err.contains("live")
                && err.contains(kind)
                && err.contains("parked")
                && err.contains("release = false"),
            "{err}"
        );
        if kind == "dev" {
            assert!(err.contains("path-only"), "{err}");
        }
    }
}

fn cached_apis(fixture: &Fixture) -> Vec<PathBuf> {
    std::fs::read_dir(fixture.cache().join("snek/release/rustdoc"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| !p.to_string_lossy().ends_with(".artifacts.json"))
        .collect()
}

#[test]
fn deleting_the_feature_and_its_matrix_row_still_breaks_the_published_contract() {
    let fixture = Fixture::new(
        "",
        &[("codec", "1.0.0", "[features]\nsession = []\nfuzz = []\n")],
    );
    fixture.edit("snek.toml", MATRIX);
    fixture.commit("feat: stable session", "");
    fixture.publish();
    let manifest = std::fs::read_to_string(fixture.root.join("codec/Cargo.toml")).unwrap();
    fixture.edit(
        "codec/Cargo.toml",
        manifest.split_once("[features]").unwrap().0,
    );
    assert!(
        fixture
            .run()
            .unwrap_err()
            .contains("unknown feature `session`")
    );
    fixture.edit(
        "snek.toml",
        "[release.crates.codec]\nfeatures = [[\"default\"]]\n",
    );
    fixture.commit("fix: remove session and internal fuzzing", "");
    let plan = fixture.plan();
    expect(&plan, &[("codec", "2.0.0", "major")]);
    let breaks = &krate(&plan, "codec")["breaks"];
    assert_eq!(breaks.as_array().unwrap().len(), 1);
    assert_eq!(
        breaks[0]["message"],
        "features [\"session\"]: feature `session` removed"
    );
}

#[test]
fn adding_a_feature_to_a_row_cannot_mask_removal_of_existing_api() {
    let fixture = Fixture::new("", &[("codec", "1.0.0", "")]);
    fixture.check_api();
    fixture.publish();
    fixture.edit(
        "snek.toml",
        "[release.crates.codec]\nfeatures = [[\"default\", \"session\"]]\n",
    );
    let manifest = std::fs::read_to_string(fixture.root.join("codec/Cargo.toml")).unwrap();
    fixture.edit(
        "codec/Cargo.toml",
        &format!("{manifest}\n[features]\nsession = []\n"),
    );
    fixture.edit(
        "codec/src/lib.rs",
        "#[cfg(feature = \"session\")] pub fn f() {}\n",
    );
    fixture.commit("fix: move f behind session", "");
    let plan = fixture.plan();
    expect(&plan, &[("codec", "2.0.0", "major")]);
    assert_eq!(lints(&plan, "codec"), ["function_missing"]);
    assert!(
        krate(&plan, "codec")["breaks"][0]["message"]
            .as_str()
            .unwrap()
            .contains("[\"default\"]")
    );
    assert_eq!(cached_apis(&fixture).len(), 1);
}

#[test]
fn only_configured_feature_names_are_stable_even_in_a_closure() {
    let fixture = Fixture::new(
        "",
        &[(
            "codec",
            "1.0.0",
            "[features]\ndefault = [\"session\"]\nsession = [\"decode\"]\ndecode = []\n",
        )],
    );
    fixture.edit("snek.toml", MATRIX);
    fixture.commit("feat: session", "");
    fixture.publish();
    let manifest = std::fs::read_to_string(fixture.root.join("codec/Cargo.toml")).unwrap();
    let renamed = manifest.replace("decode", "internals");
    fixture.edit("codec/Cargo.toml", &renamed);
    fixture.commit("fix: rename internal feature", "");
    expect(&fixture.plan(), &[("codec", "1.0.1", "patch")]);
    fixture.edit(
        "codec/Cargo.toml",
        &renamed.replace("default = [\"session\"]", "default = []"),
    );
    fixture.commit("fix: change defaults", "");
    let plan = fixture.plan();
    expect(&plan, &[("codec", "2.0.0", "major")]);
    assert_eq!(
        krate(&plan, "codec")["breaks"][0]["message"],
        "features [\"default\"]: feature `default` no longer enables `session`"
    );
}

#[test]
fn resolver_one_applies_member_flags_to_the_selected_library() {
    let fixture = Fixture::new(
        "",
        &[(
            "codec",
            "1.0.0",
            "[features]\ndefault = [\"client\"]\nclient = []\nsession = []\n",
        )],
    );
    fixture.check_api();
    fixture.edit("Cargo.toml", "[workspace]\nmembers = [\"codec\"]\nresolver = \"1\"\n[package]\nname = \"root\"\nversion = \"0.1.0\"\nedition = \"2018\"\npublish = false\n");
    fixture.edit("src/lib.rs", "");
    fixture.edit("snek.toml", MATRIX);
    let code = "#[cfg(all(feature = \"session\", not(feature = \"client\")))] pub fn open() {}\n";
    fixture.edit("codec/src/lib.rs", code);
    fixture.lock();
    fixture.commit("feat: session", "");
    fixture.publish();
    fixture.edit("codec/src/lib.rs", &code.replace("{}", "{ let _ = 1; }"));
    fixture.commit("fix: implementation", "");
    expect(&fixture.plan(), &[("codec", "1.0.1", "patch")]);
}

#[test]
fn published_parked_dependency_supplies_the_baseline_offline() {
    let fixture = Fixture::new("", &[("alpha", "0.1.0", ""), ("codec", "1.0.0", ON_ALPHA)]);
    fixture.check_api();
    fixture.publish();
    fixture.edit("snek.toml", "[release.crates.alpha]\nrelease = false\n");
    fixture.edit("codec/src/lib.rs", "pub fn f() { alpha::f() }\n");
    fixture.commit("fix: use parked dependency", "");
    let plan = fixture
        .run_with(|command| {
            command.env("CARGO_NET_OFFLINE", "true");
        })
        .unwrap();
    expect(&plan, &[("codec", "1.0.1", "patch")]);
}

#[test]
fn release_crates_check_separate_apis_and_reuse_only_the_matching_baseline() {
    let fixture = Fixture::new(
        "",
        &[(
            "codec",
            "1.0.0",
            "[features]\ndefault = [\"client\"]\nclient = []\nsession = []\ninternals = []\nfuzz = []\n",
        )],
    );
    fixture.check_api();
    fixture.edit("snek.toml", MATRIX);
    fixture.edit(
        "codec/src/lib.rs",
        r#"
        #[cfg(all(feature = "session", feature = "client"))]
        compile_error!("the two sets cannot be unified");
        #[cfg(feature = "session")] pub fn open() {}
        #[cfg(feature = "client")] pub fn client() {}
        #[cfg(feature = "internals")] pub fn unstable() {}
    "#,
    );
    fixture.commit("feat: codec", "");
    fixture.publish();
    let manifest = std::fs::read_to_string(fixture.root.join("codec/Cargo.toml")).unwrap();
    fixture.edit("codec/Cargo.toml", &manifest.replace("fuzz = []\n", ""));
    let client = r#"#[cfg(feature = "client")] pub fn client() {}"#;
    fixture.edit(
        "codec/src/lib.rs",
        &format!("{client}\n#[cfg(feature = \"session\")] pub fn open() {{}}\n"),
    );
    fixture.commit("fix: remove internal features and API", "");
    expect(&fixture.plan(), &[("codec", "1.0.1", "patch")]);
    let cached = cached_apis(&fixture);
    assert_eq!(cached.len(), 2);
    let docs = cached
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect::<Vec<_>>();
    for item in ["open", "client"] {
        assert_eq!(
            docs.iter()
                .filter(|json| json.contains(&format!("\"name\":\"{item}\"")))
                .count(),
            1
        );
    }

    fixture.edit(
        "codec/src/lib.rs",
        &format!("{client}\n#[cfg(feature = \"client\")] pub fn extra() {{}}\n"),
    );
    fixture.commit("fix: drop session API and extend default API", "");
    // Reverse the order on a warm cache. The findings must follow the set, not its slot.
    fixture.edit(
        "snek.toml",
        "[release.crates.codec]\nfeatures = [[\"session\"], [\"default\"]]\n",
    );
    let plan = fixture.plan();
    expect(&plan, &[("codec", "2.0.0", "major")]);
    assert_eq!(lints(&plan, "codec"), ["function_missing"]);
    let codec = krate(&plan, "codec");
    assert!(
        codec["breaks"][0]["message"]
            .as_str()
            .unwrap()
            .contains("[\"session\"]"),
        "{codec}"
    );
    assert!(
        codec["additions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["source"] == "rustdoc"
                && a["message"].as_str().unwrap().contains("[\"default\"]")
                && a["items"] == json!(["function codec::extra"])),
        "{codec}"
    );
    assert_eq!(cached_apis(&fixture).len(), 2);
    let output = fixture
        .command()
        .arg("plan")
        .arg("--index")
        .arg(&fixture.index)
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let summary = String::from_utf8(output.stdout).unwrap();
    assert!(
        summary.contains("break: features [\"session\"]")
            && summary.contains("addition: features [\"default\"]"),
        "{summary}"
    );
    let err = plan_with(&fixture, &["--max", "additive"]).unwrap_err();
    assert!(
        err.contains("[\"session\"]") && err.contains("codec::open"),
        "{err}"
    );
}

#[test]
fn no_features_and_defaults_are_distinct_builds() {
    let fixture = Fixture::new(
        "",
        &[(
            "codec",
            "1.0.0",
            "[features]\ndefault = [\"client\"]\nclient = []\n",
        )],
    );
    fixture.check_api();
    fixture.edit(
        "snek.toml",
        "[release.crates.codec]\nfeatures = [[], [\"default\"]]\n",
    );
    fixture.edit(
        "codec/src/lib.rs",
        "#[cfg(not(feature = \"client\"))] pub fn minimal() {}\n",
    );
    fixture.commit("feat: minimal mode", "");
    fixture.publish();
    fixture.edit("codec/src/lib.rs", "");
    fixture.commit("fix: drop minimal API", "");
    let plan = fixture.plan();
    assert_eq!(lints(&plan, "codec"), ["function_missing"]);
    assert!(
        krate(&plan, "codec")["breaks"][0]["message"]
            .as_str()
            .unwrap()
            .contains("features []")
    );
}

#[test]
fn release_crates_new_feature_is_additive_without_a_baseline_build() {
    let fixture = Fixture::new("", &[("codec", "1.0.0", "")]);
    fixture.check_api();
    fixture.publish();
    fixture.edit("snek.toml", MATRIX);
    let manifest = std::fs::read_to_string(fixture.root.join("codec/Cargo.toml")).unwrap();
    fixture.edit(
        "codec/Cargo.toml",
        &format!("{manifest}\n[features]\nsession = []\ndecode = []\n"),
    );
    fixture.edit(
        "codec/src/lib.rs",
        "pub fn f() {}\n#[cfg(feature = \"session\")] pub fn open() {}\n",
    );
    fixture.commit("fix: optional session", "");
    let plan = fixture.plan();
    expect(&plan, &[("codec", "1.1.0", "minor")]);
    let additions = &krate(&plan, "codec")["additions"];
    assert_eq!(additions.as_array().unwrap().len(), 1, "{additions}");
    assert_eq!(
        additions[0]["message"],
        "features [\"session\"]: feature `session` added"
    );
    assert_eq!(cached_apis(&fixture).len(), 1);
    fixture.edit(
        "snek.toml",
        "[release.crates.codec]\nfeatures = [[\"session\"]]\n",
    );
    let plan = fixture.plan();
    let codec = krate(&plan, "codec");
    assert_eq!(codec["api_checked"], false);
    assert!(codec["notes"].to_string().contains("no published Rust API"));
    assert_eq!(codec["level"], "additive");
}

#[test]
fn release_crates_label_a_break_propagated_through_only_one_set() {
    let fixture = Fixture::new(
        "",
        &[
            ("alpha", "0.1.0", ""),
            (
                "codec",
                "1.0.0",
                &format!("{ON_ALPHA}\n[features]\nsession = []\n"),
            ),
        ],
    );
    fixture.check_api();
    fixture.edit("snek.toml", MATRIX);
    fixture.edit("alpha/src/lib.rs", "pub struct Handle;\n");
    fixture.edit(
        "codec/src/lib.rs",
        "#[cfg(feature = \"session\")] pub fn open(_: alpha::Handle) {}\n",
    );
    fixture.commit("feat: session handle", "");
    fixture.publish();
    fixture.edit(
        "alpha/src/lib.rs",
        "pub struct Handle;\npub fn added() {}\n",
    );
    fixture.commit("feat(alpha)!: new semantics", "");
    let plan = fixture.plan();
    let breaks = &krate(&plan, "codec")["breaks"];
    assert_eq!(breaks.as_array().unwrap().len(), 1, "{plan}");
    assert_eq!(breaks[0]["source"], "public-dependency");
    assert!(
        breaks[0]["message"]
            .as_str()
            .unwrap()
            .contains("[\"session\"]"),
        "{breaks}"
    );
}
