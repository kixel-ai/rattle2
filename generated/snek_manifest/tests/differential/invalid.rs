//! Mirror the negative controls of snek-manifest and snek::manifest. Compare
//! error identities and payloads independently of diagnostic formatting.
use super::*;
use snek::manifest::Error as E;

const ENTRY: &str = "[rs]\nexports = ['c::f', 'c::g']\n";
const ROOT: &str = r#"
targets = ["host", "wasm32"]
repository = "kixel-ai/snek"
[rattle]
commit = "3237c1496bb7566637d2bacf51c67d8c984d4e56"
[rattle.hosts.x86_64-linux]
compiler = "f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0"
stdlib = "ed0eff63bc4401008137d0b09a4d79fef21ee8188d606429ac89f46112bdb6aa"
[upstream.moq]
url = "https://github.com/moq-dev/moq"
pins = { wire = "e0c7a57fbdca1d71c3e7b57f670f848f2e3d18a5" }
"#;

fn refused(op: u8, text: &str, kind: &str, name: &str) {
    let mut expected = vec![0];
    kind.snapshot(&mut expected);
    name.snapshot(&mut expected);
    let actual = drive(op, text);
    assert_eq!(
        actual,
        expected,
        "{text}: expected {kind} {name}, got {:?}",
        String::from_utf8_lossy(&actual)
    );
}

pub(super) fn schema(op: u8, source: &str, kind: &str, name: &str, reason: &str) {
    let err = match op {
        b'r' => toml::from_str::<Root>(source).unwrap_err(),
        b'e' => toml::from_str::<Entry>(source).unwrap_err(),
        b'g' => toml::from_str::<snek::manifest::Root>(source).unwrap_err(),
        b'p' => rust_manifest::repository(source).unwrap_err(),
        _ => unreachable!(),
    };
    assert!(
        err.message().contains(reason),
        "{source}: expected {reason}, got {err}"
    );
    refused(op, source, kind, name);
}

