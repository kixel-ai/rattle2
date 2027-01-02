use super::{library_exports, resolve_externals};
use crate::repo::Repo;
use rattle_lower::library::Library;
use std::collections::BTreeSet;
use std::path::Path;

/// The web's package of `ffi/library.toml` has what that picks of each crate, and not all that the crate's own `snek.toml` exports.
#[test]
fn a_library_exports_what_it_picks() -> Result<(), Box<dyn std::error::Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ffi");
    let exports = library_exports(&Library::read(&folder)?);
    let of = |name: &str| -> Vec<&str> {
        let all = exports.iter().map(String::as_str);
        all.filter(|it| it.split("::").next() == Some(name))
            .collect()
    };
    let crates: BTreeSet<_> = exports
        .iter()
        .filter_map(|it| it.split("::").next())
        .collect();
    assert_eq!(
        crates,
        ["moq_auth", "moq_mux_core", "moq_wire", "slab"].into()
    );
    assert_eq!(
        of("moq_wire"),
        ["moq_wire::messages::read", "moq_wire::messages::write"]
    );
    let slab = of("slab");
    assert!(slab.contains(&"slab::cache::impl-Cache::new"));
    assert!(slab.iter().all(|it| it.starts_with("slab::cache::")));
    Ok(())
}

#[test]
fn offline_resolution_refuses_uncached_external_and_allows_local_crates()
-> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let repo = Repo::at(root)?;
    let empty_cache = tempfile::tempdir()?;

    // Local crate with no external dependencies succeeds with an empty cache.
    let (resolved, externals) = resolve_externals(
        repo.manifest()?,
        empty_cache.path(),
        &["rattle/boundary".to_owned()],
        true,
    )?;
    assert!(!resolved.is_resolved());
    assert!(externals.place("external/slab_store").is_none());
    assert!(!empty_cache.path().join("git").exists());

    // Crate depending on a pinned external crate refuses without downloading.
    let err = resolve_externals(
        repo.manifest()?,
        empty_cache.path(),
        &["rattle/slab".to_owned()],
        true,
    )
    .err()
    .expect("offline resolution must fail when slab_store commit is absent");
    let text = format!("{err:#}");
    assert!(text.contains("slab_store"), "{text}");
    assert!(text.contains("run `snek fetch --sources`"), "{text}");
    assert!(
        !empty_cache.path().join("git").exists(),
        "offline resolution must not create git/ in cache"
    );
    Ok(())
}
