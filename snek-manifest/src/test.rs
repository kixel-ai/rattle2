use super::*;

const ENTRY: &str = "[rs]\nexports = [\"c::f\", \"c::g\"]\n";

#[test]
fn a_key_of_another_name_is_refused_at_every_level() {
    for root in [
        "crates_dir = \"rattle\"",
        "mir_url = \"https://a\"",
        "[release]\npost_bump = []",
        "[release.ffi]\ndemo = true",
        "[release.ffi.demo]\nmaven-group = \"dev.moq\"",
    ] {
        assert!(toml::from_str::<Root>(root).is_err(), "{root}");
        assert!(repository(root).is_err(), "{root}");
    }
    for more in [
        "avx2_roots = []",
        "stand_ins = {}",
        "test_32bit = true",
        "zero = []",
        "zeroed = \"c::T\"",
        "unknown = 1",
        "[ffi]\nmay_panic = true",
        "[ffi]\nrefused_by_python = []",
        "[ffi]\nasync_functions = []",
        "[c]\nexports = {}\nimport = {}",
    ] {
        let text = format!("{ENTRY}{more}");
        assert!(toml::from_str::<Entry>(&text).is_err(), "{text}");
        assert!(repository(&text).is_err(), "{text}");
    }
    let text = format!(
        "{ENTRY}avx2 = \"leaves\"\navx2-roots = [\"c::f\"]\ntest-32bit = true\nzeroed = [\"c::T\"]\n[rs.stand-ins]\na = \"b\""
    );
    let rs = toml::from_str::<Entry>(&text).unwrap().rs.unwrap();
    assert_eq!((rs.avx2, rs.avx2_roots.len()), (Avx2::Leaves, 1));
    assert_eq!(rs.zeroed, ["c::T"]);
    assert!(rs.test_32bit && rs.stand_ins.contains_key("a"));
}

/// Such a crate has no other key, and must not look like the root of a repository.
#[test]
fn a_model_only_crate_is_no_repository() {
    let text = "model-only = true";
    assert!(repository(text).unwrap().is_none());
    assert!(toml::from_str::<Entry>(text).unwrap().model_only);
    assert!(!toml::from_str::<Entry>(ENTRY).unwrap().model_only);
    for text in ["model_only = true", "model-only = 1"] {
        assert!(repository(text).is_err(), "{text}");
    }
}

#[test]
fn ffi_names_only_what_it_can() {
    let check = |ffi: &str| {
        let text = format!("{ENTRY}[ffi]\n{ffi}");
        toml::from_str::<Entry>(&text).unwrap().check_ffi()
    };
    assert_eq!(
        check("refused = [\"c::f\"]\nrefused-by-python = [\"c::g\"]"),
        Ok(())
    );
    // Python has no async calls to lose.
    assert_eq!(
        check("refused-by-python = [\"c::g\"]\nasync-functions = [\"c::f\", \"c::g\"]"),
        Ok(())
    );
    for (ffi, why) in [
        ("refused = [\"c::h\"]", "doesn't export c::h"),
        ("refused-by-python = [\"c::h\"]", "doesn't export c::h"),
        (
            "refused = [\"c::f\"]\nrefused-by-python = [\"c::f\"]",
            "duplicate",
        ),
        ("async-functions = [\"c::h\"]", "no export at `c::h`"),
        ("async-functions = [\"c::f\", \"c::f\"]", "duplicate"),
        (
            "refused = [\"c::f\"]\nasync-functions = [\"c::f\"]",
            "is refused",
        ),
        ("poll = [\"a\", \"a\"]", "two distinct paths"),
        ("parts = { \"c::T\" = \"usize\" }", "invalid parts"),
    ] {
        let error = check(ffi).expect_err(ffi);
        assert!(error.contains(why), "{error}");
    }
}
