package org.kixel.rattle.gates

import java.nio.ByteBuffer
import org.kixel.rattle.gates.Bindings as G

private const val EXCLUSIVE = 2
private const val BORROWED = 3
private const val OUTLIVED = 6

private fun refuses(status: Int, block: () -> Unit) {
    val why = runCatching(block).exceptionOrNull()
    check(why is BindingError && why.status == status) { "expected status $status, not $why" }
}

private fun ByteBuffer.part(from: Int, count: Int): ByteBuffer = duplicate().apply { position(from).limit(from + count) }.slice()

private fun ByteBuffer.says(vararg expected: Byte) = check(expected.indices.all { get(it) == expected[it] } && capacity() == expected.size)

/** Views of one buffer that a call would let alias, and borrows of what is gone. */
fun main() {
    val own = ByteBuffer.allocateDirect(4).apply { put(byteArrayOf(1, 2, 3, 4)).clear() }
    val first = own.part(0, 3)
    val last = own.part(1, 3)
    refuses(EXCLUSIVE) { G.lent_exchange(BytesMut.view(first), BytesMut.view(last)) }
    refuses(EXCLUSIVE) { G.lent_exchange(BytesMut.view(own.part(0, 4)), BytesMut.view(own.part(0, 4))) }
    refuses(BORROWED) { G.lent_copied(BytesMut.view(first), BytesRef.view(last)) }
    refuses(BORROWED) { G.lent_copied(BytesMut.view(last), BytesRef.view(first)) }
    own.says(1, 2, 3, 4)
    // What only touches is apart, and so is what is empty.
    G.lent_exchange(BytesMut.view(own.part(0, 2)), BytesMut.view(own.part(2, 2)))
    own.says(3, 4, 1, 2)
    G.lent_copied(BytesMut.view(own.part(0, 2)), BytesRef.view(own.part(2, 2)))
    own.says(1, 2, 1, 2)
    G.lent_exchange(BytesMut.view(own.part(0, 4)), BytesMut.view(own.part(2, 0)))

    // Nothing could check a borrow of the caller's own bytes later, so none comes back.
    refuses(OUTLIVED) { G.lent_same(BytesRef.view(own)) }

    val kept = G.Bytes_clone(BytesRef.copyOf(byteArrayOf(5, 6)))
    val lent = kept.asRef()
    check(G.lent_same(lent).copy().contentEquals(byteArrayOf(5, 6)))
    val one = kept.asMut()
    refuses(OUTLIVED) { G.lent_exchange(one, kept.asMut()) }
    kept.close()
    check(runCatching { kept.asRef() }.exceptionOrNull() is IllegalStateException)
    check(runCatching { lent.copy() }.exceptionOrNull() is IllegalStateException)
    println("Overlapping views, a returned view and stale borrows are refused")
}
