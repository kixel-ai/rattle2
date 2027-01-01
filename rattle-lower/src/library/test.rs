use super::*;

#[test]
fn a_facade_keeps_rust_settings_and_checks_its_exports() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("snek.toml");
    let text = "[rs]\nexports = ['c::other']\nno-boundary-alloc = true\n[rs.types]\n'c::A' = 'New'\n[c]\nexports = {}\n[ffi]\nexports = ['c::f']";
    std::fs::write(&path, text).unwrap();
    let (rs, drivers) = config::read_for(folder.path(), true).unwrap();
    assert!(drivers.is_some());
    let rs = rs.unwrap();
    assert_eq!(rs.exports, ["c::f"]);
    assert!(rs.no_boundary_alloc);
    assert_eq!(rs.types["c::A"], "New");
    std::fs::write(path, format!("{text}\nrefused = ['c::missing']")).unwrap();
    assert!(
        config::read_for(folder.path(), true)
            .unwrap_err()
            .contains("c::missing")
    );
}

#[test]
fn overlapping_selections_of_an_unlisted_export_add_it_once() {
    let listed = Listed {
        of: "a".into(),
        module: None,
        exports: Some(vec!["b::*".into(), "b::f".into()]),
    };
    let config = Config {
        exports: vec!["b::f".into()],
        ..Default::default()
    };
    let found = modules("lib", &[listed], &[Some(config)]).unwrap();
    assert_eq!(found[0].module.exports, ["b::f"]);
}

#[test]
fn an_empty_crate_never_hides_the_repository() {
    let root = tempfile::tempdir().unwrap();
    let child = root.path().join("rattle/group/empty");
    std::fs::create_dir_all(&child).unwrap();
    std::fs::write(child.join("snek.toml"), "").unwrap();
    std::fs::write(root.path().join("snek.toml"), "[upstream]").unwrap();
    assert_eq!(config::root(&child).unwrap(), root.path());
}

#[test]
fn a_release_table_in_a_crate_cannot_shadow_the_models() {
    let root = tempfile::tempdir().unwrap();
    let child = root.path().join("rattle/c");
    std::fs::create_dir_all(&child).unwrap();
    std::fs::write(root.path().join("snek.toml"), "targets = ['host']").unwrap();
    std::fs::write(child.join("snek.toml"), "[release]").unwrap();
    assert!(
        config::model_only(&child)
            .unwrap_err()
            .contains("only the repository's root")
    );
}