#[test]
fn unknown_fields_and_types() {
    for (op, source, key) in [
        (b'r', "crates_dir='rattle'", "crates_dir"),
        (b'r', "mir_url='https://a'", "mir_url"),
        (b'r', "[release]\npost_bump=[]", "post_bump"),
        (b'r', "[release]\nrepository='a/b'", "repository"),
        (b'r', "[release.crates.demo]\nfeature=[]", "feature"),
        (
            b'r',
            "[release.ffi.demo]\nmaven-group='dev.moq'",
            "maven-group",
        ),
        (b'r', "[release.ffi.demo]\ngo-repo='https://a/b'", "go-repo"),
        (b'r', "[tools]\nurls='https://a'", "urls"),
        (b'p', "model_only=true", "model_only"),
        (b'p', "Hosted=true", "Hosted"),
        (b'e', "dep=[]", "dep"),
        (b'e', "is-brought=true", "is-brought"),
        (b'e', "exports=[]", "exports"),
        (b'e', "[rs]\nexport=[]\nexports=[]", "export"),
        (b'e', "[c]\nexports={}\nimport={}", "import"),
        (b'e', "[c]\npointer=['a::Handle']\nexports={}", "pointer"),
        (
            b'e',
            "[foreign]\nimage='a'\nsources=[]\naxioms='b'\nstack=1\naxiom=[]",
            "axiom",
        ),
        (b'e', "[foreign.hosted]", "hosted"),
        (
            b'e',
            "[rs]\nexports=[]\n[[rs.benches]]\npackage='a'\npair=[]",
            "pair",
        ),
    ] {
        schema(
            op,
            source,
            "unknown",
            key,
            &format!("unknown field `{key}`"),
        );
    }
    for (more, key) in [
        ("avx2_roots=[]", "avx2_roots"),
        ("stand_ins={}", "stand_ins"),
        ("test_32bit=true", "test_32bit"),
        ("zero=[]", "zero"),
        ("unknown=1", "unknown"),
        ("[ffi]\nmay_panic=true", "may_panic"),
        ("[ffi]\nrefused_by_python=[]", "refused_by_python"),
        ("[ffi]\nasync_functions=[]", "async_functions"),
        ("[c]\nexports={}\nimport={}", "import"),
    ] {
        schema(
            b'e',
            &format!("{ENTRY}{more}"),
            "unknown",
            key,
            &format!("unknown field `{key}`"),
        );
    }
    for (op, source, kind, reason) in [
        (
            b'r',
            "[tools.hosts.x86_64-linux]\nsha256=1",
            "string",
            "string",
        ),
        (b'e', "[rs]\nexports=[]\ntargets=[1]", "string", "untagged"),
        (
            b'r',
            "[release.crates.demo]\nfeatures=['default']",
            "array",
            "sequence",
        ),
        (b'r', "[release.ffi]\ndemo=true", "table", "LibraryRelease"),
        (b'e', "[rs]\nexports=[]\nzeroed='c::T'", "array", "sequence"),
        (
            b'e',
            "[rs]\nexports=[]\n[rs.types]\n'c::Op'={ name='A' }",
            "string",
            "string",
        ),
        (b'e', "[c]\nexports=[]", "table", "map"),
        (b'p', "model-only=1", "boolean", "bool"),
        (b'p', "hosted=1", "boolean", "bool"),
        (b'p', "hosted='true'", "boolean", "bool"),
        (b'p', "[hosted]", "boolean", "bool"),
    ] {
        schema(op, source, "type", kind, reason);
    }
    for (op, source, name) in [
        (b'e', "[c]\nimports={}", "exports"),
        (b'e', "[foreign]\nimage='a'\naxioms='b'\nstack=1", "sources"),
        (
            b'r',
            "[tools.hosts.x86_64-linux]\nurl='https://a'",
            "sha256",
        ),
        (b'r', "[tools.hosts.x86_64-linux]", "sha256"),
    ] {
        schema(
            op,
            source,
            "missing",
            name,
            &format!("missing field `{name}`"),
        );
    }
    schema(
        b'e',
        "[foreign]\nimage='a'\nsources=[]\naxioms='b'\nstack=-1",
        "range",
        "u32",
        "u32",
    );
    schema(
        b'e',
        "[rs]\nexports=[]\ntargets=['wasm64']",
        "variant",
        "wasm64",
        "untagged",
    );
    schema(b'e', "[rs]\nexports=[]\navx2='leaf'", "avx2", "", "avx2");
    schema(
        b'e',
        "[rs]\nexports=[]\n[[rs.benches]]\npackage='a'\npairs=[['a','b','c']]",
        "length",
        "3",
        "invalid length 3",
    );
    schema(
        b'e',
        "[rs]\nexports=[]\n[[rs.benches]]\npackage='a'\nthreads=[['a']]",
        "length",
        "1",
        "invalid length 1",
    );
    schema(b'r', "[tools]", "tools", "", "needs a `url` or `hosts`");
    schema(
        b'r',
        &format!("[tools.hosts.riscv64-linux]\nsha256='{}'", "a".repeat(64)),
        "variant",
        "riscv64-linux",
        "unknown variant `riscv64-linux`",
    );
    schema(
        b'r',
        "[tools.hosts.x86_64-linux]\nsha256='a'",
        "digest",
        "",
        "64 lowercase digits",
    );
    for (source, kind, name) in [
        (format!("target=[]\n{ROOT}"), "unknown", "target"),
        (format!("{ROOT}[rattle.stdlib]"), "unknown", "stdlib"),
        (
            format!(
                "{ROOT}[rattle.hosts.aarch64-linux]\ncompiler='{}'",
                "f".repeat(64)
            ),
            "missing",
            "stdlib",
        ),
        (
            format!("{ROOT}[upstream.a]\nurl=''\npin={{}}"),
            "unknown",
            "pin",
        ),
        (
            format!("{ROOT}[external.a]\nbranch='main'"),
            "unknown",
            "branch",
        ),
        (format!("{ROOT}[external.a]\nrev='a'"), "missing", "git"),
        (
            format!("{ROOT}[external.a]\ngit='a'\nrev='b'"),
            "missing",
            "path",
        ),
    ] {
        schema(b'r', &source, kind, name, &format!("{kind} field `{name}`"));
    }
}

