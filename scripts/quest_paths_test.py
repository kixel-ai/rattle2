"""Tests quest_paths.py: its patterns, and this checkout with one dependency or path more or less each."""

import random
import re
import subprocess
import tempfile
import tomllib
import unittest
from functools import cache
from pathlib import Path

if __package__:
    from . import quest_paths
    from .quest_paths import Checkout, Refused, covers, files_of, generate, least
else:
    import quest_paths
    from quest_paths import Checkout, Refused, covers, files_of, generate, least

ROOT = Path(__file__).resolve().parent.parent


@cache
def listed(*command):
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=True).stdout


@cache
def text_of(path):
    return ROOT.joinpath(path).read_text()


class Edited(Checkout):
    """This checkout with other text in some files, which its graphs are then of."""

    def __init__(self, edits):
        self.edits = edits
        extra = tomllib.loads(edits.get(quest_paths.EXTRA) or ROOT.joinpath(quest_paths.EXTRA).read_text())
        super().__init__(ROOT, extra.pop("quoted"), extra.pop("forwards"))
        self.extra = extra

    def output(self, *command):
        text = listed(*command)
        for old, new in self.edits.get("cargo metadata", {}).items() if command[0] == "cargo" else ():
            assert old in text, old
            text = text.replace(old, new)
        return text

    def read(self, path):
        return self.edits.get(path) or text_of(path)

    def lists(self):
        text = generate(self, self.read("quest.toml"), self.extra)
        tasks = tomllib.loads(text)
        found = {name: set(it.get("paths", [])) | set(it.get("inputs", [])) for name, it in tasks["tests"].items()}
        return text, found | {name: set(it.get("inputs", [])) for name, it in tasks["setup"].items()}


def edit(path, old, new):
    text = ROOT.joinpath(path).read_text()
    assert old in text, f"{path} has no {old}"
    return {path: text.replace(old, new, 1)}


class Patterns(unittest.TestCase):
    def test_crate_glob_ends_do_not_overlap(self):
        for leaf, wanted in [("foo", False), ("foofoo", True), ("foo-bar-foo", True)]:
            self.assertEqual(Checkout.crate_pattern_matches(f"rattle/{leaf}", "rattle/foo*foo"), wanted)

    def test_crate_globs_skip_hidden_and_build_folders(self):
        for leaf in [".fixtures", "target", ""]:
            self.assertFalse(Checkout.crate_pattern_matches(f"rattle/{leaf}", "rattle/*"))
        self.assertTrue(Checkout.crate_pattern_matches("rattle/targets", "rattle/*"))

    def test_what_one_covers(self):
        for wide, narrow, wanted in [
            ("a/**", "a/b/c", True),
            ("a/**", "a/**/c", True),
            ("a/**", "a/*", True),
            ("a/**", "a", False),
            ("a/*", "a/b/c", False),
            ("a/*", "a/**", False),
            ("**/*.rs", "a/b.rs", True),
            ("**/*.rs", "b.rs", True),
            ("**/*.rs", "a/**/*.rs", True),
            ("**/*.rs", "a/**", False),
            ("a/**/b", "a/b", True),
            ("a/*/b", "a/**/b", False),
            ("Cargo.*", "Cargo.lock", True),
        ]:
            self.assertEqual(covers(wide, narrow), wanted, f"{wide} {narrow}")

    def test_what_one_covers_has_no_other_file(self):
        """Whatever `covers` leaves out of a list, the pattern that it is left out for matches."""
        some = random.Random(1)
        parts = ["a", "b", "*", "**", "a*", "?"]
        paths = ["/".join(some.choices(["a", "b", "ab"], k=some.randint(1, 5))) for _ in range(300)]
        covered = 0
        for _ in range(20000):
            wide, narrow = ("/".join(some.choices(parts, k=some.randint(1, 4))) for _ in range(2))
            if covers(wide, narrow):
                covered += 1
                for it in paths:
                    if files_of(narrow).fullmatch(it):
                        self.assertTrue(files_of(wide).fullmatch(it), f"{wide} {narrow} {it}")
        self.assertGreater(covered, 1000)

    def test_least(self):
        self.assertEqual(least(["b/**", "b/c", "a", "d/e"], ["d/**"]), ["a", "b/**"])


