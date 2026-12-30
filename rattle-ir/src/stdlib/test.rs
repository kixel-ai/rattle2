use super::*;

fn ours() -> &'static str {
    include_str!("../../../rattle/steps.py")
}

/// The hash of our script with this edit, which has to be one.
fn edited(from: &str, to: &str) -> String {
    let text = ours().replacen(from, to, 1);
    assert_ne!(text, ours(), "{from}");
    of(&text, &LIBRARY).unwrap()
}

#[test]
fn it_has_what_makes_the_library_and_none_of_our_tools() {
    let used = used(ours()).unwrap();
    // All that Python's own parser finds below `make_stdlib`.
    for name in [
        "CALL_TABLE",
        "Crate",
        "Path",
        "RATTLE",
        "STDLIB",
        "THREADS",
        "TUNING",
        "add_library",
        "antt_files",
        "check_logic",
        "copy_licenses",
        "dataclass",
        "each",
        "field",
        "libraries",
        "logic_words",
        "make_stdlib",
        "names",
        "os",
        "proof",
        "prove",
        "rattle",
        "re",
        "shutil",
        "specs",
        "standard_library",
        "subprocess",
        "sys",
        "time",
    ] {
        assert!(used.contains_key(name), "{name}");
    }
    for name in [
        "key_of",
        "main",
        "make_on_compiler",
        "make_random_program",
        "once",
        "run",
    ] {
        assert!(!used.contains_key(name), "{name}");
    }
    assert!(used["Crate"].starts_with("@dataclass(eq=False)\nclass Crate:\n"));
    assert!(used["rattle"].ends_with("flush=True)\n\n\n"));
}

#[test]
fn what_is_proven_changes_it_and_a_tool_does_not() {
    let before = digest(ours()).unwrap();
    assert_eq!(
        edited(
            "\"\"\"steps.py stdlib |",
            "\"\"\"steps.py stdlib | format |"
        ),
        before
    );
    let tool = "case [\"mirtext\" | \"interpret\" as name]";
    let more = "case [\"mirtext\" | \"interpret\" | \"format\" as name]";
    assert_eq!(edited(tool, more), before);
    let program = "def make_random_program():";
    let more =
        format!("def make_format():\n    rattle(\"build\", PROOFS / \"format\")\n\n\n{program}");
    assert_eq!(edited(program, &more), before);

    assert_eq!(
        edited("# The environment and the threads", "# The run"),
        before
    );

    let global = "    add(\"global\", \"core\")\n";
    let arena = format!("{global}    add(\"arena\", \"core\", depth=1)\n");
    let hashes = [
        before.clone(),
        edited(global, &arena),
        edited(
            "add(\"heap\", \"core access os\", depth=4",
            "add(\"heap\", \"core access os\", depth=5",
        ),
        edited("\"mem-unproved\", ", ""),
        edited(
            "\"antt:reals\": \"antt/lib/reals\"",
            "\"antt:reals\": \"antt/lib\"",
        ),
        edited("\"--sliced\", crate.root", "crate.root"),
        edited("@dataclass(eq=False)", "@dataclass"),
    ];
    assert_eq!(hashes.iter().collect::<BTreeSet<_>>().len(), hashes.len());

    // What a proof finds of the library is in the plan of its steps too.
    let mut library = LIBRARY.to_vec();
    library.push(("arena", &["core"]));
    assert_ne!(of(ours(), &library).unwrap(), before);
    let mut library = LIBRARY.to_vec();
    library[1].1 = &[];
    assert_ne!(of(ours(), &library).unwrap(), before);
}

#[test]
fn only_a_docstring_names_nothing() {
    let text = |doc: &str| format!("def f(a):\n    {doc}\n    g(a)\n");
    let names = |doc: &str| {
        let text = undocumented(&text(doc));
        words(&text).any(|it| it == "h")
    };
    assert!(!names("\"\"\"As h does.\"\"\""));
    assert!(!names("\"\"\"As\n    h does.\"\"\""));
    assert!(names("x = \"\"\"As h does.\"\"\""));
    assert!(names("f\"\"\"{h(a)}\"\"\""));
    assert!(names("\"\"\"As g.\"\"\"\n    h(a)"));
    assert!(names("a.g(h)") && !names("a.h()"));
}

#[test]
fn a_script_that_it_cannot_follow_is_refused() {
    for (from, to) in [
        // Nothing that it doesn't see may be part of a bundle.
        (
            "            make_stdlib(pool)\n",
            "            make_stdlib(pool)\n            more(pool)\n",
        ),
        (
            "            make_stdlib(pool)\n",
            "            make_all(pool)\n",
        ),
        ("def make_stdlib(", "def make_library("),
        // Which of the two is it?
        ("def specs(", "def names(crate):\n    pass\n\n\ndef specs("),
        (
            "@dataclass(eq=False)\n",
            "@dataclass(eq=False)\n\"\"\"Why.\"\"\"\n",
        ),
    ] {
        let text = ours().replacen(from, to, 1);
        assert_ne!(text, ours(), "{from}");
        assert!(of(&text, &LIBRARY).is_err(), "{to}");
    }
}
