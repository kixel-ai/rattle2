package org.kixel.rattle.gates

import kotlinx.coroutines.runBlocking
import org.kixel.rattle.gates.Bindings as G

/** The Kotlin fixture for the combined waits/lent library. */
fun main() = runBlocking {
    G.waits_Gate_new().use { gate ->
        val lender = gate.asRef()
        val guest = G.waits_Gate_guest(lender)
        check(G.waits_live() == 1L)
        check(G.waits_Guest_visits(guest.asRef()) == 0L)
        check(G.waits_Guest_visit(guest) == 0L)
        G.waits_Gate_open(lender)
        guest.close()
        check(G.waits_live() == 0L)
    }
    val marks = G.Vec_lent_Mark_new(2)
    G.Vec_lent_Mark_push(marks, G.lent_Mark_new(1))
    G.Vec_lent_Mark_push(marks, G.lent_Mark_new(2))
    check(G.lent_taken_async(marks) == 3L)
    println("Combined Kotlin gates fixture passed")
}
