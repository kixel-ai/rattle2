"""The asynchronous calls of a library: `tasks.py NAME...`, or all of these. What ends or forks a process has one of its own."""

import asyncio
import atexit
import concurrent.futures
import contextlib
import ctypes
import faulthandler
import gc
import os
import random
import subprocess
import sys
import threading
import time

# Python runs the last hook first, so what a test adds here comes after that of the library.
at_last = []
atexit.register(lambda: [it() for it in at_last])

# What `test.sh` builds needs AddressSanitizer from the start, in a worker too. Say so by name rather than abort in `waits`.
if os.environ.get("SANITIZE") and not hasattr(ctypes.CDLL(None), "__asan_init"):
    sys.exit(f"SANITIZE is set, but {sys.executable} started without AddressSanitizer's runtime: {sys.argv}")

import waits  # noqa: E402

# Seconds after which one that waits for good ends, with where each thread is.
LIMIT = 40
HAS_GIL = getattr(sys, "_is_gil_enabled", lambda: True)()
KIND = f"Python {sys.version.split()[0]} {'with' if HAS_GIL else 'without'} a GIL"
HARNESS = os.environ.get("SNEK_PYTHON_HARNESS", "plain")
FORKED = "forked after the library's runtime started"


def arm(seconds):
    faulthandler.dump_traceback_later(seconds, exit=True)


@contextlib.contextmanager
def raises(kind, text=""):
    try:
        yield
    except kind as error:
        assert type(error) is kind and text in str(error), repr(error)
    else:
        raise AssertionError(f"no {kind.__name__}")


def numbers(*all):
    return waits.Vec_usize.view(memoryview(b"".join(it.to_bytes(8, sys.byteorder) for it in all)).cast("Q")).clone()


def listed(it):
    with it.read() as view:
        return view.tolist()


class Held(concurrent.futures.ThreadPoolExecutor):
    """Runs nothing until `go`, so that a test says what comes first."""

    def __init__(self):
        super().__init__(1)
        self.go = threading.Event()
        super().submit(self.go.wait)


def test_results():
    async def run():
        one, other = numbers(1, 2), numbers(3)
        got = await waits.chosen_async(one, other, True)
        assert type(got) is waits.Vec_usize and listed(got) == [1, 2]
        for it in one, other:
            with raises(waits.BorrowError, "moved out"):
                len(it)
        assert listed(await waits.chosen_async(None, other=numbers(3), first=False)) == [3]
        assert await waits.dropped_async(waits.Count.new()) is None
        assert await asyncio.gather(*(waits.spun_async(n) for n in range(200))) == list(range(200))

    asyncio.run(run())


def test_errors():
    async def run():
        try:
            await waits.chosen_async(None, numbers(3), True)
        except waits.PhaseException as error:
            assert error.error is waits.Phase.CLOSED
        else:
            raise AssertionError("no error")
        with raises(TypeError, "spun_async() argument 'rounds'"):
            await waits.spun_async("many")
        # What a refused call doesn't take stays.
        one = numbers(1)
        with raises(TypeError, "chosen_async() argument 'other'"):
            await waits.chosen_async(one, None, True)
        assert listed(one) == [1]
        one.free()

    asyncio.run(run())
    # Without a loop it takes nothing for good, and nothing waits for it.
    call = waits.spun_async(1)
    with raises(RuntimeError, "no running event loop"):
        call.send(None)


def test_cancel_first():
    """A call that is cancelled before a thread has it never runs, and drops what it took at once."""

    async def run():
        held = Held()
        asyncio.get_running_loop().set_default_executor(held)
        tasks = [asyncio.ensure_future(waits.chosen_async(numbers(1), numbers(2), True)) for _ in range(20)]
        await asyncio.sleep(0)
        for it in tasks:
            it.cancel()
        assert all(isinstance(it, asyncio.CancelledError) for it in await asyncio.gather(*tasks, return_exceptions=True))
        held.go.set()
        assert await waits.spun_async(3) == 3

    asyncio.run(run())


