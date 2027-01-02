"""Linux supervisor for one tasks.py process and everything it forks."""

import contextlib
import ctypes
import faulthandler
import os
from pathlib import Path
import select
import shutil
import signal
import subprocess
import sys
import time

# linux/prctl.h
PR_SET_CHILD_SUBREAPER = 36
PR_SET_PTRACER = 0x59616D61


def prctl(option, value):
    if ctypes.CDLL(None, use_errno=True).prctl(option, value, 0, 0, 0):
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))


def worker(fd):
    # Under Yama, gdb is a sibling of the test. Allow the supervisor and its
    # descendants to trace us. Linux clears that permission on each fork.
    parent = os.getppid()

    def allow():
        if Path("/proc/sys/kernel/yama/ptrace_scope").exists():
            prctl(PR_SET_PTRACER, parent)

    allow()
    os.register_at_fork(after_in_child=allow)

    stream = os.fdopen(fd, "w", buffering=1, closefd=False)

    def arm(seconds):
        # The supervisor sees the first byte and fails even if the stall clears.
        faulthandler.dump_traceback_later(seconds, file=stream, exit=False)

    return arm


def log(*args):
    print(*args, file=sys.stderr, flush=True)


def capture(group, budget):
    # Include orphans already adopted by the subreaper. Walk the test tree,
    # not the host process table. A process or fd may go away as we look.
    pids = []
    pending = [os.getpid()]
    while pending:
        pid = pending.pop()
        for thread in Path(f"/proc/{pid}/task").glob("*"):
            with contextlib.suppress(OSError):
                for child in map(int, (thread / "children").read_text().split()):
                    if os.getpgid(child) == group:
                        pending.append(child)
                        pids.append(child)
            if pid != os.getpid():
                for name in ("wchan", "status"):
                    with contextlib.suppress(OSError):
                        log(thread / name, (thread / name).read_text())
        if pid != os.getpid():
            for fd in Path(f"/proc/{pid}/fd").glob("*"):
                with contextlib.suppress(OSError):
                    log(fd, fd.readlink())

    # Start at the innermost fork. Never inject the test's sanitizer into gdb.
    gdb = shutil.which("gdb")
    if not gdb:
        log("gdb unavailable")
        return
    env = dict(os.environ, DEBUGINFOD_URLS="")
    for key in ("LD_PRELOAD", "PYTHONPATH", "PYTHONMALLOC"):
        env.pop(key, None)
    deadline = time.monotonic() + budget
    for pid in reversed(pids):
        log("gdb pid", pid)
        try:
            subprocess.run(
                [gdb, "-nx", "-batch", "-iex", "set auto-load off", "-p", str(pid), "-ex", "thread apply all bt"],
                env=env, stdout=sys.stderr, timeout=deadline - time.monotonic(), check=True,
            )
        except (OSError, subprocess.SubprocessError) as error:
            log(error)


def run(command, env, limit, label):
    # A dedicated process group lets us kill only this test. As subreaper
    # we can wait for each descendant even if its immediate parent died.
    prctl(PR_SET_CHILD_SUBREAPER, 1)
    reader, writer = os.pipe()
    with os.fdopen(reader, "rb", buffering=0) as pipe:
        proc = subprocess.Popen([*command, str(writer)], pass_fds=(writer,), start_new_session=True, env=env)
        os.close(writer)
        dump = b""
        try:
            deadline = time.monotonic() + limit
            # All forks hold the write end until exit. Only faulthandler writes.
            ready, _, _ = select.select([pipe], [], [], limit)
            # One byte distinguishes a dump from EOF. It can split a line or
            # even a UTF-8 character, so decode only after draining the pipe.
            if ready:
                dump = pipe.read(1)
            if not ready or dump:
                log(label, "timeout", proc.pid)
                capture(proc.pid, limit / 2)
                raise TimeoutError(label)
            status = proc.wait(timeout=deadline - time.monotonic())
        finally:
            if proc.returncode is None:
                with contextlib.suppress(ProcessLookupError):
                    os.killpg(proc.pid, signal.SIGKILL)
                log(label, proc.pid, "exit", proc.wait())
                log((dump + pipe.read()).decode(errors="replace"))
            adopted = []
            with contextlib.suppress(ChildProcessError):
                while True:
                    pid, code = os.waitpid(-proc.pid, 0)
                    adopted.append((pid, os.waitstatus_to_exitcode(code)))
                    log(label, pid, "exit", adopted[-1][1])
        assert status == 0 and not adopted, (label, status, adopted)
