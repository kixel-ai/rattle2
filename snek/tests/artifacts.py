"""Public HTTPS reads and toolchain verification, all on loopback."""

from compression.zstd import compress as packed
import hashlib
import io
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
import tomllib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Stub(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def handle_one(self):
        path = urlsplit(self.path).path
        if self.command == "HEAD":
            assert "snek_probe=" in urlsplit(self.path).query
        calls.append((self.command, path))
        assert self.headers["User-Agent"] == agent
        assert "Authorization" not in self.headers
        if parallel and self.command == "GET" and path.endswith(".rpkg.zst"):
            # Neither response can start until both requests arrive.
            both.wait()
        code = 200 if path in objects else 404
        body = objects.get(path, b"")
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command == "GET":
            self.wfile.write(body)

    do_HEAD = do_GET = handle_one


def run(*args, error=None):
    result = subprocess.run([binary, *args], cwd=root, env=environment, capture_output=True, text=True)
    output = result.stdout + result.stderr
    assert (result.returncode == 0 if error is None else result.returncode and error in output), output


binary = Path(sys.argv[1]).resolve()
agent = "snek/" + subprocess.check_output([binary, "--version"], text=True).split()[1]
objects, calls = {}, []
both = threading.Barrier(2)
parallel = True
with tempfile.TemporaryDirectory() as work, ThreadingHTTPServer(("127.0.0.1", 0), Stub) as server:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    root = Path(work)
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    # Route the HTTPS origin to a local HTTP stub only inside the test.
    curl = root / "curl"
    curl.write_text("""#!/usr/bin/env bash
set -eu
url=${!#}
case "$url" in
https://store.test/*) ;;
*) exit 1 ;;
esac
[[ " $* " == *" --proto =https "* ]]
exec "$REAL_CURL" "${@:1:$#-1}" --noproxy '*' --proto =http "$LOOPBACK/${url#https://*/}"
""")
    curl.chmod(0o755)
    environment = {k: v for k, v in os.environ.items() if not k.startswith("SNEK_R2_")}
    environment.update(PATH=work + os.pathsep + os.environ["PATH"], REAL_CURL=shutil.which("curl"),
                       LOOPBACK=f"http://127.0.0.1:{server.server_port}", XDG_CACHE_HOME=work)
    config = root / "snek.toml"
    root_toml = tomllib.loads((Path(__file__).resolve().parents[2] / "snek.toml").read_text())
    slab_store = root_toml["external"]["slab_store"]
    base = ('repository = "o/r"\nmir-url = "https://store.test/public/"\n'
            '[upstream.moq]\nurl = "https://github.com/moq-dev/moq"\n'
            '[upstream.moq.pins]\nnet = "1331ffec0200ceedb86f5d3b18cac7afc527f69e"\n'
            f'[external.slab_store]\ngit = "{slab_store["git"]}"\n'
            f'rev = "{slab_store["rev"]}"\npath = "{slab_store["path"]}"\n')
    config.write_text(base)
    for name in ("spike", "slab"):
        folder = root / "rattle" / name
        shutil.copytree(Path(__file__).resolve().parents[2] / "rattle" / name, folder)
        hashes = folder / "mir/rpkg.sha256"
        data = name.encode()
        hashes.write_text(sha(data) + hashes.read_text()[64:])
        objects[f"/public/{sha(data)}.rpkg.zst"] = packed(data)
    lines = root / "rattle/spike/lines.sha256"
    lines.write_text("".join(lines.read_text().splitlines(True)[:2]).replace(
        lines.read_text()[:64], sha(b"spike")) + sha(b"lines") + "  lines.txt\n")
    objects[f"/public/{sha(b'lines')}.lines.zst"] = packed(b"lines")
    run("fetch")
    parallel = False
    assert len(calls) == 3
    calls.clear()
    run("fetch")
    assert not calls
    run("upload", "--check")
    assert sorted(calls) == [("HEAD", path) for path in sorted(objects)]
    assert (root / "snek/mir" / (sha(b"lines") + ".lines")).read_bytes() == b"lines"
    key = sha(b"spike") + ".rpkg.zst"
    path = "/public/" + key
    cache = root / "snek/mir" / key
    cache.unlink()
    data = objects.pop(path)
    run("fetch", error="HTTP 404")
    run("upload", "--check", error="HTTP 404")
    for bad, why in [(packed(b"wrong"), "SHA-256"), (data[:-1], "is damaged")]:
        objects[path] = bad
        run("fetch", error=why)
        assert not cache.exists()
    objects[path] = data

    # A tiny toolchain whose archive digest covers the compressed bytes.
    # Its four-byte compiler cannot build a runner. The standalone test uses the real one.
    tar = io.BytesIO()
    with tarfile.open(fileobj=tar, mode="w") as archive:
        info = tarfile.TarInfo("stdlib/rattle")
        info.size = 4
        archive.addfile(info, io.BytesIO(b"tool"))
    bundle = packed(tar.getvalue())
    # The hash of each path and of the hash of the hashes of that file's pieces, each after its length.
    pieces = bytes.fromhex(sha(bytes.fromhex(sha(b"tool"))))
    manifest = sha(b"".join(len(it).to_bytes(8, "little") + it for it in [b"rattle", pieces]))
    commit = "0" * 40
    config.write_text(base + f'[rattle]\ncommit = "{commit}"\nhosts = {{}}\n')
    run("toolchain", "--unsafe-rust-runner", error="which has none")
    # A host that can prove takes its own compiler and stdlib bundle.
    config.write_text(base + f'[rattle]\ncommit = "{commit}"\n' + "".join(
        f'[rattle.hosts.{host}]\ncompiler = "{sha(b"tool")}"\nstdlib = "{sha(bundle)}"\nmanifest = "{manifest}"\n'
        for host in ["aarch64-darwin", "aarch64-linux", "x86_64-linux"]))
    (root / "snek/rattle" / commit / "src").mkdir(parents=True)
    stdlib = f"/public/stdlib-{sha(bundle)}.tar.zst"
    objects[stdlib] = b"wrong"
    run("toolchain", "--unsafe-rust-runner", error="not the pinned")
    objects[stdlib] = bundle
    pins = config.read_text()
    config.write_text(pins.replace(sha(b"tool"), sha(b"other")))
    run("toolchain", "--unsafe-rust-runner", error="not the pinned")
    assert not (root / "snek/rattle" / commit / ("stdlib-" + sha(bundle))).exists()
    # A bundle that nobody pinned the files of is refused, with what to pin.
    config.write_text(pins.replace(f'manifest = "{manifest}"\n', ""))
    run("toolchain", "--unsafe-rust-runner", error=manifest)
    config.write_text(pins.replace(manifest, "0" * 64))
    run("toolchain", "--unsafe-rust-runner", error="differs from the pinned library")
    config.write_text(pins)
    run("toolchain", "--unsafe-rust-runner")
    # Missing mir-url is refused instead of falling back to GitHub Releases.
    config.write_text(base.replace('mir-url = "https://store.test/public/"\n', ""))
    run("upload", "--check", error="mir-url")
    server.shutdown()
