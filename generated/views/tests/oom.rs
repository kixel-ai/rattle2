//! Exercise the same views as the interpreter replay, including partial deep copies.

#[path = "../../oom.rs"]
mod oom;

use views::{NameRef, Store};

#[test]
fn fallible_view_copies() {
    for text in ["", "x", &"é".repeat(4096)] {
        let copy = oom::sweep(
            || NameRef::Text(text).try_to_owned(),
            usize::from(!text.is_empty()),
        );
        assert_eq!(copy, NameRef::Text(text).to_owned());
    }

    // Both outcomes, optional tuple strings and nested views, including Name::Parts
    // (a Vec<String> with an empty string) and a long prefix of owned Item names.
    for (seed, len) in [(0, 0), (1, 1), (7, 1), (11, 0), (8, 32)] {
        let mut store = Store::new();
        store.push(seed);
        for _ in 0..len {
            store.push(9);
        }
        let entry = store.entry(0).unwrap();
        assert_eq!(entry.items().len(), len);
        let copy = oom::sweep(|| entry.try_to_owned(), len + 1);
        assert_eq!(copy, entry.to_owned());
    }
}
