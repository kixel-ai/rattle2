"""Exercise the Linux watchdog with a grandchild stuck in an exit hook."""

import atexit
import contextlib
import os
import signal
import sys
import tempfile

import watchdog


def stall():
    arm = watchdog.worker(int(sys.argv[1]))
    for _ in range(2):
        child = os.fork()
        if child:
            os.waitpid(child, 0)
            return

    @atexit.register
    def hang():
        # Trigger a real dump only once the entire tree is in place.
        arm(0.001)
        signal.pause()


if len(sys.argv) > 1:
    stall()
else:
    with tempfile.TemporaryFile("w+") as output, contextlib.redirect_stderr(output):
        try:
            watchdog.run([sys.executable, __file__], os.environ, 40, "stall")
        except TimeoutError:
            pass
        else:
            raise AssertionError("accepted a stalled grandchild")
        output.seek(0)
        report = output.read()
    assert "in hang" in report and report.count("exit -9") >= 2, report
    assert report.count("/wchan") >= 3 and "/status" in report and "/fd/" in report, report
    assert "gdb unavailable" in report or report.count("gdb pid") >= 2, report
    try:
        raise AssertionError(os.waitpid(-1, os.WNOHANG))
    except ChildProcessError:
        pass
