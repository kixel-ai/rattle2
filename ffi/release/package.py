#!/usr/bin/env python3
"""Build deterministic, local FFI release artifacts.

The command is intentionally offline.  It consumes the files produced by ``snek ffi`` and the
native libraries produced by ``snek c``, with what ``snek ffi pack`` attests of them.  Every output
contains an attestation, and archive timestamps are fixed.  ``reproduce.sh`` compares the artifacts of
two checkouts.
"""

from __future__ import annotations

import argparse
import base64
import csv
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import plistlib
import re
import shutil
import struct
import subprocess
import tarfile
import zipfile

EPOCH = 0
LANGUAGES = ("python", "swift", "kotlin", "c", "cpp", "go", "node", "web")
# Where ``snek ffi pack`` has the libraries of each language.
LIBRARIES = {
    "c": "c",
    "cpp": "c",
    "go": "c",
    "swift": "c",
    "python": "python",
    "kotlin": "kotlin",
    "node": "node",
}
DESKTOP = ("linux-x64", "linux-arm64", "mac-x64", "mac-arm64", "windows-x64", "windows-arm64")


def fail(message: str) -> "NoReturn":
    raise SystemExit(message)


def digest(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1 << 20), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def files(root: Path) -> list[tuple[str, Path]]:
    if not root.is_dir():
        return []
    return sorted(
        (str(path.relative_to(root)).replace(os.sep, "/"), path)
        for path in root.rglob("*")
        if path.is_file() and ".git" not in path.parts and not path.name.endswith(".log")
    )


def cargo_tables(manifest: Path) -> dict[str, dict[str, object]]:
    """The `[package]` and the `[workspace.package]` of a Cargo.toml."""
    try:
        import tomllib
    except ImportError:
        # The builder is also used on the macOS host that ships Python 3.9.  The package fields
        # we need are simple strings, so keep this fallback independent of a third-party TOML
        # module.
        tables: dict[str, dict[str, object]] = {}
        table = None
        for line in manifest.read_text().splitlines():
            stripped = line.strip()
            if stripped.startswith("["):
                name = stripped.strip("[]")
                table = tables.setdefault(name, {}) if name in ("package", "workspace.package") else None
                continue
            if table is None or "=" not in stripped:
                continue
            key, raw = (part.strip() for part in stripped.split("=", 1))
            if raw.startswith('"') and raw.endswith('"'):
                table[key] = raw[1:-1]
        return tables
    with manifest.open("rb") as stream:
        value = tomllib.load(stream)
    found = {"package": value.get("package"), "workspace.package": value.get("workspace", {}).get("package")}
    return {name: table for name, table in found.items() if isinstance(table, dict)}


def cargo_facts(source: Path) -> dict[str, str]:
    manifest = source / "Cargo.toml"
    if not manifest.is_file():
        fail(f"{manifest} does not exist")
    package = cargo_tables(manifest).get("package")
    if package is None:
        fail(f"{manifest} has no [package] table")
    name = package.get("name")
    version = package.get("version")
    if not isinstance(name, str) or not isinstance(version, str):
        fail(f"{manifest} has no package name and version")
    facts = {"cargo_name": name, "cargo_version": version}
    # The crates that `snek rs` writes don't have these, which are then those of the workspace.
    tables = [package]
    for folder in [source, *source.resolve().parents]:
        above = folder / "Cargo.toml"
        workspace = cargo_tables(above).get("workspace.package") if above.is_file() else None
        if workspace is not None:
            tables.append(workspace)
            break
    for key in ("license", "repository"):
        value = next((table[key] for table in tables if isinstance(table.get(key), str)), None)
        if value is None:
            fail(f"neither {manifest} nor its workspace has a {key}, which registries ask for")
        facts[key] = value
    if not re.fullmatch(r"https://[^/\s]+/[^/\s]+/[^/\s]+", facts["repository"]):
        fail(f"the repository {facts['repository']} isn't an https://HOST/OWNER/NAME")
    return facts


def mir_hashes(requested: list[str]) -> dict[str, str]:
    hashes: dict[str, str] = {}
    for item in requested:
        name, separator, raw_path = item.partition("=")
        if not separator or not name or not raw_path:
            fail(f"invalid --mir {item!r}, expected CRATE=PATH")
        path = Path(raw_path)
        if not path.is_file():
            fail(f"committed MIR digest {path} does not exist")
        hashes[name] = digest(path)
    return dict(sorted(hashes.items()))