#[test]
fn release_aliases_and_ffi() {
    for (sets, kind, name, reason) in [
        ("[]", "empty features", "", "at least one feature set"),
        (
            "[['x','x']]",
            "duplicate feature",
            "x",
            "duplicate feature `x`",
        ),
        (
            "[['x','y'],['y','x']]",
            "duplicate feature set",
            "",
            "duplicate feature set",
        ),
        (
            "[[],[]]",
            "duplicate feature set",
            "",
            "duplicate feature set",
        ),
    ] {
        schema(
            b'r',
            &format!("[release.crates.demo]\nfeatures={sets}"),
            kind,
            name,
            reason,
        );
    }
    for name in [
        "", "_", "nodeOp", "type", "u32", "mir", "2Op", "Node Op", "Node::Op", "r#Op", "Öp", "Opé",
        "Op-2", "Self", "Option", "Vec", "Eq", "FnMut",
    ] {
        let reserved = rust_manifest::TAKEN_TYPES.contains(&name);
        schema(
            b'e',
            &format!("{ENTRY}[rs.types]\n'c::Op'={name:?}"),
            if reserved {
                "reserved type"
            } else {
                "type name"
            },
            name,
            if reserved {
                "uses for something else"
            } else {
                "uppercase letter"
            },
        );
    }
    for path in ["Op", "", "::Op", "c::", "c::::Op"] {
        schema(
            b'e',
            &format!("{ENTRY}[rs.types]\n{path:?}='NodeOp'"),
            "type path",
            path,
            "isn't the path",
        );
    }
    schema(
        b'e',
        &format!("{ENTRY}[rs.types]\n'c::Op'='A'\n'c::Op'='B'"),
        "duplicate",
        "c::Op",
        "duplicate",
    );
    for (pairs, kind, name, reason) in [
        ("''='a'", "invalid alias", "", "invalid alias"),
        ("a='::b'", "invalid alias", "a", "invalid alias"),
        ("'a::'='b'", "invalid alias", "a::", "invalid alias"),
        ("a='b c'", "invalid alias", "a", "invalid alias"),
        ("a='a'", "invalid alias", "a", "invalid alias"),
        (
            "a='x','a::b'='y'",
            "overlapping aliases",
            "a::b",
            "overlapping aliases",
        ),
        (
            "a='x',a0='y','a::b'='z'",
            "overlapping aliases",
            "a::b",
            "overlapping aliases",
        ),
        ("a='x',b='x'", "duplicate alias", "x", "both have the alias"),
    ] {
        schema(b'e', &format!("aliases={{ {pairs} }}"), kind, name, reason);
    }
    for (ffi, kind, name, reason) in [
        (
            "refused=['c::h']",
            "no export",
            "c::h",
            "doesn't export c::h",
        ),
        (
            "refused-by-python=['c::h']",
            "no export",
            "c::h",
            "doesn't export c::h",
        ),
        (
            "refused=['c::f']\nrefused-by-python=['c::f']",
            "duplicate refusal",
            "c::f",
            "duplicate refusal",
        ),
        (
            "async-functions=['c::h']",
            "no async export",
            "c::h",
            "no export at",
        ),
        (
            "async-functions=['c::f','c::f']",
            "duplicate async",
            "c::f",
            "duplicate",
        ),
        (
            "refused=['c::f']\nasync-functions=['c::f']",
            "refused async",
            "c::f",
            "is refused",
        ),
        ("poll=['a','a']", "poll", "", "two distinct paths"),
        ("parts={'c::T'='usize'}", "parts", "c::T", "invalid parts"),
    ] {
        let text = format!("{ENTRY}[ffi]\n{ffi}");
        let err = toml::from_str::<Entry>(&text)
            .unwrap()
            .check_ffi()
            .unwrap_err();
        assert!(err.contains(reason), "{err}");
        refused(b'f', &text, kind, name);
    }
}

