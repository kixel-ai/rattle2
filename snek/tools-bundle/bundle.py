#!/usr/bin/env python3
"""bundle.py PLATFORM OUT

Makes OUT/tools-PLATFORM-SHA256.tar.zst for x86_64-linux, aarch64-linux, aarch64-darwin or x86_64-windows: the 17 programs of LLVM and
Binaryen that `snek` runs, clang's own headers, and their licenses. `snek` gets it where a host lacks them. It is only tested, and no
proof covers it.

Each runs on its own platform. Windows gets what LLVM released. The others are built from its source with only the targets that we have:
no release of this version is for macOS, and those for Linux need a libstdc++ (GLIBCXX_3.4.30) that RHEL 9 lacks. So the ones for Linux
are built on AlmaLinux 9, whose glibc is the floor. That needs `docker`, or another program in DOCKER with the same words.
"""

import hashlib
import json
import os
import platform as this
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

LLVM = "23.1.7"
BINARYEN = "133"
HERE = Path(__file__).resolve().parent

LLVM_AT = f"https://github.com/llvm/llvm-project/releases/download/llvmorg-{LLVM}"
BINARYEN_AT = f"https://github.com/WebAssembly/binaryen/releases/download/version_{BINARYEN}/binaryen-version_{BINARYEN}"
# With the hashes that GitHub and the `.sha256` files of Binaryen have for them.
SOURCE = (
    f"{LLVM_AT}/llvm-project-{LLVM}.src.tar.xz",
    "dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c",
)
WINDOWS = (
    f"{LLVM_AT}/clang+llvm-{LLVM}-x86_64-pc-windows-msvc.tar.xz",
    "3e54d03209f260e806a303304766ce1c8451b931f846fbfb94938416c632eac0",
)
WASM_OPT = {
    "x86_64-linux": (
        f"{BINARYEN_AT}-x86_64-linux.tar.gz",
        "2dc9c7813f5375db93d96ead4b78222fcc3e2677bbb832297af4797782a37489",
    ),
    "aarch64-linux": (
        f"{BINARYEN_AT}-aarch64-linux.tar.gz",
        "89c07ea56faf38d0fbecf36ca8ec0721756716185f265b568e133d427f299bf8",
    ),
    "aarch64-darwin": (
        f"{BINARYEN_AT}-arm64-macos.tar.gz",
        "ad66da82ac13f163e424b1643f16c6dfcccc98b5966296b43e52d3cab04f84a8",
    ),
    "x86_64-windows": (
        f"{BINARYEN_AT}-x86_64-windows.tar.gz",
        "17a2cbeac6b5693c5fbafab3838d3c65fd9c1eb38b05f5baec6c657e8c84995b",
    ),
}
LICENSES = {
    "LLVM.txt": (
        f"https://raw.githubusercontent.com/llvm/llvm-project/llvmorg-{LLVM}/llvm/LICENSE.TXT",
        "8d85c1057d742e597985c7d4e6320b015a9139385cff4cbae06ffc0ebe89afee",
    ),
    "Binaryen.txt": (
        f"https://raw.githubusercontent.com/WebAssembly/binaryen/version_{BINARYEN}/LICENSE",
        "64c0d02491e16eced74826440ecd2bcf7722d37fa586faf457b2494293afbffe",
    ),
}

# `mir2llvm::tools::BUNDLED` has the same, which a test of `snek` compares.
TOOLS = [
    "clang",
    "opt",
    "llc",
    "llvm-link",
    "llvm-ar",
    "llvm-nm",
    "llvm-readobj",
    "llvm-dlltool",
    "llvm-lto2",
    "llvm-objcopy",
    "llvm-strip",
    "dsymutil",
    "ld.lld",
    "ld64.lld",
    "lld-link",
    "wasm-ld",
    "wasm-opt",
]
HEADERS = "lib/clang/23/include"

BUILDER = "docker.io/library/almalinux:9@sha256:02df05719ef287ebd0df0a1eedb9172a00bd70703aed7b25660e426b8e0d6047"
# The oldest of each that `snek` supports. None of them has a libstdc++ to lend.
DISTRIBUTIONS = [
    BUILDER,
    "docker.io/library/debian:12-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c",
    "docker.io/library/ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f",
]
# Those of RHEL 9, the lowest of these three. Raise them only together with the list above and docs/proving.md.
FLOOR = {"GLIBC": (2, 34), "GLIBCXX": (3, 4, 29)}
# What RHEL 9 took from a later glibc, and libgcc calls to unwind. So any other host needs glibc 2.35.
BACKPORTED = {("_dl_find_object", "GLIBC", (2, 35))}
BASELINE = re.compile(
    r"(libc|libm|libpthread|libdl|librt|libz|libstdc\+\+|libgcc_s|ld-linux-(x86-64|aarch64))\.so\.\d+"
)
OLDEST_MACOS = "12.3"

