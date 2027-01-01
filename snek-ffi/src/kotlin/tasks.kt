
private class TaskGiven<T>(val value: T)

private class TaskStarted(val task: Long, val work: Long)

// What a worker made. The coroutine takes it, unless its cancellation came first: then whichever of the two is last drops it.
private class TaskAnswer<T>(private val drop: (T) -> Unit) {
    private var given: TaskGiven<T>? = null
    private var isAbandoned = false

    fun put(it: TaskGiven<T>) {
        if (synchronized(this) {
            if (!isAbandoned) given = it
            isAbandoned
        }) drop(it.value)
    }

    fun take(): T = synchronized(this) { checkNotNull(given).also { given = null }.value }

    fun abandon() {
        synchronized(this) {
            isAbandoned = true
            given.also { given = null }
        }?.let { drop(it.value) }
    }
}

// A cancellation can come at any time, also once the worker has freed the task. The pin keeps it for as long as this call.
private fun cancel(task: Lifetime) {
    val word = task.pinIfOpen() ?: return
    try {
        val frame = frames.get()
        frame.b.putLong(0, word)
        Native.PREFIX_task_cancel(frame.base, frame.base)
    } finally {
        task.release()
    }
}

// A dispatcher can enqueue work before it throws. Only the winner may consume the native work.
internal fun dispatchTask(dispatch: (Runnable) -> Unit, worker: () -> Unit, rejected: () -> Unit) {
    val claimed = java.util.concurrent.atomic.AtomicBoolean()
    try {
        dispatch(Runnable { if (claimed.compareAndSet(false, true)) worker() })
    } catch (why: Throwable) {
        if (claimed.compareAndSet(false, true)) rejected()
        throw why
    }
}

// `start` moves the arguments into the work, which `run` has to end once, whatever happens. It gives nothing if the cancellation won.
// Only this keeps JVM objects, and native code has no reference to any.
private suspend fun <T> asynchronous(start: () -> TaskStarted, run: (Long) -> TaskGiven<T>?, drop: (T) -> Unit): T {
    // A coroutine that is cancelled already moves nothing.
    currentCoroutineContext().ensureActive()
    val answer = TaskAnswer(drop)
    try {
        suspendCancellableCoroutine<Unit> { waiter ->
            val started = start()
            val task = Lifetime(started.task, Native::PREFIX_task_free)
            waiter.invokeOnCancellation { cancel(task) }
            dispatchTask({ Dispatchers.Default.dispatch(EmptyCoroutineContext, it) }, {
                waiter.resumeWith(runCatching {
                    try { run(started.work)?.let(answer::put) } finally { task.run() }
                    Unit
                })
            }, {
                // Cancellation makes the worker skip the export and drop its arguments.
                try {
                    cancel(task)
                    run(started.work)?.let { drop(it.value) }
                } finally { task.run() }
            })
        }
    } catch (why: Throwable) {
        // What was done by now may have been cancelled on its way back.
        answer.abandon()
        throw why
    }
    return answer.take()
}