#[test]
fn names_patterns_and_digests() {
    for pattern in ["", "../x", "a//b", "a/**", "a/*/*", ".tmp/*", "a/?"] {
        assert!(
            rust_manifest::CratePattern::parse(pattern)
                .unwrap_err()
                .contains("invalid crate pattern")
        );
        refused(b'c', pattern, "pattern", pattern);
    }
    for name in [
        "-foo", "foo-", "foo--bar", "1foo", "Foo", "_", "arena", "std",
    ] {
        assert!(
            rust_manifest::normalize_name(name)
                .unwrap_err()
                .contains("invalid crate name")
        );
        refused(b'n', name, "bad name", name);
    }
    let hash = Digest::of(b"abc").to_string();
    for bad in [
        "",
        &hash[1..],
        &hash.to_uppercase(),
        &hash.replace('a', "g"),
    ] {
        assert!(
            bad.parse::<Digest>()
                .unwrap_err()
                .to_string()
                .contains("64 lowercase digits")
        );
        refused(b'd', bad, "digest", "");
    }
}

fn identity(error: &E) -> (&str, &str) {
    match error {
        E::BadName(name) => ("bad name", name),
        E::BadWord(word) => ("bad word", word),
        E::BadCommit(rev) => ("bad commit", rev),
        E::BadPath(_, path) => ("bad path", path),
        E::Same(name, _) => ("same", name),
        E::Cycle(chain) => ("cycle", &chain[0]),
        E::Duplicate(_, dep) => ("duplicate dep", dep),
        E::NoDep(_, dep, _) => ("no dep", dep),
        E::NoStandIn(_, name) => ("no stand-in", name),
        E::NoPin(name, _) => ("no pin", name),
        E::BadAliases(folder, why) if why.contains("no binding") => ("no binding", folder),
        E::BadAliases(_, why) if why.contains("doesn't use") => {
            ("unused alias", why.split('`').nth(1).unwrap())
        }
        E::BadOracle(folder, why) if why.contains("has no `harness`") => {
            ("missing harness", folder)
        }
        E::BadOracle(folder, why) if why.contains("needs either") => ("oracle source", folder),
        E::BadOracle(_, why) if why.contains("other sources") => {
            ("other sources", why.split_whitespace().nth(4).unwrap())
        }
        E::BadOracle(_, why) if why.contains("two commits") => {
            ("two commits", why.split_whitespace().nth(1).unwrap())
        }
        E::BadExternal(name, why) => (
            match why.as_str() {
                s if s.contains("https://") => "https",
                s if s.contains("plain URL") => "plain url",
                s if s.contains("another name") => "external name",
                s if s.contains("plain path") => "external path",
                s if s.contains("`rev`") => "rev",
                _ => panic!("{why}"),
            },
            name,
        ),
        E::Clash(name, _) => ("clash", name),
        E::Brought(name, _) => ("brought", name),
        E::HostedForeign(folder) => ("hosted foreign", folder),
        E::BadJs(folder) => ("js", folder),
        E::TranslatedModel(folder) => ("translated model", folder),
        E::ForeignRs(folder) => ("foreign rs", folder),
        E::OtherThanC(_, other) => ("other than c", other),
        E::BadAvx2(folder, _) => ("avx2-roots", folder),
        E::BadDriver(folder) => ("driver", folder),
        E::Coverage(folder, why) => (
            match *why {
                "needs nonempty [rs] exports" => "rs exports",
                "needs nonempty [c] exports" => "c exports",
                "needs nonempty [rs] targets" => "rs targets",
                "has external targets with test-32bit or wrappers" => "external targets",
                "has a blank no-interp-reason" => "no-interp-reason",
                _ => panic!("{why}"),
            },
            folder,
        ),
        e => panic!("unclassified Rust refusal: {e}"),
    }
}

fn invalid(root: &str, entries: &[(&str, &str)]) {
    let err = manifest(root, entries).unwrap_err();
    let (kind, name) = identity(&err);
    refused(b'g', &request(root, entries), kind, name);
}

fn foreign(image: &str, source: &str) -> String {
    format!("[foreign]\nimage='{image}'\nsources=['{source}']\naxioms='a.axioms'\nstack=1")
}

