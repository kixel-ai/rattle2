"""Tests quest_paths.py: its patterns, and this checkout with one dependency or path more or less each."""

import random
import re
import subprocess
import tempfile
import tomllib
import unittest
from functools import cache
from pathlib import Path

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
        found = {name: set(it.get("paths", [])) for name, it in tasks["tests"].items()}
        return text, found | {name: set(it.get("inputs", [])) for name, it in tasks["setup"].items()}


def edit(path, old, new):
    text = ROOT.joinpath(path).read_text()
    assert old in text, f"{path} has no {old}"
    return {path: text.replace(old, new, 1)}


class Patterns(unittest.TestCase):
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
        self.assertEqual(gone, {"clippy": {"stand-ins/src/**"}} if "clippy" in gone else {})

    def test_a_dependency_of_rattle(self):
        more, gone = self.changed(edit("rattle/slab_store/snek.toml", "deps = [", 'deps = ["varint", '))
        for task in ["snek-ffi-c", "snek-ffi-python", "snek-ffi-kotlin", "ffi-release-reproduce", "ffi"]:
            self.assertIn("rattle/varint/**", more[task], task)
        self.assertNotIn("snek-ffi", more)
        self.assertEqual(gone, {})

    def test_a_crate_of_a_library(self):
        new = '\n[[crates]]\ncrate = "varint"\nexports = []\n'
        own = ROOT.joinpath("ffi/library.toml").read_text() + new
        more, gone = self.changed({"ffi/library.toml": own})
        for task in ["snek-ffi-libraries", "snek-ffi-python", "ffi"]:
            self.assertIn("rattle/varint/**", more[task], task)
        self.assertEqual(gone, {})

    def test_a_crate_that_a_script_binds(self):
        """What `[setup.ffi-paths]` refused only once the script ran."""
        more, _ = self.changed(edit("snek-ffi/test.sh", "crates=(boundary", "crates=(varint boundary"))
        self.assertEqual(more, {"snek-ffi-c": {"rattle/varint/**"}})
        more, _ = self.changed(edit("quest.toml", "ffi/release/reproduce.sh slab", "ffi/release/reproduce.sh varint"))
        self.assertIn("rattle/varint/**", more["ffi-release-reproduce"])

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

    def test_a_package_that_a_command_names(self):
        more, _ = self.changed(edit("quest.toml", "cargo test -p snek-ts -p snek-ffi", "cargo test -p snek-ts -p snek-ffi -p rattle-wait"))
        self.assertIn("wait/**", more["snek-ffi"])

    def test_what_nothing_can_follow_is_refused(self):
        clippy = "cargo clippy --workspace --all-targets"
        for new, wanted in [
            ("cargo clippy --all-targets", "names no package"),
            ("cargo clippy -p gone", "names gone, which is no package"),
            ("cargo tree --workspace", "`cargo tree` is a command that this doesn't know"),
            ("nix develop .#gone --command cargo clippy --workspace", "has the shell `gone`"),
            ('cargo clippy --manifest-path "$it/Cargo.toml"', "which isn't a file here"),
        ]:
            self.refuses(edit("quest.toml", clippy, new), wanted)
        self.refuses(edit("rattle/slab_store/snek.toml", "deps = [", 'deps = ["gone", '), "no crate is in rattle/gone")
        own = ROOT.joinpath(quest_paths.EXTRA).read_text()
        for more, wanted in [
            ("[gone]\n", "has [gone], which is no task"),
            ("[lint]\nfiles = []\n", ""),
            ("[native]\nfile = []\n", "has the unknown key file"),
            ('[native]\nfiles = ["gone/**"]\n', "has gone/**, which no file matches"),
        ]:
            if wanted:
                self.refuses({quest_paths.EXTRA: own + "\n" + more}, wanted)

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
            self.assertEqual(run().returncode, 0)
            self.assertEqual(file.read_text(), text)


if __name__ == "__main__":
    unittest.main()
