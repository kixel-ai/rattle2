"""Tests catalog.py on a small checkout, each with one mistake in it."""

import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path

import catalog

ROW = "| It [ends](src/lib.rt), as [here](#a) with `a` and `low` | **Proven** by Rattle |"
TABLE = "<!-- proven{} -->\n| Claim | How we know |\n|---|---|\n{}\n<!-- /proven -->\n"
FILES = {
    "README.md": "# Root\n\n<!-- catalog: -->\n<!-- /catalog -->\n\n<!-- index: -->\n<!-- /index -->\n",
    "docs/tool.md": "# Tool\n\n" + TABLE.format("", "| It translates | **Tested** |"),
    "rattle/a/README.md": "# A\n\n" + TABLE.format(": low", ROW),
    "rattle/a/mir/rpkg.sha256": "",
    "rattle/a/snek.toml": "",
    "rattle/a/src/lib.rt": "",
    "rattle/deep/low/mir/rpkg.sha256": "",
    "rattle/deep/low/snek.toml": "",
}


class Catalog(unittest.TestCase):
    def run_on(self, changes, check=False, untracked={}):
        """What is wrong once these files are changed, or gone if None, and the README.md that it leaves."""
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run(["git", "init", "-q", folder], check=True)
            for path, text in (FILES | changes).items():
                if text is not None:
                    file = Path(folder, path)
                    file.parent.mkdir(parents=True, exist_ok=True)
                    file.write_text(text)
            subprocess.run(["git", "-C", folder, "add", "-A"], check=True)
            for path, text in untracked.items():
                Path(folder, path).write_text(text)
            said = StringIO()
            with redirect_stderr(said):
                code = catalog.main(folder, check)
            self.assertEqual(code, 1 if said.getvalue() else 0)
            return said.getvalue(), Path(folder, "README.md").read_text()

    def refuses(self, changes, *words, check=False):
        said, readme = self.run_on(changes, check)
        self.assertEqual(len(said.splitlines()), 1, said)
        for word in words:
            self.assertIn(word, said)
        self.assertEqual(readme, (FILES | changes)["README.md"], "it wrote a README.md that it refused")

    def page(self, text, crates=": low"):
        return {"rattle/a/README.md": "# A\n\n" + TABLE.format(crates, text)}

    def test_writes_the_rows_with_links_from_the_root(self):
        said, readme = self.run_on({})
        self.assertEqual(said, "")
        self.assertIn(
            "| It translates | **Tested** |\n"
            "| It [ends](rattle/a/src/lib.rt), as [here](rattle/a/README.md#a) with `a` and `low` | **Proven** by Rattle |\n<!-- /catalog -->",
            readme,
        )
        self.assertIn("[Tool](docs/tool.md)", readme)
        self.assertIn("[`a`](rattle/a/README.md)", readme)
        self.assertEqual(self.run_on({"README.md": readme}, check=True), ("", readme))

    def test_a_stale_readme(self):
        self.refuses({}, "README.md: isn't what the pages say", check=True)

    def test_a_translated_crate_without_a_row(self):
        self.refuses(self.page(ROW, crates=""), "rattle/deep/low", "no `**Proven**` row")

    def test_a_translated_crate_that_is_only_tested(self):
        said, _ = self.run_on(self.page("| It ends | **Tested** |"))
        self.assertEqual(len(said.splitlines()), 2, said)

    def test_a_row_is_only_about_the_crates_that_it_names(self):
        self.refuses(self.page("| `a` ends | **Proven** |\n| `low` ends | **Tested** |"), "rattle/deep/low", "no `**Proven**` row")
        self.refuses(self.page("| `low` ends | **Proven** |"), "rattle/a:", "no `**Proven**` row")
        self.assertEqual(self.run_on(self.page("| It ends | **Proven** |\n| `low` ends | **Proven** |"))[0], "")

    def test_files_that_git_does_not_track(self):
        same = self.run_on({})
        self.assertEqual(self.run_on({}, untracked={"docs/new.md": "# New\n", "rattle/a/it.axioms": ""}), same)

    def test_a_proof_that_takes_axioms(self):
        given = {"rattle/a/it.axioms": ""}
        self.refuses(given, "rattle/a/README.md:6", "only holds with rattle/a/it.axioms")
        linked = "| `a` and `low` end | **Proven**, if [these](it.axioms) hold |"
        self.assertEqual(self.run_on(given | self.page(linked))[0], "")

    def test_axioms_of_another_crate(self):
        other = {"rattle/b/it.axioms": "", "rattle/b/snek.toml": ""}
        other["rattle/b/README.md"] = "# B\n\n" + TABLE.format("", "| It ends | **Proven**, if [these](it.axioms) hold |")
        self.assertEqual(self.run_on(other)[0], "")
        self.refuses(other | self.page("| `a` and `low` end | **Proven**, if [these](../b/it.axioms) hold |"), "no crate of this table takes")

    def test_foreign_code_without_axioms(self):
        self.refuses({"rattle/a/snek.toml": "[foreign]\n"}, "rattle/a:", "[foreign]")

    def test_a_proof_of_no_crate(self):
        self.refuses({"docs/tool.md": "# Tool\n\n" + TABLE.format("", "| It ends | **Proven** |")}, "docs/tool.md:6", "of no crate")

    def test_marks_and_rows(self):
        self.refuses(self.page(ROW + "\nmore"), "rattle/a/README.md:7", "verdict")
        self.refuses(self.page(ROW + "\n| It is quick | Surely |"), "rattle/a/README.md:7", "verdict")
        self.refuses(self.page(ROW, crates=": low nobody"), "`nobody` is no crate")
        self.refuses(self.page(ROW + "\n<!-- proof -->".replace("proof", "proven low")), "rattle/a/README.md:7", "neither")
        open_ended = {"rattle/a/README.md": self.page(ROW)["rattle/a/README.md"].replace("<!-- /proven -->\n", "")}
        self.refuses(open_ended, "a table without its end")

    def test_links(self):
        self.refuses({"rattle/NOTES.md": "[gone](a/src/gone.rt)\n"}, "rattle/NOTES.md:1", "no such file")
        self.refuses({"quest/it.md": "[gone](/docs/tool.md#gone)\n"}, "quest/it.md:1", "no such heading")
        fine = "[a](/docs/tool.md#tool) `[b](gone)` [c](https://example.com/#d)\n```\n[e](gone)\n```\n"
        self.assertEqual(self.run_on({"quest/it.md": fine})[0], "")

    def test_the_anchors_of_github(self):
        text = "# `a_b` [c](d), e's?\n## Twice\n```\n# No\n```\n## Twice\n### `#[total]`\n"
        self.assertEqual(catalog.slugs(text), {"a_b-c-es", "twice", "twice-1", "total"})


if __name__ == "__main__":
    unittest.main()