COMPONENTS = [it for it in TOOLS if it not in ("ld.lld", "ld64.lld", "lld-link", "wasm-ld", "wasm-opt")]
OPTIONS = {
    "CMAKE_BUILD_TYPE": "Release",
    "LLVM_ENABLE_PROJECTS": "clang;lld",
    "LLVM_TARGETS_TO_BUILD": "AArch64;X86;WebAssembly",
    "LLVM_DISTRIBUTION_COMPONENTS": ";".join([*COMPONENTS, "clang-resource-headers", "lld"]),
    # The bundle has no library but the system's.
    "LLVM_ENABLE_ZLIB": "OFF",
    "LLVM_ENABLE_ZSTD": "OFF",
    "LLVM_ENABLE_LIBXML2": "OFF",
    "LLVM_ENABLE_LIBEDIT": "OFF",
    "LLVM_ENABLE_LIBPFM": "OFF",
    "LLVM_ENABLE_PLUGINS": "OFF",
    "CLANG_PLUGIN_SUPPORT": "OFF",
    "CLANG_ENABLE_STATIC_ANALYZER": "OFF",
    "LLVM_INCLUDE_TESTS": "OFF",
    "LLVM_INCLUDE_BENCHMARKS": "OFF",
    "LLVM_INCLUDE_EXAMPLES": "OFF",
    "LLVM_INCLUDE_DOCS": "OFF",
    "LLVM_APPEND_VC_REV": "OFF",
    # No name of the folder that it was built in.
    "LLVM_USE_RELATIVE_PATHS_IN_FILES": "ON",
}


def fail(why):
    sys.exit(f"error: {why}")


def run(*words, **more):
    print("+", shlex.join(map(str, words)), flush=True)
    subprocess.run([str(it) for it in words], check=True, **more)


def says(*words):
    return subprocess.run([str(it) for it in words], check=True, stdout=subprocess.PIPE, text=True).stdout


def fetch(source, to):
    """Gets a file with its pinned hash, unless it is here."""
    url, pinned = source
    path = to / url.rsplit("/", 1)[1]
    if not path.exists():
        print("getting", url, flush=True)
        part = path.with_name(path.name + ".part")
        with urllib.request.urlopen(url) as remote, part.open("wb") as file:
            shutil.copyfileobj(remote, file, 1 << 20)
        part.replace(path)
    with path.open("rb") as file:
        found = hashlib.file_digest(file, "sha256").hexdigest() if hasattr(hashlib, "file_digest") else digest(path)
    if found != pinned:
        fail(f"{path} has the hash {found}, and not the pinned {pinned}")
    return path


def digest(path):
    hasher = hashlib.sha256()
    with path.open("rb") as file:
        while part := file.read(1 << 20):
            hasher.update(part)
    return hasher.hexdigest()


def fresh(path):
    shutil.rmtree(path, ignore_errors=True)
    path.mkdir(parents=True)
    return path


def unpack(archive, to, wants=lambda name: True):
    """Unpacks what is wanted, without the archive's own folder."""
    with tarfile.open(archive) as tar:
        for member in tar:
            _, _, name = member.name.partition("/")
            if name and wants(name):
                member.name = name
                if member.islnk():
                    member.linkname = member.linkname.partition("/")[2]
                tar.extract(member, to, filter="tar") if hasattr(tarfile, "tar_filter") else tar.extract(member, to)


def build(platform, work, downloads):
    """LLVM from its source, installed to WORK/llvm."""
    source = work / "source"
    if not (source / "llvm/CMakeLists.txt").exists():
        folders = ("cmake/", "llvm/", "clang/", "lld/", "third-party/", "libunwind/", "libc/")
        unpack(fetch(SOURCE, downloads), fresh(source), lambda it: it.startswith(folders) and "/test/" not in it)
    is_linux = platform.endswith("linux")
    own = (
        {"LLVM_STATIC_LINK_CXX_STDLIB": "ON", "CMAKE_EXE_LINKER_FLAGS": "-static-libgcc"}
        if is_linux
        else {"CMAKE_OSX_DEPLOYMENT_TARGET": OLDEST_MACOS, "CMAKE_OSX_ARCHITECTURES": "arm64"}
    )
    at = Path("/work") if is_linux else work
    options = [f"-D{name}={value}" for name, value in {**OPTIONS, **own, "CMAKE_INSTALL_PREFIX": at / "llvm"}.items()]
    fresh(work / "llvm")
    steps = [
        ["cmake", "-G", "Ninja", "-S", at / "source/llvm", "-B", at / "build", *options],
        ["cmake", "--build", at / "build", "--target", "install-distribution-stripped"],
    ]
    if not is_linux:
        for it in steps:
            run(*it)
        return
    packages = "dnf -y -q install --enablerepo=crb cmake ninja-build gcc-c++ libstdc++-static python3"
    script = " && ".join([packages, *(shlex.join(map(str, it)) for it in steps)])
    run(docker(), "run", "--rm", "--volume", f"{work}:/work", BUILDER, "bash", "-c", script)