#[test]
fn cross_field_rules_and_closure() {
    let rs = "[rs]\nexports=['p::f']";
    let js = "[js]\nexports={'b::f'='f'}\ncalls='b::calls'";
    let image = foreign("image.sh", "x");
    for extra in ["[rs]\nexports=[]", "[c]\nexports={}", &image] {
        invalid(ROOT, &[("a", &format!("{js}\n{extra}"))]);
    }
    for text in [
        "[js]",
        "[rs]\nexports=[]\n[js]\ncalls='a::calls'",
        "[rs]\nexports=['p::f']\nstand-ins={a='x'}",
        "aliases={'a::m'='a::n'}",
        "model-only=true\n[rs]\nexports=[]",
        "model-only=true\n[c]\nexports={}",
        &foreign("image.sh", "../x"),
        &foreign("/image.sh", "x"),
        &format!("hosted=true\n{image}"),
        &format!("{image}\n{rs}"),
        &format!("[c]\nexports={{}}\n{rs}"),
        &format!("[c]\nexports={{}}\n{image}"),
        "[c]\nexports={}\nsources=['../b.c']",
        "[rs]\nexports=[]",
        "[c]\nexports={}",
        "[rs]\nexports=['a::f']\ntargets=[]",
        "[rs]\nexports=['a::f']\nno-interp-reason=' '",
        "[c]\nexports={'a::f'='f'}\nno-interp-reason=''",
        "[rs]\nexports=['a::f']\ntargets='external'\ntest-32bit=true",
        "[rs]\nexports=['p::f']\navx2-roots=['other::f']",
        "program-deps=['b']",
        "deps=['b']",
    ] {
        invalid(ROOT, &[("a", text)]);
    }
    for name in ["std", "arena", "a/A", "9a"] {
        invalid(ROOT, &[(name, "")]);
    }
    invalid(ROOT, &[("a/x", ""), ("b/x", "")]);
    invalid(
        ROOT,
        &[("a", rs), ("b", "[rs]\npackage='a'\nexports=['p::f']")],
    );
    invalid(ROOT, &[("a", "deps=['b']"), ("b", "deps=['a']")]);
    invalid(
        ROOT,
        &[
            ("a", "deps=['b']"),
            ("b", "deps=['c']"),
            ("c", "deps=['b']"),
        ],
    );
    invalid(
        ROOT,
        &[
            ("a", "aliases={'b::m'='a::m'}\n[rs]\nexports=['p::f']"),
            ("b", ""),
        ],
    );
    invalid(ROOT, &[("a", "program-deps=['b']"), ("b", "deps=['a']")]);
    invalid(ROOT, &[("clock", ""), ("kio", "deps=['clok']")]);
    for duplicate in ["deps=['b']\nprogram-deps=['b']", "program-deps=['b','b']"] {
        invalid(ROOT, &[("a", duplicate), ("b", "")]);
    }
    for (from, to) in [
        ("kixel-ai/snek", "--repo"),
        ("e0c7a57", "main"),
        ("3237c1496", "3237C1496"),
    ] {
        invalid(&ROOT.replace(from, to), &[]);
    }
    let facade = "[ffi]\nexports=['a::queue']\n[c]\ndrivers=['rattle/a/Cargo.toml']\nexports={}\nimports={'raw::new'='new_driver'}";
    for (from, to) in [
        ("rattle/a", "../a"),
        ("'rattle/a/Cargo.toml'", ""),
        ("'raw::new'='new_driver'", ""),
        ("exports={}", "exports={'a::queue'='queue'}"),
    ] {
        invalid(ROOT, &[("a", &facade.replace(from, to))]);
    }
    graph(
        ROOT,
        &[
            ("base", ""),
            ("record", "deps=['base']"),
            (
                "dual",
                "deps=['base']\nprogram-deps=['record']\n[rs]\nexports=['p::f']\nstand-ins={record='ours::record'}",
            ),
            ("consumer", "deps=['dual']"),
        ],
    );
}

