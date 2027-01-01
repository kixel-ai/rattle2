package org.kixel.rattle.gates

import java.util.concurrent.CountDownLatch
import java.util.concurrent.FutureTask
import org.kixel.rattle.gates.Bindings as G

// FutureTask propagates failures in any worker to the test runner.
private fun <T> worker(block: () -> T) = FutureTask<T> { block() }.also { Thread(it).start() }

fun main() {
    G.waits_Gate_new().use { gate ->
        val lender = gate.asRef()
        val count = G.waits_Count_new()
        val ref = count.asRef()
        val active = worker { G.waits_Count_after(ref, lender) }
        while (G.waits_Gate_waiting(lender) == 0L) Thread.yield()
        // after has entered native code. Closing the count must neither wait for the gate
        // nor release the storage being used by the blocked call.
        val start = CountDownLatch(1)
        val closers = List(8) { worker {
            start.await()
            count.close()
            check(runCatching { count.asRef() }.exceptionOrNull() is IllegalStateException)
        } }
        val visits = List(8) { worker {
            start.await()
            val refused = runCatching { G.waits_Count_after(ref, lender) }.exceptionOrNull()
            check(refused is IllegalStateException)
        } }
        start.countDown()
        closers.forEach { it.get() }
        visits.forEach { it.get() }
        check(runCatching { count.asRef() }.exceptionOrNull() is IllegalStateException)
        val guest = G.waits_Gate_guest(lender)
        check(G.waits_live() == 1L)
        val drop = worker { guest.close() }
        while (G.waits_Gate_waiting(lender) != 2L) Thread.yield()
        check(G.waits_live() == 1L)
        val double = worker { guest.close() }
        G.waits_Gate_open(lender)
        drop.get()
        double.get()
        check(active.get() == 0L)
        check(G.waits_live() == 0L)
        check(G.waits_Gate_waiting(lender) == 0L)
        check(runCatching { G.waits_Guest_visit(guest) }.exceptionOrNull() is IllegalStateException)
        val many = List(65) { G.waits_Gate_guest(lender) }
        check(G.waits_Guest_visit(many.first()) == 0L)
        many.forEach { it.close() }
        check(G.waits_live() == 0L)
    }
    println("Close during a call, concurrent close, blocking drop and bulk close passed")
}
