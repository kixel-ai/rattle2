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
    "README.md": "# Root\n\n<!-- index: -->\n<!-- /index -->\n",
    "docs/catalog.md": "# Catalog\n\n<!-- catalog -->\n<!-- /catalog -->\n",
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
            return said.getvalue(), Path(folder, "README.md").read_text(), Path(folder, "docs/catalog.md").read_text()

    def refuses(self, changes, *words, check=False):
        said, readme, _ = self.run_on(changes, check)
        self.assertEqual(len(said.splitlines()), 1, said)
        for word in words:
            self.assertIn(word, said)
        self.assertEqual(readme, (FILES | changes)["README.md"], "it wrote a README.md that it refused")

    def page(self, text, crates=": low"):
        return {"rattle/a/README.md": "# A\n\n" + TABLE.format(crates, text)}

    def test_writes_the_rows_with_links_from_the_root(self):
        said, readme, catalog = self.run_on({})
        self.assertEqual(said, "")
        self.assertIn(
            "| It translates | **Tested** |\n"
            "| It [ends](../rattle/a/src/lib.rt), as [here](../rattle/a/README.md#a) with `a` and `low` | **Proven** by Rattle |\n<!-- /catalog -->",
            catalog,
        )
        self.assertIn("[Tool](docs/tool.md)", readme)
        self.assertIn("[`a`](rattle/a/README.md)", readme)
        self.assertEqual(self.run_on({"README.md": readme, "docs/catalog.md": catalog}, check=True)[0], "")

    def test_a_stale_readme(self):
        self.refuses({}, "generated docs are stale", check=True)

    def test_a_translated_crate_without_a_row(self):
        self.refuses(self.page(ROW, crates=""), "rattle/deep/low", "no `**Proven**` row")

    def test_a_translated_crate_that_is_only_tested(self):
        said, _, _ = self.run_on(self.page("| It ends | **Tested** |"))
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

    def test_axioms_apply_only_to_the_crates_in_the_row(self):
        given = {"rattle/a/it.axioms": ""}
        first = "| `a` ends | **Proven** if [these](it.axioms) hold |"
        second = "| `low` ends | **Proven** |"
        self.assertEqual(self.run_on(given | self.page(first + "\n" + second))[0], "")
        wrong = second.replace("ends", "ends with [these](it.axioms)")
        self.refuses(given | self.page(first + "\n" + wrong), "no crate of this row takes")

    def test_axioms_of_another_crate(self):
        other = {"rattle/b/it.axioms": "", "rattle/b/snek.toml": ""}
        other["rattle/b/README.md"] = "# B\n\n" + TABLE.format("", "| It ends | **Proven**, if [these](it.axioms) hold |")
        self.assertEqual(self.run_on(other)[0], "")
        self.refuses(other | self.page("| `a` and `low` end | **Proven**, if [these](../b/it.axioms) hold |"), "no crate of this row takes")

    def test_foreign_code_without_axioms(self):
        self.refuses({"rattle/a/snek.toml": "[foreign]\n"}, "rattle/a:", "[foreign]")

    def test_c_imports_without_axioms(self):
        self.refuses(
            {"rattle/a/snek.toml": "[c.imports]\n"},
            "rattle/a:", "[c.imports]", "no `.axioms`",
        )

    def test_transitive_extern_without_axioms(self):
        self.refuses(
            {
                "rattle/b/snek.toml": 'deps = ["a"]\n',
                "rattle/b/README.md": "# B\n\n" + TABLE.format("", "| `b` ends | **Proven** |"),
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| `a` ends | **Tested** |"),
                "rattle/a/mir/rpkg.sha256": None,
                "rattle/deep/low/mir/rpkg.sha256": None,
                "rattle/a/src/lib.rt": 'unsafe extern "Rattle" {}\n',
            },
            "declares `extern`", "no direct or transitive `.axioms`",
        )

    def test_program_axioms_can_cover_a_dependency_claim(self):
        self.assertEqual(
            self.run_on(
                {
                    "rattle/a/snek.toml": "",
                    "rattle/a/src/lib.rt": 'unsafe extern "Rattle" {}\n',
                    "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| `a` ends | **Tested** |"),
                    "rattle/a/mir/rpkg.sha256": "",
                    "rattle/deep/low/mir/rpkg.sha256": None,
                    "rattle/b/snek.toml": 'deps = ["a"]\n[foreign]\n',
                    "rattle/b/it.axioms": "",
                    "rattle/b/README.md": "# B\n\n" + TABLE.format(": a", "| `b` runs `a` | **Proven**, if [these](it.axioms) hold |"),
                }
            )[0],
            "",
        )

    def test_program_axioms_cannot_cover_another_row(self):
        self.refuses(
            {
                "rattle/a/snek.toml": "",
                "rattle/a/src/lib.rt": 'unsafe extern "Rattle" {}\n',
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| `a` ends | **Tested** |"),
                "rattle/b/snek.toml": 'deps = ["a"]\n[foreign]\n',
                "rattle/b/it.axioms": "",
                "rattle/b/README.md": "# B\n\n" + TABLE.format(
                    ": a", "| `a` runs | **Proven**, if [these](it.axioms) hold |\n| `a` ends | **Proven** |\n| `b` runs | **Proven**, if [these](it.axioms) hold |"
                ),
                "rattle/a/mir/rpkg.sha256": "",
                "rattle/deep/low/mir/rpkg.sha256": None,
            },
            "links no direct or transitive `.axioms`",
        )

    def test_nested_dependency_axioms_are_required(self):
        self.refuses(
            {
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| `a` ends | **Tested** |"),
                "rattle/a/mir/rpkg.sha256": None,
                "rattle/deep/low/snek.toml": 'deps = ["deep/helper"]\n',
                "rattle/deep/low/README.md": "# Low\n\n" + TABLE.format("", "| `low` ends | **Proven** |"),
                "rattle/deep/helper/snek.toml": "",
                "rattle/deep/helper/it.axioms": "",
                "rattle/deep/helper/README.md": "# Helper\n\n" + TABLE.format("", "| `helper` ends, if [this](it.axioms) holds | **Proven** |"),
            },
            "rattle/deep/low/README.md", "only holds with rattle/deep/helper/it.axioms",
        )

    def test_a_tested_caveat_does_not_credit_a_crate(self):
        self.refuses(
            self.page("| `a` ends | **Proven** by Rattle. What `low` gives is only **tested** |"),
            "rattle/deep/low", "no `**Proven**` row",
        )
        self.refuses(
            self.page("| `a` ends | **Proven** by Rattle, what `low` gives is only **tested** |"),
            "rattle/deep/low", "no `**Proven**` row",
        )
        self.refuses(
            self.page("| `a` ends | **Proven** by Rattle, what `low` gives, and when, is only **tested** |"),
            "rattle/deep/low", "no `**Proven**` row",
        )
        self.refuses(
            self.page("| `a` ends | **Proven.** What `low` gives is only **tested** |"),
            "rattle/deep/low", "no `**Proven**` row",
        )

    def test_transitive_axioms_are_required_by_dependents(self):
        said, _, _ = self.run_on(
            {
                "rattle/a/it.axioms": "",
                "rattle/a/snek.toml": "[foreign]\n",
                "rattle/deep/low/snek.toml": 'deps = ["a"]\n',
            },
        )
        self.assertIn("only holds with rattle/a/it.axioms", said)

    def test_zero_row_crate_readme(self):
        said, _, _ = self.run_on(
            {"rattle/a/README.md": "# A\n"},
        )
        self.assertIn("has no `<!-- proven -->` rows", said)

    def test_duplicate_crate_basenames(self):
        said, _, _ = self.run_on(
            {"rattle/b/a/snek.toml": "", "rattle/b/a/README.md": "# Other\n"},
        )
        self.assertIn("crate key `a` is also", said)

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

    def test_links_of_the_website(self):
        blob, raw = "https://github.com/kixel-ai/snek/blob/main", "https://raw.githubusercontent.com/kixel-ai/snek/main"
        good = f'<a href="{blob}/rattle/a/README.md#a">a</a> <a href="https://github.com/kixel-ai/snek">all</a>'
        self.assertEqual(self.run_on({"site/public/index.html": good})[0], "")
        self.refuses({"site/public/index.html": f'<a href="{blob}/rattle/b/README.md">b</a>'}, "index.html:1", "no such file")
        self.refuses({"site/public/llms.txt": f"\n- [a]({raw}/rattle/a/README.md#b)"}, "llms.txt:2", "no such heading")

    def test_generated_catalog_links_are_checked_from_docs(self):
        said, _, _ = self.run_on(
            {"docs/tool.md": "# Tool\n\n[missing](missing.md)\n"},
        )
        self.assertIn("docs/tool.md", said)
        self.assertIn("missing.md", said)

    def test_unknown_nested_dependency_is_rejected(self):
        self.refuses(
            {"rattle/a/snek.toml": 'deps = ["missing/nested"]\n'},
            "unknown dependency `missing/nested`",
        )

    def test_the_anchors_of_github(self):
        text = "# `a_b` [c](d), e's?\n## Twice\n```\n# No\n```\n## Twice\n### `#[total]`\n"
        self.assertEqual(catalog.slugs(text), {"a_b-c-es", "twice", "twice-1", "total"})


if __name__ == "__main__":
    unittest.main()
