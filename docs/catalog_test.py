"""Tests catalog.py on a small checkout, each with one mistake in it."""

import hashlib
import json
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
    def run_on(self, changes, check=False, untracked={}, status=None):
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
                file = Path(folder, path)
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_text(text)
            if status is not None:
                Path(folder, "status.json").write_text(status if isinstance(status, str) else json.dumps(status))
            said = StringIO()
            with redirect_stderr(said):
                code = catalog.main(folder, check, None if status is None else Path(folder, "status.json"))
            self.assertEqual(code, 1 if said.getvalue() else 0)
            return said.getvalue(), Path(folder, "README.md").read_text(), Path(folder, "docs/catalog.md").read_text()

    def refuses(self, changes, *words, check=False, status=None):
        said, readme, _ = self.run_on(changes, check, status=status)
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

    def test_check_requires_adding_new_pages(self):
        _, readme, generated = self.run_on({})
        changes = {"README.md": readme, "docs/catalog.md": generated, ".gitignore": "docs/ignored.md\n"}
        other = {"docs/ignored.md": "", "docs/nested/other.md": "", "rattle/a/a.md": "", "quest/todo.txt": ""}
        self.assertEqual(self.run_on(changes, check=True, untracked=other)[0], "")
        for page in ("docs/new.md", "rattle/deep/low/README.md", "quest/new.md", "quest/m9/new.md"):
            with self.subTest(page=page):
                said, _, _ = self.run_on(changes, check=True, untracked={page: "# New\n"})
                self.assertIn(f"git add -- {page}", said)
                self.assertIn("then run `just docs`", said)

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

    def test_a_backticked_crate_has_to_be_in_the_proven_table(self):
        # A claim must not smuggle another repository crate alongside the
        # crate named by its marker.
        self.refuses(
            {
                "docs/tool.md": "# Tool\n\n" + TABLE.format(": low", "| `a` and `low` end | **Proven** |"),
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| It ends | **Tested** |"),
                "rattle/a/mir/rpkg.sha256": None,
            },
            "`a`", "omitted from its `<!-- proven: ... -->` table",
        )

    def test_an_introductory_parenthetical_does_not_hide_a_crate(self):
        # The first-boundary cut remains in place after an introductory
        # `, by ... ,` parenthetical, while the crate before the tested caveat
        # is still checked.
        self.refuses(
            {
                **self.page(
                    "| It ends | **Proven**, by Rattle, for `a` while bindings are **tested** |",
                ),
                "docs/tool.md": "# Tool\n\n" + TABLE.format(": low", "| It ends | **Proven**, by Rattle, for `a` while bindings are **tested** |"),
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| It ends | **Tested** |"),
                "rattle/a/mir/rpkg.sha256": None,
                "rattle/deep/low/mir/rpkg.sha256": None,
            },
            "`a`", "omitted from its `<!-- proven: ... -->` table",
        )

    def test_model_axioms_propagate_through_dependencies(self):
        # A dependency's sibling model imports are part of its proof even when
        # the dependent crate itself has no local axiom file.
        self.refuses(
            {
                "rattle/a/snek.toml": "",
                "rattle/a/README.md": "# A\n\n" + TABLE.format("", "| `a` ends, if [these](../a_models/imports.axioms) hold | **Proven** |"),
                "rattle/a_models/snek.toml": 'deps = ["a"]\n',
                "rattle/a_models/imports.axioms": "",
                "rattle/a_models/README.md": "# A models\n\n" + TABLE.format("", "| It ends, if [these](imports.axioms) hold | **Proven** |"),
                "rattle/b/snek.toml": 'deps = ["a"]\n',
                "rattle/b/README.md": "# B\n\n" + TABLE.format("", "| `b` ends | **Proven** |"),
                "rattle/a/mir/rpkg.sha256": None,
                "rattle/deep/low/mir/rpkg.sha256": None,
            },
            "only holds with rattle/a_models/imports.axioms",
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
        counts = "\nSMT checks IR in 0 crates on native targets and 0 of those crates on wasm32."
        good = f'<a href="{blob}/rattle/a/README.md#a">a</a> <a href="https://github.com/kixel-ai/snek">all</a>'
        self.assertEqual(self.run_on({"site/public/index.html": good + counts})[0], "")
        self.refuses({"site/public/index.html": f'<a href="{blob}/rattle/b/README.md">b</a>' + counts}, "index.html:1", "no such file")
        self.refuses({"site/public/llms.txt": f"\n- [a]({raw}/rattle/a/README.md#b)" + counts}, "llms.txt:2", "no such heading")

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

    def test_validated_rows_name_what_is_covered(self):
        def tool(row, coverage='["rattle/a"]\n["it.mir"]\n'):
            table = "\n| It | How |\n|---|---|\n" + row + "\n"
            return {"docs/tool.md": FILES["docs/tool.md"] + table, "it.mir": "", "other.mir": "", catalog.COVERAGE: coverage}

        for row in (
            "| `a` is the same | **Validated** by a solver |",
            "| It is the same | **SMT-validated** from [MIR](../it.mir) |",
            "| `a` is the same | **Validated**, and what `low` gives is only **tested** |",
            "| `low` is the same | **Tested** |",
        ):
            self.assertEqual(self.run_on(tool(row))[0], "", row)
        self.refuses(tool("| `low` is the same | **Validated** |"), "docs/tool.md:11", "rattle/deep/low", "doesn't have")
        self.refuses(tool("| It is the same | **Validated** for `low` |"), "rattle/deep/low")
        self.refuses(
            tool("| It is the same | **Validated**, on native, for `low` while bindings are **tested** |"),
            "rattle/deep/low",
        )
        self.refuses(tool("| It is the same | **SMT-validated** from [MIR](../other.mir) |"), "other.mir", "doesn't have")
        self.refuses(tool("| `a` is the same | **Validated** |", coverage=""), "rattle/a,")
        # The lists of what isn't validated cover nothing.
        for unvalidated in ('shadow-exempt = ["rattle/deep/low"]\n["rattle/a"]\n', '["rattle/a"]\n[excluded]\n"rattle/deep/low" = "no rule"\n'):
            self.assertEqual(self.run_on(tool("| `a` is the same | **Validated** |", unvalidated))[0], "")
            self.refuses(tool("| `low` is the same | **Validated** |", unvalidated), "rattle/deep/low", "doesn't have")
        # One in a crate's own page that names none is about that crate.
        own = self.page(ROW + "\n| It is the same | **Validated** |")
        self.assertEqual(self.run_on(own | {catalog.COVERAGE: '["rattle/a"]\n'})[0], "")
        self.refuses(own | {catalog.COVERAGE: '["rattle/deep/low"]\n'}, "rattle/a/README.md:7", "rattle/a,")

    def test_stale_counts(self):
        coverage = (
            'shadow-exempt = ["rattle/f", "rattle/g", "rattle/h"]\n[excluded]\n"rattle/d" = "no rule"\n"rattle/e" = "no rule"\n'
            '["it.mir"]\n["rattle/c"]\nc = true\n["rattle/a"]\nunreached = ["x", "y"]\nuntranslated = ["z"]\n'
            '["rattle/a".wasm32]\nunreached = ["x"]\nuntranslated = ["a::one"]\n["rattle/deep/low"]\n'
            '["rattle/deep/low".wasm32]\nuntranslated = ["low::one", "low::two"]\n'
        )
        llvm = (
            "# LLVM\n\n**Three crates and one [MIR files](/docs) pass on every native target, and 1 of those crates and the files on wasm32.** "
            "`low` isn't there. The other 1 crates are C, CPython, JNI and Node-API bindings.\n\n"
            "| `linux-x64` including C and JNI bindings, and the same elsewhere | 1,234 | 2 | 1 |\n| `wasm32` including web wrappers | 1,234 | 1 | 3 |\n\n"
            "Each is in exactly one place. Of 8 crates:\n\n| Covered | 3 | a |\n| `excluded` | 2 | b |\n| `shadow-exempt` | 3 | c |\n\n"
            "**`just ci-release` validates 1 crates and one files for wasm32**\n"
        )
        development = "# Development\n\nIt validates IR for 3 crates and one MIR fixtures on native targets and for 1 of those crates.\n"
        page = llvm + development

        def given(old="", new=""):
            self.assertIn(old, page)
            return {
                catalog.COVERAGE: coverage,
                "docs/mir2llvm.md": llvm.replace(old, new),
                "docs/development.md": development.replace(old, new),
                "rattle/a/snek.toml": '[rs]\nexports = ["a::one", "a::two"]\n',
                "rattle/deep/low/snek.toml": '[rs]\nexports = ["low::one", "low::two"]\n',
            }

        self.assertEqual(self.run_on(given())[0], "")
        self.refuses(given("Three crates", "Two crates"), "docs/mir2llvm.md:3", "Two, one, 1, 1", "3, 1, 1, 1")
        self.refuses(given("Three crates", "Many crates"), "docs/mir2llvm.md:3", "Many")
        self.refuses(given("and 1 of those crates and", "and 2 of those crates and"), "docs/mir2llvm.md:3", "Three, one, 2, 1")
        self.refuses(given("The other 1", "The other 2"), "docs/mir2llvm.md:3", "Three, one, 1, 2")
        self.refuses(given("| 2 | 1 |", "| 2 | 2 |"), "docs/mir2llvm.md:5", "native_exceptions")
        self.refuses(given("| 1 | 3 |", "| 0 | 3 |"), "docs/mir2llvm.md:6", "wasm32_exceptions")
        self.refuses(given("Of 8 crates", "Of 7 crates"), "docs/mir2llvm.md:8", "placed")
        self.refuses(given("| Covered | 3 |", "| Covered | 4 |"), "docs/mir2llvm.md:10", "covered_crates")
        self.refuses(given("| `excluded` | 2 |", "| `excluded` | 3 |"), "docs/mir2llvm.md:11", "excluded_crates")
        self.refuses(given("| `shadow-exempt` | 3 |", "| `shadow-exempt` | 2 |"), "docs/mir2llvm.md:12", "shadow_crates")
        self.refuses(given("validates 1 crates", "validates 2 crates"), "docs/mir2llvm.md:14", "covered_wasm32")
        self.refuses(given("for 1 of", "for 2 of"), "docs/development.md:3", "validated")
        self.refuses(given("Three crates", "Three things"), "doesn't state its covered counts")

        for path in ("site/public/llms.txt", "site/public/index.html"):
            with self.subTest(path=path):
                line = "SMT checks IR in 3 crates on native targets and 1 of those crates on wasm32."
                self.assertEqual(self.run_on(given() | {path: line})[0], "")
                self.refuses(given() | {path: line.replace("3 crates", "sixteen crates")}, path, "sixteen, 1", "3, 1")
                self.refuses(given() | {path: line.replace("1 of", "2 of")}, path, "3, 2", "3, 1")
                self.refuses(given() | {path: "sixteen crates"}, path, "doesn't state its site_crates counts")

    def test_numbers(self):
        self.assertEqual([catalog.number(it) for it in ("0", "56,586", "Sixteen", "twenty", "5,65", "some")], [0, 56586, 16, 20, None, None])

    def test_stand_ins(self):
        toml = {"rattle/a/snek.toml": '[rs.stand-ins]\nlow = "stand_ins::low"\n'}
        listed = {"rattle/a/stand-ins.axioms": "axiom low::now, of the symbol `now`\n    // Why: it is.\n"}
        linked = self.page("| `a` and `low` end | **Proven**, and its Rust if [these](stand-ins.axioms) hold |")
        # Without the file, this can't say what the Rust rests on.
        self.refuses(toml, "rattle/a: has `[rs.stand-ins]` and no stand-ins.axioms")
        self.assertEqual(self.run_on(toml | listed | linked)[0], "")
        self.refuses(toml | listed, "rattle/a/README.md:6", "its Rust only holds with rattle/a/stand-ins.axioms")
        self.refuses(listed | linked, "rattle/a/stand-ins.axioms: is stale")
        self.refuses(toml | linked | {"rattle/a/stand-ins.axioms": "axiom other::now, of the symbol `now`\n"}, "is stale", "other", "low")
        # They are no proof's: a crate above has none of them, and `a` still has to have the axioms of its foreign code.
        above = {"rattle/b/snek.toml": 'deps = ["a"]\n', "rattle/b/README.md": "# B\n\n" + TABLE.format("", "| It ends | **Proven** |")}
        self.assertEqual(self.run_on(toml | listed | linked | above)[0], "")
        self.refuses({"rattle/a/snek.toml": toml["rattle/a/snek.toml"] + "[foreign]\n"} | listed | linked, "[foreign]", "no `.axioms`")
        # Nor do they make its MIR `conditional`.
        self.assertEqual(self.run_on(toml | listed | linked, status=self.standings())[0], "")

    def test_skipped_and_model_only_crates(self):
        self.refuses({"snek.toml": 'skipped = ["rattle/deep"]\n'}, "`low`", "skipped")
        self.assertEqual(self.run_on({"snek.toml": 'skipped = ["rattle/dee"]\n'})[0], "")
        model = {"rattle/deep/low/snek.toml": "model-only = true\n"}
        self.refuses(model, "`low`", "model-only")
        self.assertEqual(self.run_on(model | self.page(ROW.replace("**Proven**", "**Proven** of a `model-only` crate")))[0], "")

    def standings(self, **changed):
        """What `snek status --json` writes of the two crates, with these keys of `a`."""
        a = {"crate": "rattle/a", "target": "mir", "status": "proven"} | changed
        return [a, {"crate": "rattle/a", "target": "trial", "status": "trial"}, {"crate": "rattle/deep/low", "target": "mir", "status": "proven"}]

    def test_status_of_what_is_proven(self):
        self.assertEqual(self.run_on({}, status=self.standings())[0], "")
        for status in ("stale", "unproved", "unknown", "trial", "failed", "tested", "answered", "wrong"):
            self.refuses({}, "rattle/a/README.md:6", "`a`", f"is `{status}`", status=self.standings(status=status))
        self.refuses({}, "`a`", "is `missing`", status=self.standings(target="linux"))
        self.refuses({}, "`low`", "is `missing`", status=self.standings()[:2])
        self.refuses({}, "there twice", status=self.standings() + self.standings()[:1])
        self.refuses(
            {},
            "status is from an unverified runner",
            "unverified (x86-64 rust override)",
            status={"runner_warning": "unverified (x86-64 rust override)", "crates": []},
        )
        for text in (
            "",
            "{}x",
            '{"ok": false}',
            '{"runner_warning": "", "crates": []}',
            '{"runner_warning": "   ", "crates": []}',
            '{"runner_warning": 123, "crates": []}',
            '{"runner_warning": "warning", "crates": {}}',
            '{"runner_warning": "warning", "crates": [], "extra": true}',
            '""',
            '"abc"',
            "123",
            "null",
            "{}",
            "[1]",
            '[{"crate": "rattle/a"}]',
        ):
            self.refuses({}, "isn't what `snek status --json` writes", status=text)
        # A row that claims no proof needs none.
        tested = {"rattle/a/mir/rpkg.sha256": None} | self.page("| `a` ends | **Tested** |\n| `low` ends | **Proven** |")
        self.assertEqual(self.run_on(tested, status=self.standings(status="unproved"))[0], "")

    def test_status_of_what_is_conditional(self):
        reasons = "takes\n\naxiom raw::one, of the symbol `one`\n    // Why: it is.\n    pub fn one();\n"
        bare = reasons.replace("    // Why: it is.\n", "")
        row = "| `a` ends | **Proven**, if [these]({}) hold |\n| `low` ends | **Proven** |"

        def conditional(text, **changed):
            it = {"status": "conditional", "foreign": ["raw"], "axioms": ["raw::one"], "list": hashlib.sha256(text.encode()).hexdigest()}
            it = {key: value for key, value in (it | changed).items() if value is not None}
            return self.standings(**it)

        def given(file):
            return {f"rattle/a/{file}": reasons} | self.page(row.format(file))

        # A verdict's own list has no reasons in it, and that of C's functions is the file as it is.
        self.assertEqual(self.run_on(given("imports.axioms"), status=conditional(reasons))[0], "")
        self.assertEqual(self.run_on(given("a.verdict.axioms"), status=conditional(bare))[0], "")
        self.refuses(given("imports.axioms"), "exactly those", status=conditional(bare))
        self.refuses(given("a.verdict.axioms"), "exactly those", status=conditional(reasons))
        self.refuses(given("imports.axioms"), "on 2 axioms", "exactly those", status=conditional(reasons, axioms=["raw::one", "raw::two"]))
        # It is `conditional`, and the row links nothing.
        self.refuses({}, "rattle/a/README.md:6", "exactly those", status=conditional(reasons))
        # A library has no list.
        library = {"list": None, "axioms": None}
        self.assertEqual(self.run_on(given("imports.axioms"), status=conditional("", **library))[0], "")
        self.refuses({}, "`conditional` on raw", status=conditional("", **library))
        self.refuses(given("imports.axioms"), "on other,", status=conditional("", **library, foreign=["other", "raw"]))
        self.refuses(given("imports.axioms"), "nothing named", status=conditional("", **(library | {"foreign": None})))
        # Axioms that no proof takes any more.
        self.refuses(given("imports.axioms"), "is `proven`, but has rattle/a/imports.axioms", status=self.standings())

    def test_the_anchors_of_github(self):
        text = "# `a_b` [c](d), e's?\n## Twice\n```\n# No\n```\n## Twice\n### `#[total]`\n"
        self.assertEqual(catalog.slugs(text), {"a_b-c-es", "twice", "twice-1", "total"})


if __name__ == "__main__":
    unittest.main()
