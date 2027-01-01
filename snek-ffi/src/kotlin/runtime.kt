// Written by snek ffi. Do not edit.
package org.kixel.rattle.PREFIX

import java.lang.ref.PhantomReference
import java.lang.ref.ReferenceQueue
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ConcurrentHashMap

sealed interface Outcome<out T, out E> {
    data class Ok<T>(val value: T): Outcome<T, Nothing>
    data class Err<E>(val value: E): Outcome<Nothing, E>
}

// The library that a JAR has for this system, which only loads from a file, or else that of java.library.path or an APK.
private fun loadNative(name: String) {
    val system = System.getProperty("os.name").lowercase().let {
        when {
            it.startsWith("mac") -> "mac"
            it.startsWith("windows") -> "windows"
            it.startsWith("linux") -> "linux"
            else -> error("unsupported operating system: $it")
        }
    }
    val processor = when (System.getProperty("os.arch").lowercase()) {
        "aarch64", "arm64" -> "arm64"
        "x86_64", "amd64" -> "x64"
        else -> error("unsupported or 32-bit architecture: ${System.getProperty("os.arch")}")
    }
    val file = System.mapLibraryName(name)
    val packed = Lifetime::class.java.getResourceAsStream("/lib/$system-$processor/$file")
    if (packed == null) return System.loadLibrary(name)
    packed.use { from ->
        val windows = system == "windows"
        val prefix = "snek-$name-"
        if (windows) {
            // Windows holds a loaded DLL open even during deleteOnExit. Only
            // mark it for a later JVM once System.load has finished with it.
            val temporary = java.io.File(System.getProperty("java.io.tmpdir"))
            temporary.listFiles { it ->
                it.name.startsWith(prefix) && it.name.endsWith("-$file.loaded")
            }?.forEach { marker ->
                val dll = java.io.File(temporary, marker.name.removeSuffix(".loaded"))
                if (!dll.exists() || dll.delete()) marker.delete()
            }
        }
        val own = java.io.File.createTempFile(prefix, "-$file")
        own.deleteOnExit()
        own.outputStream().use { from.copyTo(it) }
        System.load(own.path)
        if (windows) java.io.File(own.path + ".loaded").createNewFile()
    }
}

private fun statusMessage(status: Int) = when (status) {
    1 -> "a handle's value was moved out"
    2 -> "a handle is borrowed exclusively"
    3 -> "a handle is already borrowed"
    6 -> "a borrow is invalid because its lender was borrowed exclusively, moved out, or freed"
    else -> "an unknown native status"
}

class BindingError(val status: Int): IllegalStateException("Native borrow refused ($status): ${statusMessage(status)}")

// Never hold the monitor across native code. The drop of a Guest can itself wait for a Gate.
internal class Lifetime(private val pointer: Long, private val free: (Long, Long) -> Unit): Runnable {
    private var closed = false
    private var users = 0

    @Synchronized fun pin(): Long {
        check(!closed) { "Closed handle" }
        users++
        return pointer
    }

    @Synchronized fun pinIfOpen(): Long? = if (closed) null else pin()

    fun release() {
        if (synchronized(this) { --users == 0 && closed }) drop()
    }

    override fun run() {
        if (synchronized(this) {
            if (closed) return
            closed = true
            users == 0
        }) drop()
    }

    private fun drop() {
        val frame = frames.get()
        frame.b.putLong(0, pointer)
        free(frame.base, frame.base)
    }
}

private val cleanupQueue = ReferenceQueue<Handle>()

// The queue holds no reference until the owner dies. Keep the phantom itself alive
// until explicit close or collection. It must never point back to its owner.
private val live = ConcurrentHashMap.newKeySet<Cleanup>()
private class Cleanup(handle: Handle, private val lifetime: Lifetime): PhantomReference<Handle>(handle, cleanupQueue) {
    fun clean() {
        live.remove(this)
        clear()
        // `run` is idempotent. Always execute it after removing the reference so
        // a close race cannot strand the native lifetime between those operations.
        lifetime.run()
    }
}

