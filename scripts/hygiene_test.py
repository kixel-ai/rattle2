"""Exercise the gate against a Git tree, including staged and untracked changes."""

import tempfile
import unittest
from contextlib import chdir
from pathlib import Path

if __package__:
    from .hygiene import check, git
else:
    from hygiene import check, git


def write(name, text=""):
    path = Path(name)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


class Hygiene(unittest.TestCase):
    def setUp(self):
        self.enterContext(chdir(self.enterContext(tempfile.TemporaryDirectory())))
        git("init", "-q")
        write("snek.toml", '[upstream.old.pins]\na = "abc"')
        write("mir2llvm-tv/coverage.toml", 'shadow-exempt = ["rattle/old"]')
        write("rattle/old/snek.toml", "[oracle]")
        write("rattle/old/src/lib.rt", "#![dialect(Rust)]")
        write("rattle/clock/snek.toml")
        write("rattle/fanout/snek.toml", 'deps = ["clock"]')
        write("parity/old/Cargo.toml", "[workspace]")
        git("add", ".")
        self.base = git("write-tree").strip()

    def test_graduation(self):
        check(self.base)
        git("rm", "-qrf", "parity/old", "rattle/old")
        with self.assertRaisesRegex(ValueError, "missing shadow-exempt crate rattle/old"):
            check(self.base)
        write("mir2llvm-tv/coverage.toml")
        write("snek.toml")
        check(self.base)

    def test_new_crate(self):
        name = "rattle/unfamiliar/snek.toml"
        write("rattle/unfamiliar/src/lib.rt")
        with self.assertRaisesRegex(ValueError, "missing rattle/unfamiliar/snek.toml"):
            check(self.base)
        write(name, "deps = []")
        with self.assertRaisesRegex(ValueError, "shadow ports.*unfamiliar"):
            check(self.base)
        write(name, "# permanent: fixture")
        git("add", name)
        check(self.base)
        write(name, "# permanent: fixture\n[oracle]")
        with self.assertRaisesRegex(ValueError, "new oracle.*unfamiliar"):
            check(self.base)

    def test_generated_bindings_inherit_the_source_role(self):
        name = "rattle/clock_py/snek.toml"

        def glue(source):
            write(name, f'generated = {{ from = "{source}", lang = "python" }}')
            check(self.base)

        with self.assertRaisesRegex(ValueError, "shadow ports.*fanout"):
            glue("fanout")
        write("rattle/clock/snek.toml", "# permanent: fixture")
        glue("clock")
        write("api/library.toml", 'name = "api"\n[[crates]]\ncrate = "clock"')
        glue("api")
        write("api/library.toml", 'name = "api"\n[[crates]]\ncrate = "clock"\n[[crates]]\ncrate = "fanout"')
        with self.assertRaisesRegex(ValueError, "shadow ports.*fanout"):
            glue("api")
        with self.assertRaisesRegex(ValueError, "missing source gone"):
            glue("gone")
        with self.assertRaisesRegex(ValueError, "permanent source.*old"):
            glue("old")
        write("api/library.toml", 'name = "api"\n[[crates]]\ncrate = "old"')
        with self.assertRaisesRegex(ValueError, "permanent source.*old"):
            glue("api")
        with self.assertRaisesRegex(ValueError, "shadow ports.*unmarked"):
            write("rattle/unmarked/snek.toml", "deps = []")
            glue("unmarked")

    def test_parity(self):
        for name in ("parity/new/Cargo.toml", "parity/old/nested/Cargo.toml", "parity/new/run.sh"):
            write(name, "[workspace]" if name.endswith(".toml") else "true")
            with self.assertRaisesRegex(ValueError, f"new parity workspace at {name}"):
                check(self.base)
            Path(name).unlink()

    def test_each_signal_shrinks_independently(self):
        for name, text, error in [
            ("snek.toml", "[upstream.new]", "new upstream entry new"),
            ("snek.toml", '[upstream.old.pins]\nb = "abc"', "new pin entry old.b"),
            ("rattle/clock/snek.toml", "[oracle]", "new oracle at rattle/clock"),
            ("mir2llvm-tv/coverage.toml", 'shadow-exempt = ["rattle/clock"]', "new shadow-exempt entry rattle/clock"),
            ("rattle/clock/src/lib.rt", "#! [ dialect ( Rust ) ]", "new Rust dialect at rattle/clock"),
        ]:
            with self.subTest(name=name):
                write(name, text)
                with self.assertRaisesRegex(ValueError, error):
                    check(self.base)
                Path(name).unlink()
                git("checkout-index", "-a")


if __name__ == "__main__":
    unittest.main()