def metadata(args: argparse.Namespace, facts: dict[str, str], hashes: dict[str, str]) -> dict[str, object]:
    return {
        "schema": 1,
        "name": args.name,
        "version": args.version,
        "cargo_name": facts["cargo_name"],
        "source_commit": args.commit,
        "mir": hashes,
        "rattle_commit": args.rattle_commit,
        "proof": "Rattle proves the MIR. Translation, native code, packaging layouts and generated bindings are tested.",
    }


# How the crate of glue ends that the libraries of a language are of. The web's has none.
GLUE = {"c": "c", "cpp": "c", "go": "c", "swift": "c", "python": "py", "kotlin": "kt", "node": "node"}


def of_language(info: dict[str, object], name: str, language: str) -> dict[str, object]:
    """Without the glue of other languages, so that a package has the same bytes whichever others are packed with it."""
    others = {f"{name}_{glue}" for glue in GLUE.values()} - {f"{name}_{GLUE.get(language)}"}
    return {**info, "mir": {crate: mir for crate, mir in info["mir"].items() if crate not in others}}


def stamp(info: dict[str, object]) -> bytes:
    return (json.dumps(info, sort_keys=True, separators=(",", ":")) + "\n").encode()


def native_files(root: Path) -> list[tuple[str, Path]]:
    allowed = {".a", ".so", ".dylib", ".dll", ".lib", ".node", ".pyd"}
    return [
        (relative, path)
        for relative, path in files(root)
        if path.suffix in allowed and "work" not in PurePosixPath(relative).parts
    ]


def native_entries(root: Path, prefix: str = "") -> dict[str, bytes]:
    return {f"{prefix}{relative}": path.read_bytes() for relative, path in native_files(root)}


def verify_native(root: Path, commit: str, hashes: dict[str, str], headers: Path | None) -> None:
    """Refuses libraries that aren't those that ``snek ffi pack`` built of this commit and MIR, or that lack a function of the headers."""
    libraries = native_files(root)
    if not libraries:
        fail(f"no native library was built in {root}")
    attestation = root / "snek-ffi.json"
    if not attestation.is_file():
        fail(f"{root} has no snek-ffi.json that says what its libraries are of")
    said = json.loads(attestation.read_text())
    if said["source_commit"] != commit:
        fail(f"native library {root} came from source commit {said['source_commit']}, expected {commit}")
    if said["mir"] != hashes.get(said["crate"]):
        fail(f"native library {root} came from other MIR of {said['crate']}")
    for relative, path in libraries:
        if said["files"].get(relative) != digest(path):
            fail(f"native library {path} isn't the one that was built")
    if headers is None:
        return
    nm = shutil.which("llvm-nm")
    if nm is None:
        fail("cannot verify exported symbols without llvm-nm")
    symbols = required_symbols(headers)
    if not symbols:
        fail(f"{headers} declares no function")
    for _, library in libraries:
        if library.name.endswith(".dll.lib"):
            continue
        # A DLL has an export table, and no symbols.
        listing = [nm, "-g", "--defined-only", str(library)]
        if library.suffix == ".dll":
            listing = ["llvm-readobj", "--coff-exports", str(library)]
        output = subprocess.run(listing, capture_output=True, text=True, check=False)
        if output.returncode != 0:
            fail(f"cannot inspect native library {library}: {output.stderr.strip()}")
        exported = {line.rsplit(None, 1)[-1].lstrip("_") for line in output.stdout.splitlines() if line.strip()}
        missing = sorted(symbols - exported)
        if missing:
            fail(f"native library {library} is missing exported symbol {missing[0]}")