def test_cancelled_job():
    """What the package has below each call: it runs once, and not after it was cancelled."""
    native = waits._native
    job = native._chosen_async(numbers(1), numbers(2), True)
    assert listed(job.run()) == [1]
    with raises(RuntimeError, "cancelled"):
        job.run()
    job.cancel()
    job = native._chosen_async(numbers(1), numbers(2), True)
    job.cancel()
    job.cancel()
    with raises(RuntimeError, "cancelled"):
        job.run()
    # Nobody runs or cancels this one.
    native._chosen_async(numbers(1), numbers(2), True)


def test_races():
    """Calls that others cancel while they run, at each point of theirs. AddressSanitizer finds what then is lost or dropped twice."""
    native, order, ran = waits._native, random.Random(1), [0, 0]

    def job(rounds):
        kind = order.randrange(3)
        if kind == 0:
            return native._spun_async(rounds)
        return native._chosen_async(numbers(1) if kind == 1 else None, numbers(2), True)

    def run(it, start):
        start.wait()
        try:
            it.run()
        except waits.PhaseException:
            pass
        except RuntimeError:
            return 1
        return 0

    def cancel(it, start):
        start.wait()
        it.cancel()

    # Race the two operations, keeping thread creation outside the loop. Under
    # TSan, starting 3,000 threads can exhaust the watchdog before the calls finish.
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as workers:
        for _ in range(1500):
            it, start = job(order.randrange(300)), threading.Barrier(3)
            running = workers.submit(run, it, start)
            cancelling = workers.submit(cancel, it, start)
            start.wait()
            ran[running.result()] += 1
            cancelling.result()
    assert sum(ran) == 1500, ran


def test_cancel_storm():
    """The same through a loop, whose tasks are cancelled as their results come. What is cancelled while held ends so, and the rest completes."""

    async def mixed():
        held = Held()
        asyncio.get_running_loop().set_default_executor(held)
        calls = [waits.spun_async(n) if n % 2 else waits.chosen_async(numbers(n), numbers(2), True) for n in range(16)]
        tasks = [asyncio.ensure_future(it) for it in calls]
        try:
            await asyncio.sleep(0)
            for it in tasks[:8]:
                it.cancel()
            cancelled = await asyncio.gather(*tasks[:8], return_exceptions=True)
        finally:
            # The end of the loop waits for the thread, whatever failed.
            held.go.set()
        assert all(isinstance(it, asyncio.CancelledError) for it in cancelled), cancelled
        completed = await asyncio.gather(*tasks[8:])
        assert [it if n % 2 else listed(it) for n, it in enumerate(completed, 8)] == [n if n % 2 else [n] for n in range(8, 16)]

    async def run():
        order, ended = random.Random(2), [0, 0]
        for _ in range(60):
            calls = [waits.spun_async(order.randrange(20_000)) if n % 2 else waits.chosen_async(numbers(n), numbers(2), True) for n in range(16)]
            tasks = [asyncio.ensure_future(it) for it in calls]
            await asyncio.sleep(order.random() * 0.002)
            for it in tasks:
                if order.randrange(2):
                    it.cancel()
            for it in await asyncio.gather(*tasks, return_exceptions=True):
                assert isinstance(it, (int, waits.Vec_usize, asyncio.CancelledError)), repr(it)
                ended[isinstance(it, asyncio.CancelledError)] += 1
        # How many of each is up to the scheduler, so `mixed` is what has both.
        assert sum(ended) == 960, ended

    asyncio.run(mixed())
    asyncio.run(run())


def test_loops():
    """Loops of several threads share the library."""
    failed = []

    async def run():
        assert await asyncio.gather(*(waits.spun_async(n) for n in range(50))) == list(range(50))

    def thread():
        try:
            asyncio.run(run())
        except BaseException as error:
            failed.append(error)

    threads = [threading.Thread(target=thread) for _ in range(6)]
    for it in threads:
        it.start()
    for it in threads:
        it.join()
    assert not failed, failed


