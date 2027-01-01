package org.kixel.rattle.gates

import java.io.File
import java.util.concurrent.CancellationException
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.*
import org.kixel.rattle.gates.Bindings as G

private fun marks(vararg numbers: Long): Vec_lent_Mark =
    G.Vec_lent_Mark_new(numbers.size.toLong()).also { all -> numbers.forEach { G.Vec_lent_Mark_push(all, G.lent_Mark_new(it)) } }

private fun Vec_lent_Mark.sum(): Long = G.lent_taken(this)
private fun Outcome<Vec_lent_Mark, Vec_lent_Mark>.owner() = when (this) { is Outcome.Ok -> value; is Outcome.Err -> value }

private suspend fun refused(block: suspend () -> Unit): BindingError {
    try { block() } catch (why: BindingError) { return why }
    error("a moved handle was accepted")
}

private fun collect() = repeat(2) { System.gc(); System.runFinalization() }
private fun resident(): Long? = File("/proc/self/status").takeIf { it.canRead() }
    ?.useLines { all -> all.firstOrNull { it.startsWith("VmRSS:") } }?.filter(Char::isDigit)?.toLong()

private suspend fun answers() {
    check(G.lent_taken_async(marks(1, 2, 3)) == 6L)
    // A zero counts as one more.
    check(G.lent_taken_async(marks(0, 4294967295)) == 0L)
    check(G.lent_either_async(marks(1), marks(2), true).sum() == 1L)
    check(G.lent_either_async(marks(1), marks(2), false).sum() == 2L)
    val ok = G.lent_routed_async(marks(3), true)
    check(ok is Outcome.Ok && ok.value.sum() == 3L)
    val err = G.lent_routed_async(marks(4), false)
    check(err is Outcome.Err && err.value.sum() == 4L)
    // Many at once, each with its own frame.
    coroutineScope {
        val all = List(2000) { i -> async(if (i % 2 == 0) Dispatchers.Default else Dispatchers.Unconfined) { G.lent_taken_async(marks(i + 1L, 1)) } }
        all.forEachIndexed { i, it -> check(it.await() == i + 2L) }
    }
}

private suspend fun refusals() {
    val gone = marks(1)
    check(G.lent_taken_async(gone) == 1L)
    refused { G.lent_taken_async(gone) }
    val kept = marks(7)
    // The second is refused, so the first one comes back.
    refused { G.lent_either_async(kept, gone, true) }
    refused { G.lent_either_async(kept, kept, true) }
    check(kept.sum() == 7L)
    val closed = marks(1).also { it.close() }
    check(runCatching { G.lent_taken_async(closed) }.exceptionOrNull() is IllegalStateException)
}

private suspend fun alreadyCancelled() = coroutineScope {
    val kept = marks(5)
    launch(start = CoroutineStart.UNDISPATCHED) {
        coroutineContext.cancel()
        try {
            G.lent_taken_async(kept)
            error("a cancelled coroutine began a call")
        } catch (_: CancellationException) {
        }
    }.join()
    check(kept.sum() == 5L) { "a cancelled coroutine moved its argument" }
}

// Each delay lets the cancellation come before, during or after the call, and on its way back to the coroutine.
private suspend fun races(large: Vec_lent_Mark) = coroutineScope {
    val won = AtomicInteger()
    val lost = AtomicInteger()
    repeat(6000) { i ->
        val given = G.Vec_lent_Mark_clone(large.asRef())
        val job = launch(if (i % 3 == 0) Dispatchers.Unconfined else Dispatchers.Default) {
            try {
                when (i % 3) {
                    0 -> G.lent_either_async(given, marks(1), i % 2 == 0).close()
                    1 -> G.lent_routed_async(given, i % 2 == 0).owner().close()
                    else -> G.lent_taken_async(given)
                }
                won.incrementAndGet()
            } catch (why: CancellationException) {
                lost.incrementAndGet()
                throw why
            }
        }
        repeat(i % 97 * 40) { Thread.onSpinWait() }
        val twin = if (i % 5 == 0) launch(Dispatchers.Default) { job.cancel() } else null
        job.cancelAndJoin()
        twin?.join()
        given.close()
    }
    check(won.get() > 0 && lost.get() > 0) { "one side won each race: ${won.get()} calls, ${lost.get()} cancellations" }
    println("Cancellation against completion: ${won.get()} calls and ${lost.get()} cancellations won")
}

// Nothing but the call has its arguments, while the collector runs and others close what it moved.
private suspend fun keepAlive(large: Vec_lent_Mark) = coroutineScope {
    val done = AtomicBoolean()
    val collector = launch(Dispatchers.IO) { while (!done.get()) collect() }
    val expected = G.Vec_lent_Mark_clone(large.asRef()).sum()
    List(8) {
        launch(Dispatchers.Default) {
            repeat(150) { i ->
                check(G.lent_taken_async(G.Vec_lent_Mark_clone(large.asRef())) == expected)
                // The answer has no owner but the coroutine.
                check(G.lent_either_async(marks(8, i + 1L), marks(1), true).sum() == i + 9L)
                val shared = marks(2)
                val closer = launch { shared.close() }
                // Whichever is first: the call has the value, or it is closed or refused.
                val gave = runCatching { G.lent_taken_async(shared) }
                closer.join()
                gave.onFailure { check(it is IllegalStateException || it is BindingError) { it } }.onSuccess { check(it == 2L) }
            }
        }
    }.joinAll()
    done.set(true)
    collector.join()
}

// What a lost race drops is native memory, which no collection would report: 6000 lists of 128 KiB are 750 MiB.
fun main() = runBlocking {
    // Refused outright, enqueued before throwing, or already running before throwing.
    for (whenThrown in 0..2) {
        var queued: Runnable? = null
        var ran = 0
        var cancelled = 0
        val failure = IllegalStateException("rejected")
        val result = runCatching {
            dispatchTask({
                if (whenThrown > 0) queued = it
                if (whenThrown == 2) it.run()
                throw failure
            }, { ran++ }, { cancelled++ })
        }
        check(result.exceptionOrNull() === failure)
        queued?.run()
        check(ran + cancelled == 1 && (ran == 1) == (whenThrown == 2))
    }
    answers()
    refusals()
    alreadyCancelled()
    val large = G.Vec_lent_Mark_new(16384)
    repeat(16384) { G.Vec_lent_Mark_push(large, G.lent_Mark_new(it + 1L)) }
    races(large)
    collect()
    val before = resident()
    races(large)
    collect()
    val after = resident()
    if (before != null && after != null) check(after - before < 256 * 1024) { "grew from $before to $after KiB" }
    keepAlive(large)
    large.close()
    println("Async answers, refusals, cancellation and keep-alive passed")
}
