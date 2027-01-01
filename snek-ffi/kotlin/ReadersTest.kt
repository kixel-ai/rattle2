package org.kixel.rattle.moq_track

import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.take
import kotlinx.coroutines.flow.toList
import kotlinx.coroutines.runBlocking
import org.kixel.rattle.moq_track.Bindings as B

fun main() = runBlocking {
    check(runCatching { B.Vec_Range_new(-1) }.exceptionOrNull() is IllegalArgumentException)
    B.Vec_Range_new(1).use { ranges ->
        fun reject(view: Vec_RangeRef, index: Long) {
            check(runCatching { B.Vec_Range_get(view, index) }.exceptionOrNull() is IllegalArgumentException)
        }
        reject(ranges.asRef(), 0)
        val item = SnekRange(Start.Start_Oldest, 9, 0, Order.Order_Ascending)
        B.Vec_Range_push(ranges, item)
        val view = ranges.asRef()
        reject(view, -1)
        reject(view, view.size)
        check(B.Vec_Range_get(view, 0) == item)
    }
    B.Engine_new(B.Config_new(4096)).use { engine ->
        val pump = engine.readers
        val track = checkNotNull(B.Engine_open_track(engine, null, 1, true))
        fun reader() = checkNotNull(B.Engine_open_reader(engine, track, 1, 9, 100))
        val retired = reader()
        val waiting = async(start = CoroutineStart.UNDISPATCHED) { pump.stepsCopy(retired).toList() }
        check(!waiting.isCompleted)
        waiting.cancelAndJoin()
        check(B.Engine_poll(engine, retired, 0) is Step.Step_End)
        val cancelled = reader()
        val early = reader()
        val live = reader()
        check(cancelled != early)
        B.Engine_ask(engine, early, SnekRange(Start.Start_Oldest, 9, 0, Order.Order_Ascending))
        val event = B.Engine_pop_event(engine) as Event.Event_Asked
        check(event.track !== track && event.track == track)
        check(hashMapOf(track to early)[event.track] == early)
        check(event == Event.Event_Asked(track))
        val abort = async(start = CoroutineStart.UNDISPATCHED) { pump.nextCopy(cancelled) }
        check(!abort.isCompleted)
        val wait = pump.request(early)
        val flow = async(start = CoroutineStart.UNDISPATCHED) { pump.stepsCopy(live).take(2).toList() }
        check(!flow.isCompleted)
        abort.cancelAndJoin()
        check(B.Engine_poll(engine, cancelled, 0) is Step.Step_End)
        pump.change {
            val group = checkNotNull(B.Engine_begin(it, track, 1))
            checkNotNull(B.Engine_write(it, group, BytesRef.copyOf(byteArrayOf(1, 2, 3)), 0))
            check(B.Engine_finish(it, group))
        }
        // The wake was popped and delivered before this continuation even began waiting.
        check(wait.await() == null)
        check(pump.nextCopy(early).step == Step.Step_Group(1))
        val steps = flow.await()
        check(steps.first().step == Step.Step_Group(1))
        check(steps.last().step is Step.Step_Chunk)
        check(steps.last().bytes!!.contentEquals(byteArrayOf(1, 2, 3)))
        check(B.Engine_poll(engine, live, 0) is Step.Step_End)
        pump.change { B.Engine_close_track(it, track) }
        check(pump.stepsCopy(early).toList().last().step is Step.Step_End)
        check(B.Engine_pop_woken(engine) == null)
    }
    B.Engine_new(B.Config_new(4096)).use { engine ->
        val pump = engine.readers
        val track = checkNotNull(B.Engine_open_track(engine, null, 1, true))
        val reader = checkNotNull(B.Engine_open_reader(engine, track, 1, 9, 100))
        val group = checkNotNull(B.Engine_begin(engine, track, 1))
        checkNotNull(B.Engine_write(engine, group, BytesRef.copyOf(byteArrayOf(42)), 0))
        check(pump.nextCopy(reader).step == Step.Step_Group(1))
        val writer = async(start = CoroutineStart.UNDISPATCHED) { pump.hold(group, 0, 0) }
        check(!writer.isCompleted)
        val snapshot = pump.nextCopy(reader)
        check(B.Engine_pop_woken(engine) == null)
        writer.await()
        val closing = async(start = CoroutineStart.UNDISPATCHED) { pump.stepsCopy(reader).toList() }
        check(!closing.isCompleted)
        engine.close()
        closing.join()
        check(closing.isCancelled)
        check(snapshot.bytes!!.contentEquals(byteArrayOf(42)))
    }
    println("Cancellation, wake before await, writer wake, chunk copies, Flow and engine shutdown passed")
}