# ---- Each of these is a process.


def ends_plain():
    """Nothing asynchronous ran."""
    assert waits.spun(3) == 3


def ends_with_calls():
    """The end waits for a call that a daemon thread runs, whose thread needs the GIL right after it."""
    # About two seconds, with any sanitizer: far longer than this one takes to get to its hooks.
    start = time.monotonic()
    waits.spun(20_000_000)
    rounds, done, times = int(20_000_000 * 2 / (time.monotonic() - start)), [], []
    job = waits._native._spun_async(rounds)
    running = threading.Event()

    def run():
        running.set()
        done.append(job.run())

    def after():
        times.append(time.monotonic())
        thread.join()
        times.append(time.monotonic())
        assert done == [rounds]
        # So the library's own hook is what waited for the call.
        drained, joined = times[1] - times[0], times[2] - times[1]
        assert drained > 4 * joined, times

    thread = threading.Thread(target=run, daemon=True)
    thread.start()
    running.wait()
    time.sleep(0.05)
    at_last.append(after)
    atexit.register(lambda: times.append(time.monotonic()))


def ends_with_jobs():
    """Nothing runs or cancels a call that something still has, and the end doesn't wait for it."""
    global kept
    kept = waits._native._chosen_async(numbers(1), numbers(2), True)
    assert asyncio.run(waits.spun_async(3)) == 3


def ends_after_shutdown():
    """A call after the end of the runtime raises, and so does one that began before."""
    job = waits._native._spun_async(3)
    waits._native._shutdown()
    waits._native._shutdown()
    with raises(RuntimeError, "shut down"):
        job.run()
    with raises(RuntimeError, "shut down"):
        asyncio.run(waits.chosen_async(numbers(1), numbers(2), True))
    assert waits.spun(3) == 3