class Lists(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.now = Edited({}).lists()

    def changed(self, edits):
        """What an edit adds to each list, and takes from it."""
        (_, before), (_, after) = self.now, Edited(edits).lists()
        gone = {name: it for name in before if (it := before[name] - after.get(name, set()))}
        return {name: it for name in after if (it := after[name] - before.get(name, set()))}, gone

    def refuses(self, edits, wanted):
        with self.assertRaisesRegex(Refused, re.escape(wanted)):
            Edited(edits).lists()

    def test_the_lists_are_written(self):
        text, _ = self.now
        self.assertEqual(text, ROOT.joinpath("quest.toml").read_text())

    def test_writing_again_changes_nothing(self):
        text, _ = self.now
        self.assertEqual(Edited({"quest.toml": text}).lists()[0], text)

    def test_a_list_that_lacks_any_of_its_paths_is_refused(self):
        """Each path of each list that is ours, not only one."""
        text, _ = self.now
        lines, count = text.splitlines(keepends=True), 0
        of = Edited({})
        is_ours = False
        for i, line in enumerate(lines):
            if head := re.match(r"\[(setup|tests)\.([\w-]+)\]", line):
                is_ours = head[2] in ("clippy", "snek-ffi-c", "mir2llvm", "ffi-tools")
            if is_ours and re.fullmatch(r'  "[^"]+",\n', line):
                count += 1
                if count % 25 == 0:
                    without = "".join(lines[:i] + lines[i + 1 :])
                    self.assertNotEqual(without, text)
                    extra = tomllib.loads(ROOT.joinpath(quest_paths.EXTRA).read_text())
                    del extra["quoted"], extra["forwards"]
                    self.assertEqual(generate(of, without, extra), text)
        self.assertGreater(count, 100)

    def test_setup_scope(self):
        text, paths = self.now
        tasks = tomllib.loads(text)
        steps = tasks["setup"] | tasks["tests"]

        def inherits(name, step):
            return name == step or any(inherits(it, step) for it in steps[name].get("after", []))

        def reads(name, file):
            return any(inherits(name, it) and any(covers(p, file) for p in patterns) for it, patterns in paths.items())

        for name, task in tasks["tests"].items():
            consumes = "SNEK_FFI_REPLAY=" in task["run"] or "SNEK_FFI_BIND=" in task["run"]
            self.assertEqual(inherits(name, "ffi-examples"), consumes, name)
        for file in ("snek-ffi/examples/bind.rs", "snek-ffi/examples/replay/main.rs", "snek-ffi/replay/by_language.rs"):
            for name in ("ffi-examples", "clippy", "snek-ffi-python", "snek-ffi-c"):
                self.assertTrue(reads(name, file), (name, file))
            for name in ("mir", "prove", "runner-regressions", "prove-end-to-end", "tools", "mir2llvm-tv", "crates",
                         "snek-ffi-javascript", "ffi", "ffi-release-reproduce", "snek-ffi-fuzz"):
                self.assertFalse(reads(name, file), (name, file))
        self.assertTrue(reads("snek-ffi-fuzz", "snek-ffi/examples/replay/c.rs"))
        for name in ("mir", "prove", "uploaded", "runner-regressions", "docs-status", "fmt", "mir2llvm-tv"):
            for file in ("mir2rs/src/lib.rs", "snek-release/src/lib.rs"):
                self.assertFalse(reads(name, file), (name, file))
                self.assertTrue(reads("crates", file))
            for file in ("snek-ffi/src/lib.rs", "snek-ffi/include/snek/std.h", "snek-ffi/include/snek/std.hpp"):
                self.assertTrue(reads(name, file), (name, file))

    def test_clippy_workspace(self):
        text, _ = self.now
        lint = tomllib.loads(text)["tests"]["clippy"]
        self.assertEqual(lint["workspace"], "cargo")
        self.assertIn("**/*clippy.toml", lint["inputs"])
        # Quest treats paths in other packages as belonging to their owners, even for a Rust include.
        self.assertIn("mir2llvm-fuzz/src/rng.rs", lint["inputs"])
        source = "snek-ffi-fuzz/src/main.rs"
        extra = '\nconst IT: &str = include_str!("../../snek-release/src/lib.rs");\n'
        changed, _ = Edited({source: text_of(source) + extra}).lists()
        self.assertIn("snek-release/src/lib.rs", tomllib.loads(changed)["tests"]["clippy"]["inputs"])
        for wrong in ("--workspace", "-p snek", "$QUEST_CARGO_PACKAGES -p snek"):
            self.refuses(edit("quest.toml", "$QUEST_CARGO_PACKAGES", wrong), "unsupported workspace")
        self.refuses(edit("quest.toml", '[tests.tools]', '[tests.tools]\nworkspace = "cargo"'), "unsupported workspace")
        self.refuses(edit("quest.toml", 'workspace = "cargo"', 'workspace = "cargo"\nexclude_units = ["snek"]'), "unsupported workspace")

    def test_supplied_binary_only_skips_guarded_builds(self):
        checkout = Edited({})
        for script in ("rattle/test_runner.sh", "rattle/test_runner_regressions.sh"):
            commands, _ = checkout.commands(f"SNEK_BIN=/tmp/snek {script}")
            self.assertNotIn("cargo build", commands)
        commands, _ = checkout.commands("SNEK_BIN=/tmp/snek rattle/test.sh")
        self.assertIn("cargo build -q -p snek", commands)

    def test_a_dependency_of_cargo(self):
        """`snek-ts` gets one more, so each task that builds it does."""
        text = listed("cargo", "metadata", "--no-deps", "--offline", "--format-version", "1")
        at = text.index('"name":"snek-ts"')
        at = text.index('"dependencies":[', at) + len('"dependencies":[')
        dep = f'{{"name":"stand-ins","source":null,"req":"*","kind":null,"rename":null,"optional":false,"uses_default_features":true,"features":[],"target":null,"registry":null,"path":"{ROOT}/stand-ins"}}'
        near = text[at - 200 : at]
        comma = "" if text[at] == "]" else ","
        self.assertEqual(text.count(near), 1)
        more, gone = self.changed({"cargo metadata": {near: near + dep + comma}})
        self.assertIn("stand-ins/src/**", more["ffi-tools"])
        # Its setup step has it for these.
        self.assertNotIn("snek-ffi-c", more)
        # A list only loses what a wider pattern has now, in it or in that setup step.
        for task, its in gone.items():
            for it in its:
                self.assertTrue(any(covers(new, it) for new in more["ffi-tools"] | more.get(task, set())), f"{task} {it}")

    def test_a_dependency_of_rattle(self):
        more, gone = self.changed(edit("rattle/slab_store/snek.toml", "deps = [", 'deps = ["varint", '))
        for task in ["snek-ffi-c", "snek-ffi-python", "snek-ffi-kotlin", "ffi-release-reproduce", "ffi"]:
            self.assertIn("rattle/varint/**", more[task], task)
        self.assertNotIn("snek-ffi", more)
        self.assertEqual(gone, {})

    def test_identical_rattle_manifests_keep_their_folders(self):
        checkout = Edited({})
        self.assertEqual(checkout.crates["clock"]["_folder"], "rattle/clock")
        self.assertEqual(checkout.crates["codec"]["_folder"], "rattle/codec")

    def test_a_crate_of_a_library(self):
        new = '\n[[crates]]\ncrate = "varint"\nexports = []\n'
        own = ROOT.joinpath("ffi/library.toml").read_text() + new
        more, gone = self.changed({"ffi/library.toml": own})
        for task in ["snek-ffi-libraries", "snek-ffi-python", "ffi"]:
            self.assertIn("rattle/varint/**", more[task], task)
        self.assertEqual(gone, {})

    def test_a_library_that_only_the_toml_names(self):
        """`snek-ffi/javascript/test.sh` puts its path together."""
        path = "snek-ffi/javascript/tasks/library.toml"
        own = ROOT.joinpath(path).read_text() + '\n[[crates]]\ncrate = "varint"\nexports = []\n'
        more, gone = self.changed({path: own})
        self.assertIn("rattle/varint/**", more["snek-ffi-javascript"])
        self.assertEqual(gone, {})
        new = edit(quest_paths.EXTRA, '"snek-ffi/javascript/tasks"', '"snek-ffi/javascript"')
        self.refuses(new, "[snek-ffi-javascript] in scripts/quest_paths.toml has snek-ffi/javascript, which has no library.toml")

    def test_a_crate_that_a_script_binds(self):
        """What `[setup.ffi-paths]` refused only once the script ran."""
        more, _ = self.changed(edit("snek-ffi/test.sh", "crates=(boundary", "crates=(varint boundary"))
        self.assertEqual(more, {"snek-ffi-c": {"rattle/varint/**"}})
        more, _ = self.changed(edit("quest.toml", "ffi/release/reproduce.sh slab", "ffi/release/reproduce.sh varint"))
        self.assertIn("rattle/varint/**", more["ffi-release-reproduce"])

    def test_a_crate_whose_name_is_a_word(self):
        """`wait` is one of `words`, which count where a name can only be a crate, and nowhere else."""
        wanted = {"snek-ffi-c": {"rattle/wait/**"}}
        of = lambda it: {name: more & {"rattle/wait/**"} for name, more in self.changed(it)[0].items() if more & {"rattle/wait/**"}}
        end = ROOT.joinpath("snek-ffi/test.sh").read_text()
        self.assertEqual(of(edit("snek-ffi/test.sh", "crates=(boundary", "crates=(wait boundary")), wanted)
        for line in ["crates+=(wait)", '"$SNEK_BIN" ffi wait --lang c', "rattle/snek.sh c wait --out it", "cat rattle/wait/snek.toml"]:
            self.assertEqual(of({"snek-ffi/test.sh": f"{end}\n{line}\n"}), wanted, line)
        for line in ["echo a wait of it", "# crates=(wait)"]:
            self.assertEqual(of({"snek-ffi/test.sh": f"{end}\n{line}\n"}), {}, line)
        web = ROOT.joinpath("mir2llvm/tests/web.rs").read_text()
        self.assertEqual(set(of({"mir2llvm/tests/web.rs": web + '\nconst IT: &str = "wait";\n'})), {"mir2llvm-web"})
        self.assertEqual(of({"mir2llvm/tests/web.rs": web + '\nconst IT: &str = "a wait";\n'}), {})

    def test_a_crate_in_the_folder_of_another(self):
        inner = min(it for it in Edited({}).crates if it.startswith("flate/"))
        web = ROOT.joinpath("mir2llvm/tests/web.rs").read_text()
        for name in [inner, inner.rsplit("/", 1)[-1]]:
            more, _ = self.changed({"mir2llvm/tests/web.rs": f'{web}\nconst IT: &str = "{name}";\n'})
            wanted = f"rattle/{inner}/**"
            self.assertTrue(any(covers(it, wanted) for it in more["mir2llvm-web"]), name)

    def test_what_a_command_takes_from_the_flake(self):
        """However a script names the flake, as it is often in another folder by then."""
        emit = "cargo test -p snek-ts -p snek-ffi"
        for command, file in [
            ("nix develop .#go --command true", "nix/shells/go.nix"),
            ('nix develop "$OLDPWD#go" --command true', "nix/shells/go.nix"),
            ('nix develop "${repo}#go" --command true', "nix/shells/go.nix"),
            ('nix build --no-link "$PWD#pythons"', "nix/pythons.nix"),
            ('nix build --no-link "$PWD#deno"', "flake.nix"),
        ]:
            own = ROOT.joinpath("quest.toml").read_text()
            at = own.index(emit)
            more, _ = self.changed({"quest.toml": f"{own[:at]}{command} && {own[at:]}"})
            self.assertIn(file, more["snek-ffi"] | self.now[1]["snek-ffi"], command)
            if file != "flake.nix":
                self.assertIn(file, more["snek-ffi"], command)
        for script in ["snek-ffi/programs.sh", "ffi/release/consume.sh"]:
            self.refuses({script: ROOT.joinpath(script).read_text().replace("#go", "#gone")}, "has the output `gone`")

    def test_what_a_task_excludes(self):
        """A crate's README, unless something includes it."""
        own = ROOT.joinpath("mir2llvm/tests/web.rs").read_text()
        path = "rattle/varint/README.md"
        self.refuses({"mir2llvm/tests/web.rs": f'{own}\nconst IT: &str = include_str!("../../{path}");\n'}, f"but reads {path}")
        # Nor what only a pattern of its list has.
        text = text_of("quest.toml")
        at = text.index("exclude = [", text.index("[tests.snek-ffi-c]"))
        for it in ["rattle/slab_store/**", "rattle/slab_store/snek.toml", "rattle/**"]:
            own = text[:at] + text[at:].replace("exclude = [", f'exclude = ["{it}", ', 1)
            self.refuses({"quest.toml": own}, f"[tests.snek-ffi-c] excludes {it}, but reads rattle/")

    def test_what_snek_bundles(self):
        more, _ = self.changed(edit("snek/build.rs", '    "rattle/steps.py",', '    "rattle/steps.py",\n    "rattle/varint",'))
        self.assertIn("rattle/varint/**", more["ffi-tools"])
        self.refuses(edit("snek/build.rs", "const BUNDLED:", "const OTHERS:"), "has no list BUNDLED")
        self.refuses(edit("snek/build.rs", '"rattle/steps.py"', '"rattle/gone.py"'), "bundles rattle/gone.py")

    def test_what_rust_includes(self):
        own = ROOT.joinpath("snek-ts/src/lib.rs").read_text() + '\nconst IT: &str = include_str!("../../rattle/varint/README.md");\n'
        path = next(iter(sorted(it for it in Edited({}).files if it.startswith("rattle/varint/src/"))))
        more, _ = self.changed({"snek-ts/src/lib.rs": own.replace("rattle/varint/README.md", path)})
        self.assertIn(path, more["ffi-tools"])

    def test_what_javascript_imports(self):
        """Also through another, and not one that is only made later."""
        for name in ["ffi", "snek-ffi-fuzz"]:
            for it in ["shared", "replay"]:
                self.assertTrue(any(covers(own, f"mir2llvm/tests/{it}.mjs") for own in self.now[1][name]), (name, it))
        near, far = "snek-ffi/javascript/snek-moq/test.ts", "mir2llvm/tests/shared.mjs"
        more, _ = self.changed({far: text_of(far) + '\nexport * from "./web/lists.mjs";\nawait import("./made.mjs");\n'})
        self.assertLessEqual({f"mir2llvm/tests/web/{it}.mjs" for it in ["lists", "arrays", "binding"]}, more["ffi"])
        self.assertNotIn("mir2llvm/tests/made.mjs", more["ffi"])
        more, _ = self.changed({near: text_of(near) + '\nnew URL("../../../quest.toml", import.meta.url);\n'})
        self.assertIn("quest.toml", more["ffi"])

    def test_the_modules_of_a_file(self):
        """Each of those in a row, but for one whose path is given, which the includes have."""
        file, kit = "mir2llvm/tests/kit/mod.rs", "mir2llvm/tests/kit"
        declared = set(re.findall(r"(?m)^(?:pub )?mod (\w+);", text_of(file)))
        self.assertGreater(len(declared), 5)
        self.assertEqual(Edited({}).modules(file), {f"{kit}/{it}.rs" for it in declared})
        own = 'mod cases;\n#[path = "x.rs"]\n#[cfg(test)]\nmod lines;\n#[cfg(test)]\npub(crate) mod shims;\nmod tools;\n'
        self.assertEqual(Edited({file: own}).modules(file), {f"{kit}/{it}.rs" for it in ["cases", "shims", "tools"]})

    def test_rust_modules_below_a_non_mod_file(self):
        checkout = Checkout.__new__(Checkout)
        checkout.files = {"foo.rs", "foo/bar.rs", "foo/bar/mod.rs", "kit/harness.rs", "kit/words.rs"}
        checkout.read = lambda file: "mod bar;" if file == "foo.rs" else "mod words;"
        self.assertEqual(checkout.modules("foo.rs"), {"bar.rs", "foo/bar.rs", "foo/bar/mod.rs"} & checkout.files)
        self.assertEqual(checkout.modules("kit/harness.rs"), {"kit/words.rs"})

    def test_cargo_feature_forms_reach_workspace_dependencies(self):
        checkout = Edited({})
        roots, _ = checkout.cargo_roots('cargo check --workspace --features "ffi tv" --no-default-features')
        self.assertEqual(roots, [("*", "build", ("ffi", "tv"), False)])
        found = checkout.of_cargo(roots, {})
        self.assertIn("snek-ffi/src/**", found)

        roots, _ = checkout.cargo_roots("cargo check -p snek -F \"ffi tv\"")
        self.assertEqual(roots, [("snek", "build", ("ffi", "tv"), True)])
        roots, _ = checkout.cargo_roots("cargo test -pmir2llvm --example=check")
        self.assertEqual(roots, [("mir2llvm", "test", (), True), ("mir2llvm", "examples", (), True)])
        roots, _ = checkout.cargo_roots("cargo test -psnek -Ftv")
        self.assertEqual(roots, [("snek", "test", ("tv",), True)])
        roots, _ = checkout.cargo_roots("bash -ec 'cargo test -p snek'")
        self.assertEqual(roots, [("snek", "test", (), True)])
        roots, _ = checkout.cargo_roots("cargo check -p snek --all-features")
        self.assertEqual(set(roots[0][2]), set(checkout.packages["snek"]["features"]))
        roots, _ = checkout.cargo_roots("cargo check --workspace --all-features --no-default-features")
        self.assertEqual(roots, [("*", "build", None, False)])

    def test_flake_imports_and_import_toml_reach_a_fixpoint(self):
        checkout = Checkout.__new__(Checkout)
        checkout.files = {
            "flake.nix",
            "flake.lock",
            "nix/a.nix",
            "nix/b.nix",
            "nix/c.nix",
            "nix/d.nix",
            "rust-toolchain.toml",
        }
        source = {
            "nix/a.nix": "foo = import ./b.nix;",
            "nix/b.nix": "devShells.${system}.bar = import ./c.nix;",
            "nix/c.nix": "bar = import ./d.nix;",
            "nix/d.nix": "lib.importTOML ../rust-toolchain.toml",
            "flake.nix": "",
            "flake.lock": "",
            "rust-toolchain.toml": "",
        }
        checkout.read = lambda file: source[file]
        self.assertEqual(
            checkout.of_flake("nix develop .#foo --command true"),
            {"flake.lock", "flake.nix", "nix/shells/default.nix", "nix/a.nix", "nix/b.nix", "nix/c.nix", "nix/d.nix", "rust-toolchain.toml"},
        )

    def test_a_package_that_a_command_names(self):
        more, _ = self.changed(edit("quest.toml", "cargo test -p snek-ts -p snek-ffi", "cargo test -p snek-ts -p snek-ffi -p rattle-wait"))
        self.assertIn("wait/**", more["snek-ffi"])

    def test_a_package_that_a_manifest_names(self):
        """One of our workspace is followed as `-p` is."""
        new = '[tests.other]\ntier = "gate"\nrun = "cargo test {}"\n\n[tests.lint]'
        of = lambda it: Edited(edit("quest.toml", "[tests.lint]", new.format(it))).lists()[1]["other"]
        found = of("--manifest-path mir2llvm-fuzz/Cargo.toml")
        self.assertEqual(found, of("-p mir2llvm-fuzz"))
        for it in ["mir2llvm", "mir2rs", "mir2llvm-tv"]:
            self.assertTrue(any(covers(own, f"{it}/src/lib.rs") for own in found), it)

    def test_a_crate_that_a_task_gives_to_snek(self):
        """With no entry in the TOML, it is followed or refused."""
        new = '[tests.other]\ntier = "gate"\nafter = ["mir"]\nrun = \'.tmp/targets/setup/ffi/debug/snek {}\'\n\n[tests.lint]'
        of = lambda it: edit("quest.toml", "[tests.lint]", new.format(it))
        for it in ["js varint --out .tmp/js", "ffi varint --lang c", "c varint"]:
            self.refuses(of(it), "so it needs `glue`")
        self.refuses(of('status "$it"'), "has to say")
        self.assertIn("rattle/varint/**", Edited(of("status varint")).lists()[1]["other"])
        glue = {quest_paths.EXTRA: text_of(quest_paths.EXTRA) + "\n[other]\nglue = []\n"}
        self.assertIn("rattle/varint/**", Edited(of("js varint --out .tmp/js") | glue).lists()[1]["other"])

    def test_what_nothing_can_follow_is_refused(self):
        clippy = "cargo clippy $QUEST_CARGO_PACKAGES --all-targets"
        for new, wanted in [
            ("cargo clippy --all-targets", "names no package"),
            ("cargo +nightly clippy --workspace", "doesn't say its command first"),
            ('cargo "$@"', "doesn't say its command first"),
            ("cargo clippy -p snek-ts -p snek --features gone", "has the feature gone, which none of its packages has"),
            ("cargo clippy --manifest-path parity/auth/Cargo.toml", "which is outside of its workspace"),
            ("cargo clippy -p gone", "names gone, which is no package"),
            ("cargo tree --workspace", "`cargo tree` is a command that this doesn't know"),
            ("nix develop .#gone --command cargo clippy --workspace", "has the output `gone`"),
            ('cargo clippy --manifest-path "$it/Cargo.toml"', "which isn't a file here"),
        ]:
            own = edit("quest.toml", clippy, new)["quest.toml"].replace('workspace = "cargo"\n', "")
            self.refuses({"quest.toml": own}, wanted)
        self.refuses(edit("rattle/slab_store/snek.toml", "deps = [", 'deps = ["gone", '), "no crate is in rattle/gone")
        own = ROOT.joinpath(quest_paths.EXTRA).read_text()
        for more, wanted in [
            ("[gone]\n", "has [gone], which is no task"),
            ("[lint]\nfiles = []\n", "runs neither Cargo nor `snek`"),
            ("[native]\nfile = []\n", "has the unknown key file"),
            ('[native]\nfiles = ["gone/**"]\n', "has gone/**, which no file matches"),
        ]:
            self.refuses({quest_paths.EXTRA: own + "\n" + more}, wanted)
        for more, wanted in [("cratez = []", "has the unknown key cratez"), ("crates = []", "so its crates would say nothing")]:
            self.refuses(edit(quest_paths.EXTRA, "[mir]\n", f"[mir]\n{more}\n"), wanted)

    def test_a_task_that_a_merge_adds(self):
        new = '[tests.other]\ntier = "gate"\n{}run = "{}"\n\n[tests.lint]'
        # One that runs nothing of ours keeps its list.
        plain = edit("quest.toml", "[tests.lint]", new.format('paths = ["site/**"]\n', "true"))
        self.assertEqual(Edited(plain).lists()[1]["other"], {"site/**"})
        # Any other gets one, whatever it had.
        cargo = edit("quest.toml", "[tests.lint]", new.format('paths = ["site/**"]\n', "cargo test -p rattle-wait"))
        self.assertIn("wait/**", Edited(cargo).lists()[1]["other"])
        self.assertNotIn("site/**", Edited(cargo).lists()[1]["other"])
        none = edit("quest.toml", "[tests.lint]", new.format("", "cargo test -p rattle-wait"))
        self.assertEqual(Edited(none).lists()[0], Edited(cargo).lists()[0])

    def test_a_conflict_in_a_list(self):
        text, _ = self.now
        line = '  "mir2llvm/web.mjs",\n'
        self.assertIn(line, text)
        conflict = f"<<<<<<< ours\n{line}=======\n  \"other/**\",\n>>>>>>> theirs\n"
        self.assertEqual(Edited({"quest.toml": text.replace(line, conflict, 1)}).lists()[0], text)
        # Or one with both whole lists.
        whole = quest_paths.ARRAY.search(text, text.index("[tests.emit]"))[0]
        conflict = f"<<<<<<< ours\n{whole}=======\npaths = [\"other/**\"]\n>>>>>>> theirs\n"
        self.assertEqual(Edited({"quest.toml": text.replace(whole, conflict, 1)}).lists()[0], text)
        other = text.replace("[tests.lint]", "<<<<<<< ours\n[tests.lint]\n=======\n[tests.lints]\n>>>>>>> theirs", 1)
        self.refuses({"quest.toml": other}, "a conflict in more than its lists, before `[tests.lint]`")

    def test_a_conflict_in_a_list_by_hand(self):
        """Nothing would write what theirs has there."""
        text, _ = self.now
        for task in ["lint", "format", "remote-sync"]:
            at = re.search(rf"(?m)^\[(tests|setup)\.{task}\]", text).start()
            whole = quest_paths.ARRAY.search(text, at)[0]
            lines = whole.splitlines(keepends=True)
            for old, new in [(whole, 'paths = ["other/**"]\n')] + ([(lines[1], '  "other/**",\n')] if len(lines) > 1 else []):
                conflict = f"<<<<<<< ours\n{old}=======\n{new}>>>>>>> theirs\n"
                merged = text[:at] + text[at:].replace(old, conflict, 1)
                self.refuses({"quest.toml": merged}, f".{task}], whose list is by hand")

    def test_all_that_a_task_has(self):
        of = Edited({})
        every = lambda name: generate(of, of.read("quest.toml"), {k: v for k, v in of.extra.items()}, name)
        self.assertEqual(set(every("lint")), self.now[1]["lint"])
        self.assertLess(self.now[1]["snek-ffi-c"], set(every("snek-ffi-c")) | self.now[1]["snek-ffi-c"])
        with self.assertRaisesRegex(Refused, "there is no task lnt"):
            every("lnt")

    def test_flake_outputs_are_independent(self):
        checkout = Edited({})
        common = {"flake.nix", "flake.lock", "nix/shells/default.nix"}
        self.assertEqual(checkout.of_flake("nix build .#deno"), common)
        self.assertEqual(checkout.of_flake("nix build .#pythons"), common | {"nix/pythons.nix"})
        paths = self.now[1]
        for name in ("snek-ffi-javascript", "snek-ffi-fuzz"):
            self.assertTrue(common <= paths[name])
            for shell in ("android", "packaging"):
                self.assertNotIn(f"nix/shells/{shell}.nix", paths[name])
        self.assertIn("nix/pythons.nix", paths["snek-ffi-fuzz"])
        self.assertNotIn("nix/pythons.nix", paths["snek-ffi-javascript"])
        self.assertIn("nix/shells/llvm.nix", checkout.of_flake("nix develop .#android"))

    def test_docstrings_are_not_commands(self):
        doc = '''"""snek upload"""
class Runner:
    """Run an example.
    snek fetch
    """
    def run(self):
        """snek toolchain"""
        return "ok"
'''
        commands, _ = Edited({"rattle/steps.py": doc}).commands("python3 rattle/steps.py")
        quest_paths.check_cache("example", commands, False)
        for command in ('subprocess.run("""snek fetch""", shell=True)', '"""π"""; run(["snek", "upload"])'):
            commands, _ = Edited({"rattle/steps.py": command}).commands("python3 rattle/steps.py")
            with self.assertRaisesRegex(Refused, "needs cache = false"):
                quest_paths.check_cache("example", commands, False)

    def test_host_commands_even_in_cached_wrappers(self):
        for binary in ("snek", '"$SNEK_BIN"', '"${SNEK_BIN}"', "rattle/snek.sh", "cargo run -p snek --"):
            for command in ("toolchain", "fetch", "upload"):
                with self.subTest(binary=binary, command=command), self.assertRaisesRegex(Refused, "needs cache = false"):
                    quest_paths.check_cache("example", f"{binary} {command}", True)

    def test_host_state_requires_uncached_tests(self):
        checkout = Edited({})
        for command in [
            "snek prove --check", 'snek "prove"', "rattle/snek.sh pins", "rattle/test_runner.sh",
            "cargo run -p snek -- prove",
            "cargo test -p snek runner:: -- --ignored", "ls ~/.cache/snek", 'ls "$HOME/.cache/snek"',
        ]:
            with self.subTest(command=command), self.assertRaisesRegex(Refused, "tests.other.*needs cache = false"):
                task = f"[tests.other]\nrun = '{command}'\n"
                generate(checkout, task, {})
        # Even a task allowed to translate with snek.sh cannot use proofs in a nested script.
        for command in ("rattle/snek.sh prove --check", "rattle/snek.sh fetch", "rattle/snek.sh toolchain"):
            self.refuses({"snek-ffi/programs.sh": command}, "[tests.snek-ffi-c] needs cache = false")
        script = {"rattle/test_on.sh": "python3 rattle/steps.py", "rattle/steps.py": 'subprocess.run(["snek", "prove"])'}
        self.refuses(script, "[tests.remote-sync] needs cache = false")
        task = '[tests.other]\ncache = true\nrun = "snek prove"\n'
        with self.assertRaisesRegex(Refused, "tests.other.*needs cache = false"):
            generate(checkout, task, {})
        uncached = task.replace("true", "false")
        self.assertEqual(generate(checkout, uncached, {}), uncached)

    def test_the_command(self):
        """It fails without a line, says which, and then writes it."""
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run(["git", "clone", "-q", "--shared", "--no-checkout", ROOT, folder], check=True)
            listed = subprocess.run(["git", "ls-files", "-z", "-co", "--exclude-standard"], cwd=ROOT, capture_output=True, check=True).stdout
            subprocess.run(["cp", "--parents", "-Pt", folder, *[it for it in listed.decode().split("\0") if it and ROOT.joinpath(it).exists()]], cwd=ROOT, check=True)
            file = Path(folder, "quest.toml")
            text = file.read_text()
            run = lambda *given: subprocess.run([f"{folder}/scripts/quest_paths.py", *given], capture_output=True, text=True)
            self.assertEqual(run("--check").returncode, 0, run("--check").stderr)
            line = '  "rattle/slab_store/**",\n'
            file.write_text(text.replace(line, "", 1))
            done = run("--check")
            self.assertEqual(done.returncode, 1)
            self.assertIn("lacks rattle/slab_store/**", done.stderr)
            self.assertIn("Run `just fix` (or `just quest-paths`) to regenerate quest.toml", done.stderr)
            self.assertEqual(run().returncode, 0)
            self.assertEqual(file.read_text(), text)


if __name__ == "__main__":
    unittest.main()