def docker():
    return os.environ.get("DOCKER", "docker")


def assemble(platform, work, downloads):
    """Only what the bundle has, each file whole. `pack` links those that are the same."""
    root = fresh(work / "tools")
    suffix = ".exe" if platform.endswith("windows") else ""
    names = [it + suffix for it in TOOLS]
    llvm = work / "llvm"
    if suffix:
        wanted = {f"bin/{it}" for it in names}
        unpack(
            fetch(WINDOWS, downloads), fresh(llvm), lambda it: it in wanted or f"{it}/".startswith(f"{HEADERS}/")
        )
    else:
        build(platform, work, downloads)
    binaryen = fresh(work / "binaryen")
    unpack(fetch(WASM_OPT[platform], downloads), binaryen)
    (root / "bin").mkdir()
    for name in names:
        shutil.copyfile((binaryen if name.startswith("wasm-opt") else llvm) / "bin" / name, root / "bin" / name)
    if platform == "aarch64-darwin":
        (root / "lib").mkdir()
        shutil.copyfile(binaryen / "lib/libbinaryen.dylib", root / "lib/libbinaryen.dylib")
    shutil.copytree(llvm / HEADERS, root / HEADERS)
    (root / "licenses").mkdir()
    for name, source in LICENSES.items():
        shutil.copyfile(fetch(source, downloads), root / "licenses" / name)
    for path in root.rglob("*"):
        is_program = path.parent.name == "bin" or path.suffix == ".dylib"
        path.chmod(0o755 if path.is_dir() or is_program else 0o644)
    return root


def programs(root):
    return sorted([*(root / "bin").iterdir(), *(root / "lib").glob("*.dylib"), *(root / "lib").glob("*.so*")])


def version(text):
    return tuple(int(it) for it in text.split("."))


def check_linux(root):
    """That each needs only what every glibc distribution has, in no newer a version than the oldest of ours has it."""
    found = {}
    for path in programs(root):
        for line in says("readelf", "--wide", "--dynamic", path).splitlines():
            if "(NEEDED)" in line:
                name = line.split("[")[1].rstrip("]")
                if not BASELINE.fullmatch(name):
                    fail(f"{path.name} needs {name}, which no distribution has to have")
            elif "(RPATH)" in line or "(RUNPATH)" in line:
                for it in line.split("[")[1].rstrip("]").split(":"):
                    if not it.startswith("$ORIGIN"):
                        fail(f"{path.name} looks for libraries in {it}")
        versions = r"\b(GLIBC|GLIBCXX)_([0-9.]+)"
        for kind, number in re.findall(versions, says("readelf", "--wide", "--version-info", path)):
            found[kind] = max(found.get(kind, (0,)), version(number))
        for name, kind, number in re.findall(rf"(\S+)@{versions}", says("readelf", "--wide", "--dyn-syms", path)):
            needed = version(number)
            if needed > FLOOR[kind] and (name, kind, needed) not in BACKPORTED:
                floor = ".".join(map(str, FLOOR[kind]))
                fail(
                    f"{path.name} needs {name}@{kind}_{number}, above our floor {floor}. Build it on an older base or raise that"
                )
    # A program can also need a version by itself, and no symbol of it.
    if found.get("GLIBC", (0,)) > max(FLOOR["GLIBC"], *(it[2] for it in BACKPORTED)):
        fail(f"the bundle needs GLIBC_{'.'.join(map(str, found['GLIBC']))}")
    return {kind.lower(): ".".join(map(str, it)) for kind, it in sorted(found.items())}


def loads(path):
    """What a Mach-O file loads, and where it looks for that."""
    # The first line has the name of the file, and a library's next one its own.
    libraries = [it.split(" (")[0].strip() for it in says("otool", "-L", path).splitlines()[1:]]
    rpaths = re.findall(r"cmd LC_RPATH\n.*\n\s+path (.*) \(offset", says("otool", "-l", path))
    return libraries, rpaths