def forked(child):
    """What the child ends with, which leaves through `sys.exit` and so runs each hook."""
    # The thread of this one has a lock, which a fork would wait for.
    faulthandler.cancel_dump_traceback_later()
    pid = os.fork()
    arm(LIMIT / 2)
    if pid == 0:
        child()
        sys.exit(7)
    _, status = os.waitpid(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 7, (pid, status)


def forks_started():
    """In a fork of a process that made such a call, each call raises, and nothing is dropped."""
    gate, count, other = waits.Gate.new(), waits.Count.new(), waits.Count.new()
    # Its drop would wait for the gate, which stays closed.
    guest, items, ticket = gate.guest(), numbers(1, 2, 3), waits.ticket(7)
    exporter = waits.exporter(items, 1)
    view = items.read()
    source = numbers(4, 5)
    lent = source.read()
    job = waits._native._chosen_async(numbers(1), numbers(2), True)
    assert asyncio.run(waits.spun_async(3)) == 3

    def child():
        nonlocal gate, count, guest, items, exporter, view, job, ticket
        calls = [
            lambda: waits.live(),
            lambda: waits.spun(1),
            lambda: waits.Gate.new(),
            lambda: waits.Vec_usize.view(b""),
            lambda: gate.open(),
            lambda: gate.guest(),
            lambda: guest.visit(),
            lambda: guest.leave(),
            lambda: ticket.number(),
            lambda: ticket == ticket,
            lambda: len(items),
            lambda: items.read(),
            lambda: items.clone(),
            lambda: exporter.next(),
            lambda: waits.Phase.of(gate),
            lambda: waits.Phase.OPEN.is_open(),
            lambda: waits.dropped(count),
            lambda: job.run(),
            lambda: waits._native._spun_async(1),
            lambda: asyncio.run(waits.spun_async(1)),
            lambda: asyncio.run(waits.dropped_async(count)),
        ]
        for n, call in enumerate(calls):
            try:
                got = call()
            except RuntimeError as error:
                assert type(error) is RuntimeError and FORKED in str(error), f"{n}: {error!r}"
            else:
                raise AssertionError(f"call {n} gave {got!r}")
        # Memory that Python reads in place is there as before, but gives no other view of the library's.
        assert lent.tolist() == [4, 5]
        for _ in range(2):
            for it in gate, guest, count, items, exporter:
                assert it.free() is None
        job.cancel()
        view.release()
        lent.release()
        del gate, count, guest, items, exporter, view, job, ticket, calls, call
        gc.collect()
        # A fork of a fork is one too.
        forked(lambda: refuses(waits.live))

    def refuses(call):
        with raises(RuntimeError, FORKED):
            call()

    forked(child)
    # All is as before here.
    assert gate.waiting() == 0 and listed(items) == [1, 2, 3] and exporter.next() == 1
    assert listed(job.run()) == [1] and ticket.number() == 7 and count.after is not None
    gate.open()
    assert guest.visit() == 0
    assert asyncio.run(waits.dropped_async(other)) is None


def forks_first():
    """A fork of a process that made no such call may make its own, as may that process."""
    items = numbers(1, 2)

    def child():
        assert listed(items) == [1, 2]
        assert asyncio.run(waits.spun_async(3)) == 3
        assert listed(asyncio.run(waits.chosen_async(items, numbers(2), True))) == [1, 2]
        forked(lambda: grandchild())

    def grandchild():
        with raises(RuntimeError, FORKED):
            waits.live()

    forked(child)
    assert listed(items) == [1, 2]
    assert asyncio.run(waits.spun_async(3)) == 3


def forks_while_running():
    """A fork has none of the threads that run calls, and waits for none."""
    stop = threading.Event()

    def run():
        while not stop.is_set():
            waits._native._spun_async(20_000).run()

    threads = [threading.Thread(target=run) for _ in range(4)]
    for it in threads:
        it.start()

    def child():
        with raises(RuntimeError, FORKED):
            waits.spun(1)

    assert asyncio.run(waits.spun_async(3)) == 3
    for _ in range(10):
        forked(child)
    stop.set()
    for it in threads:
        it.join()


def alone(name):
    # What a fork leaves as it is, its AddressSanitizer would call lost.
    env = dict(os.environ)
    if not name.startswith("ends"):
        # The last of an option is the one that counts.
        env["ASAN_OPTIONS"] = ":".join(filter(None, [env.get("ASAN_OPTIONS"), "detect_leaks=0"]))
    command = [sys.executable, "-W", "ignore::DeprecationWarning", __file__, "--worker", name]
    # Allow one more LIMIT for native stacks and reaping after the test fails.
    arm(2 * LIMIT)
    if sys.platform == "linux":
        import watchdog

        watchdog.run(command, env, LIMIT, f"{HARNESS} {KIND} {name}")
    else:
        subprocess.run(command, env=env, timeout=LIMIT, check=True)


if __name__ == "__main__":
    # CPython prints what a hook or a thread raises, and ends as if nothing had.
    sys.unraisablehook = threading.excepthook = lambda it: (sys.__excepthook__(*it[:3]), os._exit(9))
    every = {name: it for name, it in list(globals().items()) if name.startswith(("test_", "ends_", "forks_"))}
    own = sys.argv[1:]
    if not hasattr(os, "fork"):
        every = {name: it for name, it in every.items() if not name.startswith("forks_")}
    if own[:1] == ["--worker"]:
        if sys.platform == "linux":
            import watchdog

            arm = watchdog.worker(int(own[2]))
        arm(LIMIT)
        every[own[1]]()
        sys.exit(0)
    print(f"{HARNESS} tasks.py {KIND}", file=sys.stderr, flush=True)
    took = {}
    for name in own or every:
        start = time.monotonic()
        if name.startswith("test_"):
            arm(LIMIT)
            every[name]()
        else:
            alone(name)
        took[name] = time.monotonic() - start
    faulthandler.cancel_dump_traceback_later()
    if not own:
        slowest = max(took, key=took.get)
        print(f"{KIND} passes {len(took)} tests of tasks in {sum(took.values()):.2f} s, of which {slowest} took {took[slowest]:.2f} s")