#[test]
fn oracle_sources() {
    let harness = "[oracle]\nharness='parity/wire'\n";
    let blob = "a71be9dcf92195d5e6827307baab28de00327224";
    let file = format!("[oracle.files.'moq.wire']\n'src/a.rs'='{blob}'");
    for text in [
        "[oracle]\nanswers='moq.txt'",
        harness,
        &format!("{harness}checkout='moq.wire'\nported=['moq.wire']"),
        &format!("{harness}checkout='moq.no'"),
        &file.replace("src/a.rs", "../a.rs"),
        &file.replace(blob, "main"),
        "[oracle]\nharness='/etc'\ncheckout='moq.wire'",
    ] {
        invalid(ROOT, &[("a", text)]);
    }
    let some = format!("{harness}ported=['moq.wire']\n{file}");
    invalid(
        ROOT,
        &[
            ("a", &format!("{harness}checkout='moq.wire'")),
            ("b", &some),
        ],
    );
    invalid(
        ROOT,
        &[
            ("a", &file),
            ("b", &some.replace(blob, &blob.replace('a', "b"))),
        ],
    );
}

const REV: &str = "17f1035e79815a7bc54e1acd9493c00362af6ce7";

fn pin(name: &str, git: &str, rev: &str, path: &str) -> String {
    format!("{ROOT}[external.{name}]\ngit=\"{git}\"\nrev=\"{rev}\"\npath=\"{path}\"\n")
}

#[test]
fn external_pins() {
    let git = "https://github.com/moq-dev/kodecs";
    let path = "rattle/rbsp";
    for rev in [
        "main",
        "refs/heads/main",
        "v1.0",
        &REV[..12],
        &REV.to_uppercase(),
    ] {
        invalid(&pin("rbsp", git, rev, path), &[]);
    }
    for bad in [
        "../rbsp",
        "rattle/../rbsp",
        "/rattle/rbsp",
        "rattle/rbsp/",
        "rattle/a\\nb/rbsp",
        "rattle/other",
    ] {
        invalid(&pin("rbsp", git, REV, bad), &[]);
    }
    for bad in [
        "git@github.com:a/b",
        "http://a.b/c",
        "file:///tmp/a",
        "ext::sh -c id",
        "https://a:b@c.d/e",
        "https://-a/b",
    ] {
        invalid(&pin("rbsp", bad, REV, path), &[]);
    }
    for name in ["std", "arena"] {
        invalid(&pin(name, git, REV, &format!("rattle/{name}")), &[]);
    }
    let root = pin("rbsp", git, REV, path);
    invalid(&root, &[("x/rbsp", "")]);
    graph(
        &root,
        &[("a", "program-deps=['rbsp']"), ("b", "deps=['rbsp']")],
    );
}

#[test]
fn historical_and_current() {
    let source = "crates-dir=1";
    assert!(
        rust_manifest::adapt_crates(&mut source.parse().unwrap())
            .unwrap_err()
            .contains("isn't a string")
    );
    refused(b'h', source, "type", "string");
    for key in ["", "crates-dir = '.'", "crates_dir = 'other'"] {
        let source = format!("{key}\nskipped = ['old']");
        let mut table = source.parse().unwrap();
        rust_manifest::adapt_crates(&mut table).unwrap();
        let expected: Root = table.try_into().unwrap();
        compare(&drive(b'h', &source), &expected.expected(), key);
    }
    for (other, kind) in [
        ("crates = ['x/*']", "mixed crates"),
        ("crates_dir = 'x'", "both legacy"),
    ] {
        let text = format!("crates-dir='x'\n{other}");
        assert!(
            rust_manifest::adapt_crates(&mut text.parse().unwrap())
                .unwrap_err()
                .contains("both")
        );
        refused(b'h', &text, kind, "");
    }
    for name in ["wire", "moq", "moq.", "kodecs.wire", "moq.wir"] {
        use snek::manifest::RootExt;
        let root: snek::manifest::Root = toml::from_str(ROOT).unwrap();
        let err = root.pin(name).unwrap_err();
        let (kind, key) = identity(&err);
        refused(b'i', &format!("{ROOT}\0{name}"), kind, key);
    }
    assert_eq!(
        snek::manifest::check_chain("a", &[]),
        Err(E::Empty("a".into()))
    );
    refused(b'l', "a", "empty", "a");
    for source in [
        "",
        "model-only = true",
        "hosted = true",
        "aliases = { a='b' }",
        "[release.crates.demo]\nfeatures=[['two','one'],[]]",
    ] {
        compare(
            &drive(b'p', source),
            &rust_manifest::repository(source).unwrap().expected(),
            source,
        );
    }
}

