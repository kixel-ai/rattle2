use super::*;
use crate::strip::test::Folder;

/// Checks that a step makes `after` of `before`, and that nothing is left to do then.
#[track_caller]
fn check(name: &str, before: &str, after: &str) {
    let folder = Folder::new(name, &[("src/lib.rt", before)]);
    run(folder.path()).unwrap();
    assert_eq!(folder.all("src")[0].1, after);
    assert_eq!(run(folder.path()).unwrap().changes, 0);
}

#[test]
fn a_type_that_can_be_dropped_says_so() {
    check(
        "drops",
        "/// A.\npub struct A;\n#[derive(Clone, PartialEq)]\nenum B {\n    C,\n}\n",
        "/// A.\n#[derive(Drop)]\npub struct A;\n#[derive(Clone, Drop, PartialEq)]\nenum B {\n    C,\n}\n",
    );
    // A generic `Copy` type is `Copy` only where its parameters are.
    check(
        "generic-copy",
        "#[derive(Clone, Copy)]\nstruct A;\n#[derive(Clone, Copy)]\nstruct B<T>(T);\n",
        "#[derive(Clone, Copy)]\nstruct A;\n#[derive(Clone, Copy, Drop)]\nstruct B<T>(T);\n",
    );
}

#[test]
fn a_type_with_an_impl_stays() {
    let text = "struct A;\nimpl Drop for A {\n    fn drop(&mut self) {}\n}\n";
    check("drop-impl", text, text);
}
