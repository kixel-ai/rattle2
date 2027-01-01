// Written by snek ffi. The only native state of a wait is its numeric key.
package org.kixel.rattle.PREFIX

import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flow

/** A snapshot. Only a Chunk carries bytes. */
class ReaderStep internal constructor(val step: STEP, val bytes: ByteArray?)

/**
 * Run all engine commands through this pump while it is in use. The pump owns
 * POLL, HOLD and POP and their shared token space. Use one consumer per reader
 * and one writer per group.
 */
class ReaderPump internal constructor(private val engine: ENGINE) {
    private val pending = mutableMapOf<Long, CompletableDeferred<Unit>>()
    private var next = 0L
    private var stopped = false

    // Never resume a continuation under the engine lock. A wake may happen between poll
    // and await, and CompletableDeferred remembers it even when nobody is suspended yet.
    fun <T> change(operation: (ENGINE) -> T): T {
        val ready = mutableListOf<CompletableDeferred<Unit>>()
        try {
            return synchronized(this) {
                if (stopped) throw CancellationException("Engine closed")
                try { operation(engine) } finally {
                    while (!stopped) {
                        val token = Bindings.POP(engine) ?: break
                        pending.remove(token)?.let(ready::add)
                    }
                }
            }
        } finally { ready.forEach { it.complete(Unit) } }
    }

    internal fun shutdown() {
        val waiting = synchronized(this) {
            if (stopped) return
            stopped = true
            pending.values.toList().also { pending.clear() }
        }
        // Lifetime drops the engine after active raw calls release their pins.
        // Cancel every coroutine, even if its waker left the native queue.
        waiting.forEach { it.cancel(CancellationException("Engine closed")) }
    }

    // Install the signal before change drains the queue. A poll may also free a writer.
    internal inner class Request<T : Any>(command: (ENGINE, Long) -> T?) {
        private val signal = CompletableDeferred<Unit>()
        private var token = 0L
        private val result = change { e ->
            do { next++ } while (next in pending)
            token = next
            pending[token] = signal
            var waiting = false
            try {
                command(e, token).also { waiting = it == null }
            } finally { if (!waiting) pending.remove(token) }
        }

        suspend fun await(): T? {
            if (result != null) return result
            try { signal.await() }
            finally { synchronized(this@ReaderPump) { pending.remove(token) } }
            return null
        }
    }

    /** Wait until the writer may proceed. A wake means to check again. */
    suspend fun hold(group: GROUP, partial: Long, window: Long) {
        while (true) {
            currentCoroutineContext().ensureActive()
            if (Request { e, token ->
                if (Bindings.HOLD(e, group, partial, window, token)) null else Unit
            }.await() != null) return
        }
    }

    internal fun request(reader: READER) = Request { e, token ->
        when (val step = Bindings.POLL(e, reader, token)) {
            is STEP.STEP_Wait -> null
            // Copy under the lock before even POP can invalidate the engine loan.
            is STEP.STEP_Chunk -> ReaderStep(step, checkNotNull(Bindings.BYTES(e.asRef(), reader)).copy())
            else -> ReaderStep(step, null)
        }
    }

    private fun closeReader(reader: READER) {
        try { change { Bindings.CLOSE(it, reader) } }
        catch (closed: CancellationException) { if (!synchronized(this) { stopped }) throw closed }
    }

    private suspend fun next(reader: READER): ReaderStep {
        while (true) {
            currentCoroutineContext().ensureActive()
            request(reader).await()?.let { return it }
        }
    }

    /** Copy the next chunk, if any. Cancellation retires this reader. */
    suspend fun nextCopy(reader: READER): ReaderStep {
        return try { next(reader) }
        catch (cancelled: CancellationException) { closeReader(reader); throw cancelled }
    }

    /** Owns the reader until end, cancellation or a downstream operator such as take. */
    fun stepsCopy(reader: READER): Flow<ReaderStep> = flow {
        try {
            while (true) {
                val result = next(reader)
                emit(result)
                if (result.step is STEP.STEP_End) break
            }
        } finally { closeReader(reader) }
    }
}