def required_symbols(headers: Path) -> set[str]:
    result: set[str] = set()
    for _, path in files(headers):
        if path.suffix != ".h":
            continue
        if path.name == "std.h" or path.name == "std.hpp":
            continue
        text = re.sub(r"/\*.*?\*/", "", path.read_text(errors="replace"), flags=re.DOTALL)
        text = re.sub(r"//[^\n]*", "", text)
        prefix = path.stem + "_"
        text = "\n".join(
            line
            for line in text.splitlines()
            if not line.lstrip().startswith(("#", "static")) and "=" not in line
        )
        for match in re.finditer(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(", text):
            name = match.group(1)
            if name.startswith(prefix) and name not in {"if", "for", "while", "switch", "sizeof", "static", "inline"}:
                result.add(name)
    return result


def zip_write(path: Path, entries: dict[str, bytes]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in sorted(entries):
            info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            archive.writestr(info, entries[name])
    verify_zip(path)


def tar_write(path: Path, entries: dict[str, bytes]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("wb") as raw:
        import gzip

        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=EPOCH) as compressed:
            with tarfile.open(fileobj=compressed, mode="w", format=tarfile.PAX_FORMAT) as archive:
                for name in sorted(entries):
                    data = entries[name]
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    info.mtime = EPOCH
                    info.mode = 0o644
                    archive.addfile(info, io.BytesIO(data))
    verify_tar(path)


def verify_zip(path: Path) -> None:
    with zipfile.ZipFile(path) as archive:
        for info in archive.infolist():
            if info.date_time != (1980, 1, 1, 0, 0, 0):
                fail(f"archive {path} contains a timestamp in {info.filename}")


def verify_tar(path: Path) -> None:
    with tarfile.open(path, "r:gz") as archive:
        for info in archive.getmembers():
            if info.mtime != EPOCH:
                fail(f"archive {path} contains a timestamp in {info.name}")


def directory_entries(root: Path, prefix: str = "") -> dict[str, bytes]:
    result: dict[str, bytes] = {}
    for relative, path in files(root):
        result[f"{prefix}{relative}"] = path.read_bytes()
    return result


def attested(info: dict[str, object], libraries: Path) -> dict[str, object]:
    """With the targets that the package has a library for, as a run with ``--target`` lacks some."""
    return {**info, "targets": sorted({relative.split("/")[0] for relative, _ in native_files(libraries)})}


def package_info(info: dict[str, object], files_: dict[str, bytes]) -> bytes:
    value = dict(info)
    value["files"] = {name: hashlib.sha256(data).hexdigest() for name, data in sorted(files_.items())}
    return stamp(value)


PYTHON_PLATFORMS = {
    "linux-x64": "manylinux_2_28_x86_64",
    "linux-arm64": "manylinux_2_28_aarch64",
    "mac-x64": "macosx_13_0_x86_64",
    "mac-arm64": "macosx_13_0_arm64",
    "windows-x64": "win_amd64",
    "windows-arm64": "win_arm64",
}


def core_metadata(args: argparse.Namespace) -> bytes:
    """The METADATA of a wheel and the PKG-INFO of an sdist, which PyPI wants to agree."""
    return (
        f"Metadata-Version: 2.4\nName: {args.name}\nVersion: {args.version}\nSummary: The functions of {args.name} for Python\n"
        f"License-Expression: {args.license}\nProject-URL: Repository, {args.repository}\nRequires-Python: >=3.11\n"
    ).encode()


def wheel(
    out: Path,
    args: argparse.Namespace,
    info: dict[str, object],
    binding: Path,
    libraries: Path,
    abi: str,
    target: str,
) -> str:
    entries = directory_entries(binding / "python", "")
    package = str(args.name).replace("-", "_")
    entries[f"{package}/py.typed"] = b""
    candidates = [
        path
        for _, path in native_files(libraries)
        if path.suffix in {".so", ".dylib", ".pyd"}
    ]
    if len(candidates) != 1:
        fail(f"{libraries} has not one Python extension")
    extension = candidates[0]
    extension_name = (
        "_native"
        if target.startswith("windows-")
        else "_native.abi3t" if abi.startswith("cp315") else "_native.abi3"
    )
    extension_suffix = ".pyd" if extension.suffix == ".pyd" else ".so"
    entries[f"{package}/{extension_name}{extension_suffix}"] = extension.read_bytes()
    dist = f"{package}-{args.version}.dist-info"
    entries[f"{dist}/METADATA"] = core_metadata(args)
    entries[f"{dist}/WHEEL"] = (
        "Wheel-Version: 1.0\nGenerator: snek-ffi\nRoot-Is-Purelib: false\n"
        f"Tag: {abi}-{PYTHON_PLATFORMS[target]}\n"
    ).encode()
    entries[f"{dist}/snek-ffi.json"] = package_info({**info, "targets": [target]}, entries)
    record = "".join(
        f"{name},sha256={base64.urlsafe_b64encode(hashlib.sha256(data).digest()).decode().rstrip('=')},{len(data)}\n"
        for name, data in sorted(entries.items())
    ) + f"{dist}/RECORD,,\n"
    entries[f"{dist}/RECORD"] = record.encode()
    name = f"{args.name}-{args.version}-{abi}-{PYTHON_PLATFORMS[target]}.whl"
    zip_write(out / name, entries)
    return name


def python_wheels(
    out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path
) -> list[str]:
    result = []
    for abi, tag in [("cp311-abi3", "abi3"), ("cp315-abi3t", "abi3t")]:
        root = libraries / tag
        if not root.is_dir():
            fail(f"no Python {tag} libraries were built in {root}")
        for target, platform_tag in PYTHON_PLATFORMS.items():
            library = root / target
            if library.is_dir():
                result.append(wheel(out, args, info, binding, library, abi, target))
    if not result:
        fail(f"no Python target libraries were built in {libraries}")
    return result


def sdist(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path) -> str:
    root = f"{args.name}-{args.version}"
    entries: dict[str, bytes] = {}
    for relative, path in files(binding / "python"):
        entries[f"{root}/{relative}"] = path.read_bytes()
    entries[f"{root}/PKG-INFO"] = core_metadata(args)
    # What the PKG-INFO says too, as a wheel of the sdist takes it from here. Older setuptools don't know such a `license`.
    entries[f"{root}/pyproject.toml"] = (
        "[build-system]\nrequires = [\"setuptools>=77\"]\nbuild-backend = \"setuptools.build_meta\"\n\n"
        "[project]\n"
        f"name = \"{args.name}\"\nversion = \"{args.version}\"\n"
        f"description = \"The functions of {args.name} for Python\"\n"
        f"license = \"{args.license}\"\n"
        "requires-python = \">=3.11\"\n\n"
        f"[project.urls]\nRepository = \"{args.repository}\"\n"
    ).encode()
    entries[f"{root}/setup.py"] = (
        "from pathlib import Path\n"
        "import platform\n"
        "import shutil\n"
        "import sys\n"
        "from setuptools import Distribution, find_packages, setup\n\n"
        "# It has a library of one platform, which setuptools only expects of a package that it compiles.\n"
        "class Native(Distribution):\n"
        "    def has_ext_modules(self):\n"
        "        return True\n\n"
        "root = Path(__file__).parent\n"
        f"name = {args.name.replace('-', '_')!r}\n"
        "machine = platform.machine().lower()\n"
        "if sys.platform == 'darwin': target = 'mac-arm64' if machine in ('arm64', 'aarch64') else 'mac-x64'\n"
        "elif sys.platform == 'win32': target = 'windows-arm64' if machine in ('arm64', 'aarch64') else 'windows-x64'\n"
        "else: target = 'linux-arm64' if machine in ('arm64', 'aarch64') else 'linux-x64'\n"
        "abi = 'abi3t' if getattr(sys, '_is_gil_enabled', lambda: True)() is False else 'abi3'\n"
        "source = next((p for p in (root / 'lib' / abi / target).iterdir() if p.suffix in ('.so', '.dylib', '.pyd')), None)\n"
        "if source is None: raise RuntimeError(f'no native library for {abi}/{target}')\n"
        "package = root / name\n"
        "package.mkdir(exist_ok=True)\n"
        "suffix = '.pyd' if target.startswith('windows-') else '.so'\n"
        "shutil.copyfile(source, package / f'_native{suffix}')\n"
        f"setup(distclass=Native, name=name, version={args.version!r}, packages=find_packages(), package_data={{name: ['_native.*', 'py.typed']}})\n"
    ).encode()
    for relative, path in native_files(libraries):
        if path.suffix in {".so", ".dylib", ".pyd"}:
            entries[f"{root}/lib/{relative}"] = path.read_bytes()
    entries[f"{root}/snek-ffi.json"] = package_info(attested(info, libraries / "abi3"), entries)
    name = f"{args.name}-{args.version}.tar.gz"
    tar_write(out / name, entries)
    return name


def headers_of(binding: Path, cpp: bool = False) -> dict[str, bytes]:
    """The headers of C, whichever other languages this run also writes some for."""
    entries = directory_entries(binding / "include")
    return {name: data for name, data in entries.items() if cpp or not name.endswith(".hpp")}


def c_archive(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path, language: str) -> str:
    entries = {f"include/{name}": data for name, data in headers_of(binding, language == "cpp").items()}
    entries.update(native_entries(libraries, "lib/"))
    entries.update(c_support(args))
    entries["snek-ffi.json"] = package_info(attested(info, libraries), entries)
    filename = f"{args.name}-{args.version}-{language}.tar.gz"
    tar_write(out / filename, entries)
    return filename


# What Go calls each target.
GO_TARGETS = {
    "linux-x64": "linux,amd64",
    "linux-arm64": "linux,arm64",
    "mac-x64": "darwin,amd64",
    "mac-arm64": "darwin,arm64",
    "windows-x64": "windows,amd64",
    "windows-arm64": "windows,arm64",
}


def go_module(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path) -> str:
    # As `go::package` in snek-ffi/src/go.rs, whose folder this file joins.
    package = args.name.replace("_", "").lower()
    entries = directory_entries(binding / "go", "go/")
    if f"go/{package}/{package}.go" not in entries:
        fail(f"{binding} has no Go package {package}")
    # The first Go whose cgo takes the `noescape` and `nocallback` of `go::package`.
    entries["go.mod"] = f"module {args.name}\n\ngo 1.24\n".encode()
    flags = ""
    targets = []
    for target, constraint in GO_TARGETS.items():
        library = libraries / target / (f"{args.name}_c.lib" if target.startswith("windows-") else f"lib{args.name}_c.a")
        if not library.is_file():
            continue
        # cgo refuses to link a file that ends in `.lib`.
        path = f"lib/{target}/lib{args.name}_c.a"
        entries[path] = library.read_bytes()
        flags += f"#cgo {constraint} LDFLAGS: ${{SRCDIR}}/../../{path}\n"
        targets.append(target)
    if not targets:
        fail(f"no static library for Go was built in {libraries}")
    entries[f"go/{package}/snek_ffi_release.go"] = f"package {package}\n\n/*\n{flags}*/\nimport \"C\"\n".encode()
    entries["snek-ffi.json"] = package_info({**info, "targets": sorted(targets)}, entries)
    filename = f"{args.name}-{args.version}-go.tar.gz"
    tar_write(out / filename, entries)
    return filename


def pom(args: argparse.Namespace, dependencies: str) -> bytes:
    """With all that Maven Central asks for. The developer is the owner of the repository."""
    host, owner, _ = args.repository.removeprefix("https://").split("/")
    licenses = "".join(
        f"<license><name>{it}</name><url>https://spdx.org/licenses/{it}.html</url></license>" for it in args.license.split(" OR ")
    )
    return (
        '<project xmlns="http://maven.apache.org/POM/4.0.0"><modelVersion>4.0.0</modelVersion><groupId>snek.ffi</groupId>'
        f"<artifactId>{args.name}</artifactId><version>{args.version}</version>"
        f"<name>{args.name}</name><description>The functions of {args.name} for Kotlin and Java</description><url>{args.repository}</url>"
        f"<licenses>{licenses}</licenses>"
        f"<developers><developer><id>{owner}</id><organization>{owner}</organization>"
        f"<organizationUrl>https://{host}/{owner}</organizationUrl></developer></developers>"
        f"<scm><connection>scm:git:{args.repository}.git</connection><url>{args.repository}</url></scm>"
        f"<dependencies>{dependencies}</dependencies></project>\n"
    ).encode()


def jar(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path) -> str | None:
    entries = {
        f"lib/{relative}": path.read_bytes()
        for relative, path in native_files(libraries)
        if relative.split("/")[0] in DESKTOP and path.suffix in {".so", ".dylib", ".dll"}
    }
    if not entries:
        return None
    targets = sorted({name.split("/")[1] for name in entries})
    with zipfile.ZipFile(libraries / "classes.jar") as compiled:
        for item in compiled.infolist():
            if not item.is_dir():
                entries[item.filename] = compiled.read(item.filename)
    stdlib, coroutines = (libraries / "versions").read_text().split()
    needs = [("org.jetbrains.kotlin", "kotlin-stdlib", stdlib)]
    if (binding / "kotlin" / "Readers.kt").is_file():
        needs.append(("org.jetbrains.kotlinx", "kotlinx-coroutines-core-jvm", coroutines))
    dependencies = "".join(
        f"<dependency><groupId>{group}</groupId><artifactId>{artifact}</artifactId><version>{version}</version></dependency>"
        for group, artifact, version in needs
    )
    entries[f"META-INF/maven/snek.ffi/{args.name}/pom.xml"] = pom(args, dependencies)
    entries["META-INF/snek-ffi.json"] = package_info({**info, "targets": targets}, entries)
    filename = f"{args.name}-{args.version}-maven.jar"
    zip_write(out / filename, entries)
    return filename


# The slices of an XCFramework: an identifier, the platform with its variant, and the architectures with what `snek c` calls them.
SLICES = (
    ("macos", "macos", None, {"arm64": "mac-arm64", "x86_64": "mac-x64"}),
    ("ios", "ios", None, {"arm64": "ios-arm64"}),
    ("ios", "ios", "simulator", {"arm64": "ios-simulator-arm64"}),
)
# The type and subtype of a processor in a Mach-O file.
PROCESSORS = {"arm64": (0x0100000C, 0), "x86_64": (0x01000007, 3)}


def fat(slices: dict[str, bytes]) -> bytes:
    """One file of a library for several architectures, as ``lipo -create`` makes it."""
    if len(slices) == 1:
        return next(iter(slices.values()))
    header = struct.pack(">II", 0xCAFEBABE, len(slices))
    body = b""
    start = len(header) + 20 * len(slices)
    for arch, data in slices.items():
        body += b"\0" * (-(start + len(body)) % 8)
        header += struct.pack(">IIIII", *PROCESSORS[arch], start + len(body), len(data), 3)
        body += data
    return header + body


def xcframework(args: argparse.Namespace, binding: Path, libraries: Path) -> tuple[dict[str, bytes], list[str]]:
    """What ``xcodebuild -create-xcframework`` makes, but always in one order, and on any host."""
    # In a folder of the module's name, as Xcode puts the headers of all frameworks into one. Clang looks there too.
    module = f"C_{args.name}"
    headers = {f"{module}/{name}": data for name, data in headers_of(binding).items()}
    headers[f"{module}/module.modulemap"] = f'module {module} {{\n    header "{args.name}.h"\n    export *\n}}\n'.encode()
    entries: dict[str, bytes] = {}
    available = []
    targets = []
    file = f"lib{args.name}.a"
    for name, platform, variant, archs in SLICES:
        built = {arch: libraries / target / f"lib{args.name}_c.a" for arch, target in archs.items()}
        built = {arch: path for arch, path in built.items() if path.is_file()}
        if not built:
            continue
        targets += [archs[arch] for arch in built]
        identifier = f"{name}-{'_'.join(built)}" + (f"-{variant}" if variant else "")
        entries[f"{identifier}/{file}"] = fat({arch: path.read_bytes() for arch, path in built.items()})
        entries.update({f"{identifier}/Headers/{path}": data for path, data in headers.items()})
        available.append(
            {
                "BinaryPath": file,
                "HeadersPath": "Headers",
                "LibraryIdentifier": identifier,
                "LibraryPath": file,
                "SupportedArchitectures": list(built),
                "SupportedPlatform": platform,
                **({"SupportedPlatformVariant": variant} if variant else {}),
            }
        )
    if not available:
        fail(f"no static library for Apple was built in {libraries}")
    entries["Info.plist"] = plistlib.dumps(
        {"AvailableLibraries": available, "CFBundlePackageType": "XFWK", "XCFrameworkFormatVersion": "1.0"}
    )
    return entries, sorted(targets)


def swift(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path) -> str:
    framework, targets = xcframework(args, binding, libraries)
    entries = {f"{args.name}.xcframework/{name}": data for name, data in framework.items()}
    entries[f"Sources/{args.name}/{args.name}.swift"] = (binding / "swift" / f"{args.name}.swift").read_bytes()
    entries["Package.swift"] = f"""// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "{args.name}",
    platforms: [.macOS("12.3"), .iOS(.v16)],
    products: [.library(name: "{args.name}", targets: ["{args.name}"])],
    targets: [
        .binaryTarget(name: "C_{args.name}", path: "{args.name}.xcframework"),
        .target(
            name: "{args.name}",
            dependencies: ["C_{args.name}"],
            swiftSettings: [.enableExperimentalFeature("Lifetimes")]
        ),
    ]
)
""".encode()
    entries["snek-ffi.json"] = package_info({**info, "targets": targets}, entries)
    name = f"{args.name}-{args.version}.xcframework.zip"
    zip_write(out / name, entries)
    return name


def npm_name(name: str, kind: str) -> str:
    """Each its own, as npm has one archive for a name and version."""
    return name.lower() + ("" if kind == "node" else f"-{kind}")


def npm(out: Path, args: argparse.Namespace, info: dict[str, object], binding: Path, libraries: Path, web: bool = False) -> str:
    root = binding / ("web" if web else "node")
    if not root.is_dir():
        fail(f"{root} does not exist")
    source_entries = directory_entries(root)
    kind = "web" if web else "node"
    name = npm_name(args.name, kind)
    package_json = {"description": f"The functions of {args.name} for {'the web' if web else 'Node'}"}
    package_json.update(
        {
            "name": name,
            "version": args.version,
            "type": "module",
            "license": args.license,
            # `npm publish --provenance` compares it with the repository that publishes.
            "repository": {"type": "git", "url": f"git+{args.repository}.git"},
        }
    )
    if web:
        package_json.update({"main": "./index.mjs", "types": "./index.d.ts", "exports": {".": {"types": "./index.d.ts", "default": "./index.mjs"}}})
    else:
        package_json.update({"main": "./index.mjs", "types": "./index.d.ts", "exports": {".": {"types": "./index.d.ts", "default": "./index.mjs"}, "./package.json": "./package.json"}})
    entries = dict(source_entries)
    if not web:
        index = entries.get("index.mjs")
        if index is not None:
            text = index.decode()
            target = (
                "const target = ({\n"
                '  "linux:x64": "linux-x64", "linux:arm64": "linux-arm64",\n'
                '  "darwin:x64": "mac-x64", "darwin:arm64": "mac-arm64",\n'
                '  "android:x64": "android-x64", "android:arm64": "android-arm64",\n'
                "})[`${process.platform}:${process.arch}`];\n"
                "if (!target) throw new Error(`unsupported native target ${process.platform}/${process.arch}`);\n"
            )
            packed = text.replace(
                "export async function load() {\n\tconst get = createRequire(import.meta.url);\n\treturn bindNative(get(\"./"
                + args.name
                + ".node\"), get(\"./index.json\"));\n}",
                "export async function load() {\n\tconst get = createRequire(import.meta.url);\n\t"
                + target
                + "return bindNative(get(`./libs/${target}/"
                + args.name
                + ".node`), get(\"./index.json\"));\n}",
            )
            if packed == text:
                fail("index.mjs doesn't load its addon as this expects")
            entries["index.mjs"] = packed.encode()
    entries["package.json"] = (json.dumps(package_json, sort_keys=True, separators=(",", ":")) + "\n").encode()
    if not web:
        for relative, path in native_files(libraries):
            if path.suffix == ".node":
                entries[f"libs/{relative}"] = path.read_bytes()
    entries["snek-ffi.json"] = package_info(info if web else attested(info, libraries), entries)
    filename = f"{name}-{args.version}.tgz"
    tar_write(out / filename, {f"package/{relative}": data for relative, data in entries.items()})
    return filename


def aar(out: Path, args: argparse.Namespace, info: dict[str, object], libraries: Path) -> str | None:
    entries = {}
    targets = []
    for target, abi in [("android-arm64", "arm64-v8a"), ("android-x64", "x86_64")]:
        library = libraries / target / f"lib{args.name}_kt.so"
        if library.is_file():
            entries[f"jni/{abi}/{library.name}"] = library.read_bytes()
            targets.append(target)
    if not targets:
        return None
    entries["classes.jar"] = (libraries / "classes.jar").read_bytes()
    entries["AndroidManifest.xml"] = (
        f'<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="org.kixel.rattle.{args.name}">'
        '<uses-sdk android:minSdkVersion="24" /></manifest>\n'
    ).encode()
    entries["META-INF/snek-ffi.json"] = package_info({**info, "targets": targets}, entries)
    name = f"{args.name}-{args.version}-android.aar"
    zip_write(out / name, entries)
    return name


# Refuses what the package has no library for, rather than link that of another system.
CMAKE = r"""# Written by `snek ffi pack`.
if(TARGET @NAME@)
  return()
endif()
set(_snek_processor "${CMAKE_SYSTEM_PROCESSOR}")
if(APPLE AND CMAKE_OSX_ARCHITECTURES)
  set(_snek_processor "${CMAKE_OSX_ARCHITECTURES}")
endif()
if(ANDROID)
  set(_snek_system android)
elseif(WIN32)
  set(_snek_system windows)
elseif(CMAKE_SYSTEM_NAME STREQUAL "iOS")
  string(TOLOWER "${CMAKE_OSX_SYSROOT}" _snek_sysroot)
  if(_snek_sysroot MATCHES "iphonesimulator")
    set(_snek_system ios-simulator)
    # What clang then compiles for.
    if(NOT _snek_processor)
      set(_snek_processor "${CMAKE_HOST_SYSTEM_PROCESSOR}")
    endif()
  else()
    set(_snek_system ios)
    if(NOT _snek_processor)
      set(_snek_processor arm64)
    endif()
  endif()
elseif(CMAKE_SYSTEM_NAME STREQUAL "Darwin")
  set(_snek_system mac)
elseif(CMAKE_SYSTEM_NAME STREQUAL "Linux")
  set(_snek_system linux)
else()
  set(_snek_system "${CMAKE_SYSTEM_NAME}")
endif()
if(_snek_processor MATCHES "^([Aa][Rr][Mm]64|aarch64)$")
  set(_snek_processor arm64)
elseif(_snek_processor MATCHES "^(x86_64|AMD64|amd64|x64)$")
  set(_snek_processor x64)
endif()
get_filename_component(_snek_root "${CMAKE_CURRENT_LIST_DIR}/.." ABSOLUTE)
set(_snek_library "${_snek_root}/lib/${_snek_system}-${_snek_processor}/lib@NAME@_c.a")
if(WIN32)
  set(_snek_library "${_snek_root}/lib/${_snek_system}-${_snek_processor}/@NAME@_c.lib")
endif()
if(NOT EXISTS "${_snek_library}")
  set(${CMAKE_FIND_PACKAGE_NAME}_FOUND FALSE)
  set(${CMAKE_FIND_PACKAGE_NAME}_NOT_FOUND_MESSAGE "@NAME@ has no library for ${_snek_system} on ${_snek_processor}")
  return()
endif()
add_library(@NAME@ UNKNOWN IMPORTED)
set_target_properties(@NAME@ PROPERTIES IMPORTED_LOCATION "${_snek_library}" INTERFACE_INCLUDE_DIRECTORIES "${_snek_root}/include")
"""


def c_support(args: argparse.Namespace) -> dict[str, bytes]:
    support = {}
    support[f"cmake/{args.name}Config.cmake"] = CMAKE.replace("@NAME@", args.name).encode()
    for target in [*DESKTOP, "android-x64", "android-arm64", "ios-arm64", "ios-simulator-arm64"]:
        # By its path, as CMake's: `-l` would take the shared library beside it, which a program then has to find when it runs.
        library = f"{args.name}_c.lib" if target.startswith("windows-") else f"lib{args.name}_c.a"
        support[f"pkgconfig/{target}/{args.name}.pc"] = (
            f"prefix=${{pcfiledir}}/../..\nName: {args.name}\nDescription: The C functions of {args.name}\nVersion: {args.version}\n"
            f"Cflags: -I${{prefix}}/include\nLibs: ${{prefix}}/lib/{target}/{library}\n"
        ).encode()
    return support


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--bindings", type=Path, required=True)
    parser.add_argument("--libraries", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--name", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--rattle-commit", required=True)
    parser.add_argument("--mir", action="append", required=True)
    parser.add_argument("--lang", action="append", choices=LANGUAGES, required=True)
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", args.commit):
        fail("source commit must be a full lowercase git commit")
    if not re.fullmatch(r"[0-9a-f]{8,40}", args.rattle_commit):
        fail("rattle commit must be a lowercase git commit")
    facts = cargo_facts(args.source)
    if facts["cargo_version"] != args.version:
        fail(f"Cargo.toml version {facts['cargo_version']} differs from requested {args.version}")
    args.license, args.repository = facts["license"], facts["repository"]
    args.out.mkdir(parents=True, exist_ok=True)
    hashes = mir_hashes(args.mir)
    all_info = metadata(args, facts, hashes)
    headers = args.bindings / "include"
    artifacts: list[str] = []
    for language in args.lang:
        info = of_language(all_info, args.name, language)
        binding = args.bindings
        libraries = args.libraries / LIBRARIES.get(language, "web")
        if language == "python":
            for abi in ("abi3", "abi3t"):
                verify_native(libraries / abi, args.commit, hashes, None)
        elif language != "web":
            verify_native(libraries, args.commit, hashes, headers if LIBRARIES[language] == "c" else None)
        if language == "python":
            artifacts += python_wheels(args.out, args, info, binding, libraries)
            artifacts.append(sdist(args.out, args, info, binding, libraries))
        elif language == "swift":
            artifacts.append(swift(args.out, args, info, binding, libraries))
        elif language == "kotlin":
            made = [jar(args.out, args, info, binding, libraries), aar(args.out, args, info, libraries)]
            artifacts += [name for name in made if name]
        elif language in {"c", "cpp"}:
            artifacts.append(c_archive(args.out, args, info, binding, libraries, language))
        elif language == "go":
            artifacts.append(go_module(args.out, args, info, binding, libraries))
        elif language == "node":
            artifacts.append(npm(args.out, args, info, binding, libraries))
        elif language == "web":
            artifacts.append(npm(args.out, args, info, binding, Path("/dev/null"), True))
    final = dict(all_info)
    final["artifacts"] = sorted(artifacts)
    (args.out / "metadata.json").write_bytes(stamp(final))
    print(json.dumps(final, sort_keys=True))


if __name__ == "__main__":
    main()
