"""That a pass counts wherever nothing that it depends on differs, and nowhere else."""

import subprocess
import sys
import tempfile
import unittest
from dataclasses import replace
from pathlib import Path

import gate
from run import Target


class Settings(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()
        self.home = self.root / "home/me/.cargo"
        self.write(self.home, "home")

    def write(self, folder, text):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "config.toml").write_text(text)

    def read(self, checkout, home=None):
        (self.root / checkout).mkdir(parents=True, exist_ok=True)
        return [it.read_text() for it in gate.cargo_configs(home or self.home, self.root / checkout)]

    def test_a_checkout_below_the_home_reads_the_same_as_another(self):
        self.assertEqual(self.read("home/me/work/one"), ["home"])
        self.assertEqual(self.read("scratch/one"), ["home"])
        link = self.root / "link"
        link.symlink_to(self.home)
        self.assertEqual(self.read("home/me/work/one", link), ["home"])

    def test_a_file_that_only_one_checkout_reads_makes_them_differ(self):
        self.write(self.root / "scratch/.cargo", "scratch")
        self.write(self.root / "scratch/one/.cargo", "own")
        self.assertEqual(self.read("scratch/one"), ["home", "own", "scratch"])
        # The same text in another place can still mean something else.
        self.write(self.root / "scratch/.cargo", "home")
        self.assertEqual(self.read("scratch/two"), ["home", "home"])


class Targets(unittest.TestCase):
    def test_only_how_it_tests_is_in_its_settings(self):
        target = Target(environment={"b": "1", "a": "2"})
        for same in [{"without": frozenset("ab")}, {"only": ("a",)}, {"listed": "a", "is_chosen": True}, {"refuses": "a"}]:
            self.assertEqual(replace(target, **same).settings(), target.settings())
        for other in [{"arguments": ("a",)}, {"environment": {"a": "2"}}, {"runner": "a"}, {"select": ("--lib",)}, {"runtime": ""}]:
            self.assertNotEqual(replace(target, **other).settings(), target.settings())

    def test_two_runs_agree_on_all_settings(self):
        script = "import gate; print([it.settings() for it in gate.TARGETS.values()])"
        command = [sys.executable, "-c", script]
        said = {
            subprocess.run(command, cwd=Path(__file__).parent, env={"PYTHONHASHSEED": seed}, check=True, capture_output=True).stdout
            for seed in ["1", "2", "3"]
        }
        self.assertEqual(len(said), 1)


if __name__ == "__main__":
    unittest.main()
