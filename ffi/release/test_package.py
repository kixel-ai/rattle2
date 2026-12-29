#!/usr/bin/env python3
"""Focused checks for the release builder's fail-closed and reproducible parts."""

import email
import importlib.util
import io
import json
from pathlib import Path
import plistlib
import struct
import sys
import tarfile
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock
from xml.etree import ElementTree
import zipfile


HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("ffi_release_package", HERE / "package.py")
assert SPEC and SPEC.loader
PACKAGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PACKAGE)
COMMIT = "a" * 40
ARGS = SimpleNamespace(name="demo", version="1.0.0", license="MIT OR Apache-2.0", repository="https://example.com/owner/demo")


class PackageTests(unittest.TestCase):
    def test_timestamped_archive_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.tar.gz"
            with path.open("wb") as stream:
                import gzip

                with gzip.GzipFile(fileobj=stream, mode="wb", mtime=0) as compressed:
                    with tarfile.open(fileobj=compressed, mode="w") as archive:
                        item = tarfile.TarInfo("file")
                        item.size = 1
                        item.mtime = 1
                        archive.addfile(item, io.BytesIO(b"x"))
            with self.assertRaises(SystemExit):
                PACKAGE.verify_tar(path)

    def attested(self, root, name="linux-x64/libdemo_c.a", **changed):
        """A folder with one library, as `snek ffi pack` leaves it."""
        library = root / name
        library.parent.mkdir(parents=True, exist_ok=True)
        library.write_bytes(b"archive")
        said = {"source_commit": COMMIT, "crate": "demo_c", "mir": "m", "files": {name: PACKAGE.digest(library)}}
        (root / "snek-ffi.json").write_text(json.dumps({**said, **changed}))
        return library

    def test_missing_exported_symbol_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.attested(root)
            headers = root / "include"
            headers.mkdir()
            (headers / "demo.h").write_text("void demo_required(void);\n")
            for listing, is_there in [("00000000 T another\n", False), ("00000000 T _demo_required\n", True)]:
                completed = mock.Mock(returncode=0, stdout=listing, stderr="")
                with mock.patch.object(PACKAGE.shutil, "which", return_value="llvm-nm"), mock.patch.object(
                    PACKAGE.subprocess, "run", return_value=completed
                ) as run:
                    if is_there:
                        PACKAGE.verify_native(root, COMMIT, {"demo_c": "m"}, headers)
                    else:
                        with self.assertRaisesRegex(SystemExit, "missing exported symbol demo_required"):
                            PACKAGE.verify_native(root, COMMIT, {"demo_c": "m"}, headers)
                    # What the library only calls is no export.
                    self.assertIn("--defined-only", run.call_args.args[0])

    def test_stale_library_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            check = lambda: PACKAGE.verify_native(root, COMMIT, {"demo_c": "m"}, None)
            self.attested(root)
            check()
            self.attested(root, source_commit="b" * 40)
            with self.assertRaisesRegex(SystemExit, "came from source commit"):
                check()
            self.attested(root, mir="another")
            with self.assertRaisesRegex(SystemExit, "came from other MIR"):
                check()
            self.attested(root).write_bytes(b"an older one")
            with self.assertRaisesRegex(SystemExit, "isn't the one that was built"):
                check()
            (root / "snek-ffi.json").unlink()
            with self.assertRaisesRegex(SystemExit, "has no snek-ffi.json"):
                check()

    def test_stale_library_never_gets_into_a_wheel(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, mir = root / "source", root / "rpkg.sha256"
            source.mkdir()
            (source / "Cargo.toml").write_text(
                '[package]\nname = "demo"\nversion = "1.0.0"\nlicense = "MIT"\nrepository = "https://example.com/owner/demo"\n'
            )
            mir.write_text("mir")
            for abi in ("abi3", "abi3t"):
                name = "linux-x64/libdemo_py.so"
                self.attested(root / "libraries/python" / abi, name, crate="demo_py", mir=PACKAGE.digest(mir))
            command = f"package.py --source {source} --bindings {root} --libraries {root}/libraries --out {root}/out --name demo"
            command += f" --version 1.0.0 --commit {COMMIT} --rattle-commit 12345678 --mir demo_py={mir} --lang python"
            (root / "libraries/python/abi3t/linux-x64/libdemo_py.so").write_bytes(b"an older one")
            with mock.patch.object(sys, "argv", command.split()):
                with self.assertRaisesRegex(SystemExit, "isn't the one that was built"):
                    PACKAGE.main()
            self.assertEqual(list((root / "out").glob("*.whl")), [])

    def test_xcframework_names_what_it_has(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "include/snek").mkdir(parents=True)
            for name in ("demo.h", "demo.hpp", "snek/std.h"):
                (root / "include" / name).write_text(name)
            for target in ("mac-arm64", "mac-x64", "ios-arm64", "ios-simulator-arm64"):
                library = root / "libraries" / target / "libdemo_c.a"
                library.parent.mkdir(parents=True)
                library.write_text(target)
            entries, targets = PACKAGE.xcframework(ARGS, root, root / "libraries")
            self.assertEqual(targets, ["ios-arm64", "ios-simulator-arm64", "mac-arm64", "mac-x64"])
            slices = plistlib.loads(entries["Info.plist"])["AvailableLibraries"]
            self.assertEqual(len(slices), 3)
            for it in slices:
                folder = it["LibraryIdentifier"]
                self.assertIn(f"{folder}/{it['LibraryPath']}", entries)
                headers = f"{folder}/{it['HeadersPath']}/C_demo"
                self.assertIn('header "demo.h"', entries[f"{headers}/module.modulemap"].decode())
                self.assertIn(f"{headers}/demo.h", entries)
                self.assertIn(f"{headers}/snek/std.h", entries)
                self.assertNotIn(f"{headers}/demo.hpp", entries)
            both = entries["macos-arm64_x86_64/libdemo.a"]
            for i, wanted in enumerate((b"mac-arm64", b"mac-x64")):
                at, size = struct.unpack_from(">II", both, 8 + 20 * i + 8)
                self.assertEqual(both[at : at + size], wanted)

    def test_archive_bytes_are_reproducible(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            first = root / "one.tar.gz"
            second = root / "two.tar.gz"
            entries = {"b": b"2", "a": b"1"}
            PACKAGE.tar_write(first, entries)
            PACKAGE.tar_write(second, entries)
            self.assertEqual(first.read_bytes(), second.read_bytes())

    def test_macos_wheel_uses_importable_extension_suffix(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binding = root / "bindings"
            package = binding / "python" / "demo"
            package.mkdir(parents=True)
            (package / "__init__.py").write_text("from ._native import value\n")
            target = root / "libraries" / "mac-arm64"
            target.mkdir(parents=True)
            (target / "libdemo_py.dylib").write_bytes(b"native")
            out = root / "out"
            args = ARGS
            PACKAGE.wheel(
                out,
                args,
                {"schema": 1, "name": "demo", "version": "1.0.0"},
                binding,
                target,
                "cp311-abi3",
                "mac-arm64",
            )
            archive = next(out.glob("*.whl"))
            with zipfile.ZipFile(archive) as value:
                names = value.namelist()
                self.assertIn("demo/_native.abi3.so", names)
                self.assertNotIn("demo/_native.abi3.dylib", names)

    def test_npm_archive_has_a_single_package_root(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binding = root / "bindings" / "node"
            binding.mkdir(parents=True)
            source = (HERE / "../../snek-ffi/src/native/node.mjs").read_text()
            (binding / "index.mjs").write_text(source.replace("NAME", "demo"))
            (binding / "index.d.ts").write_text("export {};\n")
            libraries = root / "libraries" / "linux-x64"
            libraries.mkdir(parents=True)
            (libraries / "demo.node").write_bytes(b"addon")
            out = root / "out"
            args = ARGS
            PACKAGE.npm(
                out,
                args,
                {"schema": 1, "name": "demo", "version": "1.0.0"},
                root / "bindings",
                root / "libraries",
                False,
            )
            archive = next(out.glob("*.tgz"))
            with tarfile.open(archive, "r:gz") as value:
                names = [item.name for item in value.getmembers()]
                self.assertTrue(names)
                self.assertTrue(all(name.startswith("package/") for name in names))
                self.assertIn("package/package.json", names)
                self.assertIn("package/libs/linux-x64/demo.node", names)
                index = value.extractfile("package/index.mjs").read().decode()
                self.assertIn("get(`./libs/${target}/demo.node`)", index)
            (binding / "index.mjs").write_text("export {};\n")
            with self.assertRaisesRegex(SystemExit, "doesn't load its addon"):
                PACKAGE.npm(out, args, {}, root / "bindings", root / "libraries", False)

    def test_license_and_repository_are_the_workspaces_if_the_crate_has_none(self):
        workspace = '[workspace.package]\nlicense = "MIT"\nrepository = "https://example.com/owner/demo"\n'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "demo").mkdir()
            (root / "demo/Cargo.toml").write_text('[package]\nname = "demo"\nversion = "1.0.0"\nlicense.workspace = true\n')
            # Without `tomllib`, as Python 3.9 has none.
            for modules in ({}, {"tomllib": None}):
                with self.subTest(modules=modules), mock.patch.dict(sys.modules, modules):
                    (root / "Cargo.toml").write_text(workspace)
                    facts = PACKAGE.cargo_facts(root / "demo")
                    self.assertEqual((facts["license"], facts["repository"]), ("MIT", "https://example.com/owner/demo"))
                    (root / "Cargo.toml").write_text('[workspace.package]\nlicense = "MIT"\n')
                    with self.assertRaisesRegex(SystemExit, "has a repository"):
                        PACKAGE.cargo_facts(root / "demo")

    def test_each_npm_package_has_its_own_name_and_says_where_it_is_from(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = (HERE / "../../snek-ffi/src/native/node.mjs").read_text().replace("NAME", "demo")
            for kind in ("node", "web"):
                (root / kind).mkdir()
                (root / kind / "index.mjs").write_text(source)
            names = {}
            for kind in ("node", "web"):
                file = PACKAGE.npm(root, ARGS, {}, root, root / "libraries", kind == "web")
                with tarfile.open(root / file) as value:
                    package = json.load(value.extractfile("package/package.json"))
                self.assertEqual(file, f"{package['name']}-1.0.0.tgz")
                self.assertEqual(package["license"], ARGS.license)
                self.assertEqual(package["repository"], {"type": "git", "url": "git+https://example.com/owner/demo.git"})
                names[kind] = package["name"]
            self.assertEqual(names, {"node": "demo", "web": "demo-web"})

    def test_pom_has_what_maven_central_asks_for(self):
        pom = ElementTree.fromstring(PACKAGE.pom(ARGS, ""))
        get = lambda path: [it.text for it in pom.findall(path, {"": "http://maven.apache.org/POM/4.0.0"})]
        self.assertEqual(get("licenses/license/name"), ["MIT", "Apache-2.0"])
        self.assertEqual(get("licenses/license/url")[1], "https://spdx.org/licenses/Apache-2.0.html")
        self.assertEqual(get("scm/url"), [ARGS.repository])
        self.assertEqual(get("developers/developer/organizationUrl"), ["https://example.com/owner"])
        for path in ("name", "description", "url", "scm/connection"):
            self.assertTrue(get(path)[0], path)

    def test_sdist_says_the_same_as_a_wheel(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "python/demo").mkdir(parents=True)
            (root / "python/demo/__init__.py").write_text("")
            (root / "libraries/abi3/linux-x64").mkdir(parents=True)
            (root / "libraries/abi3/linux-x64/libdemo_py.so").write_bytes(b"native")
            wheel = PACKAGE.wheel(root, ARGS, {}, root, root / "libraries/abi3/linux-x64", "cp311-abi3", "linux-x64")
            with zipfile.ZipFile(root / wheel) as value:
                metadata = value.read("demo-1.0.0.dist-info/METADATA")
            with tarfile.open(root / PACKAGE.sdist(root, ARGS, {}, root, root / "libraries")) as value:
                self.assertEqual(value.extractfile("demo-1.0.0/PKG-INFO").read(), metadata)
            said = email.message_from_bytes(metadata)
            self.assertEqual((said["Name"], said["Version"], said["License-Expression"]), ("demo", "1.0.0", ARGS.license))

    def test_package_names_no_glue_of_another_language(self):
        info = {"mir": {"demo": "1", "demo_c": "2", "demo_py": "3", "demo_node": "4"}}
        for language, wanted in {
            "go": ["demo", "demo_c"],
            "python": ["demo", "demo_py"],
            "web": ["demo"],
        }.items():
            self.assertEqual(list(PACKAGE.of_language(info, "demo", language)["mir"]), wanted)


if __name__ == "__main__":
    unittest.main()