#[test]
fn alias_composition() {
    let entry = |text: &str| toml::from_str::<Entry>(text).unwrap().aliases;
    let one = "aliases={a='x'}";
    for (more, kind, key, why) in [
        ("aliases={a='y'}", "conflicting aliases", "a", "conflicting"),
        (
            "aliases={'a::b'='y'}",
            "overlapping aliases",
            "a::b",
            "overlapping",
        ),
        (
            "aliases={b='x'}",
            "duplicate alias",
            "x",
            "both have the alias",
        ),
    ] {
        assert!(entry(one).join(entry(more)).unwrap_err().contains(why));
        refused(b'a', &format!("{one}\0{more}\0a"), kind, key);
    }
    let one = "aliases={'a::b'='c::d'}";
    let other = "aliases={'c::d'='e'}";
    for name in [
        "a::b::impl-T::new",
        "Option<a::b::T>",
        "Result<a::b::T, c::d::T>",
        "(a::b, a::b::é)",
        "a::bc::T",
        "aa::b::T",
        "x::a::b::T",
    ] {
        let expected = entry(one).join(entry(other)).unwrap().apply(name);
        compare(
            &drive(b'a', &format!("{one}\0{other}\0{name}")),
            &expected.expected(),
            name,
        );
    }
}

#[test]
fn resolved_external_dependencies() {
    let root = pin("rbsp", "https://a.b/c", REV, "rattle/rbsp");
    let entries = [
        ("a", "deps=['rbsp']"),
        (
            "b",
            "deps=['rbsp']\n[rs]\nexports=['p::f']\nstand-ins={bits='x'}",
        ),
    ];
    let pins =
        format!("{root}[external.bits]\ngit='https://a.b/c'\nrev='{REV}'\npath='rattle/bits'");
    for (bits, rbsp) in [
        ("", "deps=['bits']"),
        ("", ""),
        ("deps=['rbsp']", "deps=['bits']"),
    ] {
        resolve(&root, &entries, &pins, &[bits, rbsp], None);
    }
    resolve(
        &root,
        &entries,
        &pins,
        &["model-only=true", "deps=['bits']"],
        None,
    );
}

fn resolve(
    root: &str,
    entries: &[(&str, &str)],
    pins: &str,
    sources: &[&str],
    roots: Option<&[&str]>,
) {
    resolve_bundled(root, entries, pins, sources, &[], roots);
}