// PhantomReference works on the Android API levels where java.lang.ref.Cleaner does not.
private val cleanupThread = Thread {
    while (true) {
        try { (cleanupQueue.remove() as Cleanup).clean() }
        catch (_: InterruptedException) {}
    }
}.apply { isDaemon = true; name = "rattle-jni-cleaner"; start() }

sealed class Handle protected constructor() : AutoCloseable {
    internal abstract val life: Lifetime
    protected open fun beforeClose() {}
    abstract class Owner internal constructor(final override val life: Lifetime): Handle() {
        private val cleanup = Cleanup(this, life)
        init {
            live.add(cleanup)
        }
        final override fun close() {
            beforeClose()
            cleanup.clean()
        }
    }
}

// A borrow keeps its root alive, even across further loans. Only a checked native
// operation may follow its address. Direct JVM storage remains reachable through a call.
internal class Loan(val root: Any, val at: Long, val length: Long, val node: Long, val epoch: Long)

private class Frame {
    val b = ByteBuffer.allocateDirect(FRAME_SIZE).order(ByteOrder.nativeOrder())
    val base = addressOf(b)
    private var storage: ByteBuffer? = null
    private val roots = arrayOfNulls<Any>(ROOT_COUNT)
    private var count = 0

    fun owner(offset: Int, handle: Handle): Long {
        val word = pin(handle)
        b.putLong(offset, word)
        return base + offset
    }

    fun pin(handle: Handle): Long {
        val word = handle.life.pin()
        roots[count++] = handle
        return word
    }

    fun borrow(offset: Int, loan: Loan): Long {
        val root = loan.root
        if (root is Handle) pin(root) else roots[count++] = root
        b.putLong(offset, loan.at)
        b.putLong(offset + 8, loan.length)
        b.putLong(offset + 16, loan.node)
        b.putLong(offset + 24, loan.epoch)
        return base + offset
    }

    fun bufferAddress(buffer: ByteBuffer): Long {
        roots[count++] = buffer
        return addressOf(buffer)
    }

    fun scratch(size: Int): ByteBuffer {
        val buffer = storage?.takeIf { it.capacity() >= size }
            ?: ByteBuffer.allocateDirect(maxOf(1, size)).also { storage = it }
        buffer.clear()
        buffer.limit(size)
        return buffer
    }

    fun read(offset: Int, root: Any) = Loan(root, b.getLong(offset), b.getLong(offset + 8),
        b.getLong(offset + 16), b.getLong(offset + 24))

    fun done() {
        while (count != 0) {
            val root = roots[--count]
            roots[count] = null
            if (root is Handle) root.life.release()
        }
    }

    fun checkStatus(offset: Int) {
        val status = b.getInt(offset)
        if (status != 0) throw BindingError(status)
    }
}

private val frames = ThreadLocal.withInitial { Frame() }
private inline fun <T> call(body: Frame.() -> T): T {
    val frame = frames.get()
    try { return frame.body() } finally { frame.done() }
}

private fun addressOf(b: ByteBuffer): Long {
    require(b.isDirect)
    return Native.address(b).also { check(it != 0L) { "JVM has no direct buffer support" } }
}

private fun direct(bytes: ByteArray): ByteBuffer =
    ByteBuffer.allocateDirect(maxOf(1, bytes.size)).apply { put(bytes); flip() }

private fun copy(loan: Loan, operation: (Long, Long, Long, Long, Long) -> Unit): ByteArray {
    require(loan.length in 0..Int.MAX_VALUE.toLong())
    val bytes = ByteArray(loan.length.toInt())
    val buffer = frames.get().scratch(bytes.size)
    transfer(loan, buffer, operation)
    buffer.get(bytes)
    return bytes
}

private fun transfer(loan: Loan, buffer: ByteBuffer, operation: (Long, Long, Long, Long, Long) -> Unit) {
    call {
        b.putInt(32, 0)
        operation(base, borrow(0, loan), bufferAddress(buffer), loan.length, base + 32)
        checkStatus(32)
    }
}