def check_macos(root):
    """Has each find our library beside it, and sign what that changes."""
    library = root / "lib/libbinaryen.dylib"
    run("install_name_tool", "-id", "@rpath/libbinaryen.dylib", library)
    for path in programs(root):
        libraries, rpaths = loads(path)
        words = []
        for it in rpaths:
            words += ["-delete_rpath", it]
        for it in libraries:
            if it.endswith("/libbinaryen.dylib") and path != library:
                words += ["-change", it, "@loader_path/../lib/libbinaryen.dylib"]
        # A signature has the name of its file, and both of these sign. Under one name, those that are the same program stay the same,
        # and `pack` stores them once.
        signed = path.with_name("snek-tool")
        path.rename(signed)
        if words:
            run("install_name_tool", *words, signed)
        run("codesign", "--force", "--sign", "-", signed)
        signed.rename(path)
        run("codesign", "--verify", "--strict", path)
        libraries, rpaths = loads(path)
        for it in libraries + rpaths:
            if not it.startswith(("/usr/lib/", "/System/Library/", "@loader_path/", "@rpath/libbinaryen.dylib")):
                fail(f"{path.name} still looks for {it}")
    return {"macos": OLDEST_MACOS}


def check(platform, root, work):
    for path in programs(root):
        whole = path.read_bytes()
        for it in [b"/nix/store/", str(work).encode()]:
            if it in whole:
                fail(f"{path.name} has the path {it.decode()}")
    if platform.endswith("linux"):
        return check_linux(root)
    if platform.endswith("darwin"):
        return check_macos(root)
    return {}


def smoke(platform, root):
    versions = {"LLVM": LLVM, "BINARYEN": BINARYEN}
    # Not `/`, which Python would write as `\` on Windows.
    run("sh", (HERE / "smoke.sh").as_posix(), (root / "bin").as_posix(), env={**os.environ, **versions})
    if platform.endswith("linux"):
        words = [it for name, value in versions.items() for it in ("--env", f"{name}={value}")]
        mounts = ["--volume", f"{root}:/tools:ro", "--volume", f"{HERE}:/smoke:ro"]
        for image in DISTRIBUTIONS:
            run(
                docker(), "run", "--rm", "--network=none", *words, *mounts, image, "sh", "/smoke/smoke.sh", "/tools/bin"
            )


def pack(platform, root, out):
    """The same files give the same bytes: in the order of their names, of nobody, and from no time."""
    whole = out / "tools.tar"
    seen = {}
    with tarfile.open(whole, "w", format=tarfile.USTAR_FORMAT) as tar:
        for path in [root, *sorted(root.rglob("*"), key=lambda it: it.relative_to(root).parts)]:
            name = path.relative_to(root.parent).as_posix()
            member = tarfile.TarInfo(name)
            # Windows keeps no such mode.
            is_program = path.parent.name == "bin" or path.suffix == ".dylib"
            member.mode = 0o755 if path.is_dir() or is_program else 0o644
            if path.is_dir():
                member.type = tarfile.DIRTYPE
                tar.addfile(member)
                continue
            first = seen.setdefault((digest(path), member.mode), name)
            if first != name:
                member.type, member.linkname = tarfile.LNKTYPE, first
                tar.addfile(member)
                continue
            member.size = path.stat().st_size
            with path.open("rb") as file:
                tar.addfile(member, file)
    packed = out / "tools.tar.zst"
    run("zstd", "-19", "-T0", "--quiet", "--force", "--rm", whole, "-o", packed)
    found = digest(packed)
    bundle = out / f"tools-{platform}-{found}.tar.zst"
    packed.replace(bundle)
    return bundle, found


def host():
    arch = {"arm64": "aarch64", "AMD64": "x86_64"}.get(this.machine(), this.machine())
    return f"{arch}-{this.system().lower()}"


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in WASM_OPT:
        sys.exit(__doc__)
    platform, out = sys.argv[1], Path(sys.argv[2]).resolve()
    if platform != host():
        fail(f"a bundle for {platform} is made on that, and not on {host()}")
    out.mkdir(parents=True, exist_ok=True)
    work = out / "work"
    downloads = work / "downloads"
    downloads.mkdir(parents=True, exist_ok=True)
    root = assemble(platform, work, downloads)
    needs = check(platform, root, work)
    about = {"platform": platform, "llvm": LLVM, "binaryen": BINARYEN, "needs": needs}
    (root / "bundle.json").write_text(json.dumps(about, indent=2, sort_keys=True) + "\n", newline="\n")
    smoke(platform, root)
    bundle, found = pack(platform, root, out)
    print(f"wrote {bundle}, of {bundle.stat().st_size} bytes", file=sys.stderr)
    print(f'[tools.hosts.{platform}]\nsha256 = "{found}"')
    (out / f"{platform}.toml").write_text(f'[tools.hosts.{platform}]\nsha256 = "{found}"\n', newline="\n")


if __name__ == "__main__":
    main()
