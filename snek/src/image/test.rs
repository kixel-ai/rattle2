use super::*;
use std::time::SystemTime;
use tempfile::TempDir;

/// Runs this script in a checkout with one source, beside one file that Rattle wrote.
fn linked(script: &str) -> Result<String> {
    let folder = TempDir::new()?;
    let repo = Repo {
        root: folder.path().join("checkout"),
    };
    fs::create_dir(&repo.root)?;
    fs::write(repo.root.join("code.c"), "code ")?;
    fs::write(repo.root.join("image.sh"), script)?;
    let store = Store::open(&folder.path().join("cache"), SystemTime::now())?;
    let mut inputs = Outputs::new();
    for (path, text) in [
        ("code.c", "code "),
        ("image.sh", script),
        ("/proofs/imports.o", "imports"),
    ] {
        inputs.insert(path.to_owned(), store.add_bytes(text.as_bytes())?);
    }
    let (digest, text) = link("p", "image.sh", &inputs, &repo, &store)?;
    assert_eq!(text, "said\n");
    Ok(fs::read_to_string(store.file(digest)?)?)
}

const LINK: &str = "set -e; cat code.c .tmp/proofs/p.foreign/imports.o >\"$1\"; echo said\n";

#[test]
fn a_script_links_the_sources_with_what_rattle_wrote() {
    assert_eq!(linked(LINK).unwrap(), "code imports");
}

#[test]
fn an_image_of_other_files_than_its_key_has_is_refused() {
    for (more, why) in [
        ("echo more >>code.c", "changed while the image was linked"),
        ("rm code.c", "changed while the image was linked"),
        (
            "echo more >>.tmp/proofs/p.foreign/imports.o",
            "changed while the image was linked",
        ),
        ("echo >>image.sh", "changed while the image was linked"),
        ("exit 3", "ended with exit status: 3:\nsaid"),
        (": >\"$1\"", "wrote no image"),
        ("rm \"$1\"", "deleted the image"),
    ] {
        let refused = linked(&format!("{LINK}{more}\n")).unwrap_err().to_string();
        assert!(refused.contains(why), "{more}: {refused}");
    }
}