fn resolve_bundled(
    root: &str,
    entries: &[(&str, &str)],
    pins: &str,
    sources: &[&str],
    brought: &[(&str, &str)],
    roots: Option<&[&str]>,
) {
    use snek::manifest::Outside;
    let parsed: Root = toml::from_str(pins).unwrap();
    assert_eq!(parsed.external.len(), sources.len());
    let outside = parsed
        .external
        .into_iter()
        .zip(sources)
        .map(|((name, from), source)| {
            let entry: Entry = toml::from_str(source).unwrap();
            (
                name,
                Outside {
                    from,
                    deps: entry.deps,
                    is_model_only: entry.model_only,
                    files: Default::default(),
                },
            )
        })
        .collect();
    let selection = roots.map_or_else(|| "*".to_owned(), |names| names.join(","));
    let roots = roots.map(|names| names.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let bundled = brought
        .iter()
        .map(|&(folder, source)| {
            let entry = Entry {
                is_brought: true,
                ..toml::from_str(source).unwrap()
            };
            (folder.to_string(), entry)
        })
        .collect();
    let resolved = manifest(root, entries)
        .unwrap()
        .resolve(outside, bundled, roots.as_deref());
    let mut input = format!("{root}\0{selection}\0{pins}");
    for text in sources {
        input.push('\0');
        input.push_str(text);
    }
    let input = request(&format!("{}\0", request(&input, brought)), entries);
    match resolved {
        Ok(m) => compare_graph(&m, &drive(b'x', &input), true),
        Err(e) => {
            let (kind, name) = identity(&e);
            refused(b'x', &input, kind, name);
        }
    }
}

#[test]
fn partial_resolution_keeps_only_selected_program_edges() {
    let pins = pin("rbsp", "https://a.b/c", REV, "rattle/rbsp");
    let root =
        format!("{pins}[external.bits]\ngit='https://a.b/c'\nrev='{REV}'\npath='rattle/bits'");
    let entries = [
        ("app", "deps=['lib']\nprogram-deps=['helper']"),
        ("helper", "model-only=true"),
        ("lib", "deps=['rbsp']\nprogram-deps=['bits']"),
        ("other", "deps=['bits']"),
    ];

    resolve(&root, &entries, ROOT, &[], Some(&[]));
    // A declared pin need not have been fetched if nothing uses it.
    resolve(&root, &[("app", "deps=['rbsp']")], &pins, &[""], None);
    resolve(&root, &[("app", "")], &pins, &["deps=['rbsp']"], None);
    // The selected program uses lib as a library, leaving bits out of its closure.
    resolve(&root, &entries, &pins, &["model-only=true"], Some(&["app"]));
    resolve(&root, &entries, &root, &["", ""], Some(&["lib"]));
    resolve(&root, &entries, &root, &["", ""], Some(&["app", "other"]));
    resolve(&root, &entries, &pins, &["deps=['absent']"], Some(&["app"]));
    // Rust's fetching layer requires every pin in the selected declared chains.
    // Manifest::resolve alone assumes this precondition and would keep placeholders.
    let m = manifest(&root, &entries).unwrap();
    for (selected, user) in [("lib", "lib"), ("app,other", "other")] {
        let needs = m.declared(user).unwrap();
        let missing = needs.iter().find(|dep| *dep == "external/bits").unwrap();
        let input = request(&format!("{root}\0{selected}\0{pins}\0\0"), &entries);
        refused(b'x', &input, "no dep", missing);
    }
    // Resolved stand-ins on other programs are irrelevant to an isolated lookup.
    resolve(
        &root,
        &[
            ("app", "deps=['rbsp']"),
            (
                "other",
                "deps=['rbsp']\n[rs]\nexports=['p::f']\nstand-ins={bits='x'}",
            ),
        ],
        &pins,
        &[""],
        Some(&["app"]),
    );
}

#[test]
fn external_can_use_bundled_libraries() {
    let root = pin("rbsp", "https://a.b/c", REV, "rattle/rbsp");
    let entries = [("rattle/p", "deps=['rbsp']")];
    let sources = ["deps=['record']\nmodel-only=true"];
    let record = [(
        "rattle/record",
        include_str!("../../../../rattle/record/snek.toml"),
    )];
    for roots in [None, Some(["rattle/p"].as_slice())] {
        resolve_bundled(&root, &entries, &root, &sources, &record, roots);
        resolve_bundled(
            &root,
            &entries,
            &root,
            &sources,
            &[
                ("rattle/record", "deps=['helper']"),
                ("rattle/helper", ""),
                ("rattle/unrelated", ""),
            ],
            roots,
        );
    }
    // A repository's record and a bundled record cannot both be visible.
    resolve_bundled(
        &root,
        &[entries[0], ("mine/record", "")],
        &root,
        &sources,
        &record,
        None,
    );
    // A name supplied by both the pin's repository and the bundle has a
    // different refusal from an ordinary clash with a local entry.
    let pins =
        format!("{root}[external.record]\ngit='https://a.b/c'\nrev='{REV}'\npath='rattle/record'");
    resolve_bundled(&root, &entries, &pins, &[sources[0], ""], &record, None);
    resolve(
        &root,
        &[entries[0], ("mine/record", "")],
        &pins,
        &[sources[0], ""],
        None,
    );
}
