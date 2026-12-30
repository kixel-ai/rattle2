// Same inputs and seven rounds of 50,000 operations as snek-ffi/python/measure.py. Reuse direct
// input buffers. Include explicit close of each owned result, including moved handles.
import org.kixel.rattle.snek_moq.*
import org.kixel.rattle.snek_moq.Bindings as B
import java.nio.ByteBuffer
import kotlin.time.measureTime

private fun words(vararg values: Int) =
    ByteBuffer.allocate(4 * values.size).apply { values.forEach { putInt(it) } }.array()
private fun box(name: String, body: ByteArray) = words(body.size + 8) + name.encodeToByteArray() + body
private fun fragment(payload: ByteArray): BytesRef {
    fun moof(offset: Int) = box("moof", box("mfhd", words(0, 1)) + box("traf",
        box("tfhd", words(0x020000, 1)) + box("tfdt", words(0, 90000)) +
        box("trun", words(0x701, 1, offset, 3000, payload.size, 0x02000000))))
    return BytesRef.copyOf(moof(moof(0).size + 8) + box("mdat", payload))
}

private fun <T> Outcome<T, *>.ok(): T = (this as Outcome.Ok).value

private fun bench(name: String, action: () -> Unit) {
    val rounds = List(7) { measureTime { repeat(50_000) { action() } }.inWholeNanoseconds / 50_000 }
    println("$name | ${rounds.sorted()[3]} ns")
}

fun main() {
    val payload = ByteArray(1200) { 7 }
    val input = BytesRef.copyOf(payload)
    val version = wire_Version.wire_Version_Lite07
    fun group() = B.wire_Message_new_group(wire_Group(3, 70_000, 0))
    fun datagram() = B.Bytes_clone(input).use { bytes ->
        B.wire_Datagram_from_fields(3, null, 90_000, bytes).use { B.wire_Message_new_datagram(it) }
    }
    fun write(message: wire_Message) = message.use { B.wire_write(version, it).ok() }
    val g = write(group()).use { BytesRef.copyOf(it.asRef().copy()) }
    val d = write(datagram()).use { BytesRef.copyOf(it.asRef().copy()) }
    bench("Read GROUP") {
        B.wire_read(version, wire_Kind.wire_Kind_Group, g).ok().use {
            check(B.wire_Message_get_group(B.wire_Read_get_message(it.asRef()))?.key == 70_000L)
        }
    }
    bench("Write GROUP") { write(group()).use { check(it.asRef().size == g.size) } }
    bench("Read datagram") {
        B.wire_read(version, wire_Kind.wire_Kind_Datagram, d).ok().use {
            val item = checkNotNull(B.wire_Message_get_datagram(B.wire_Read_get_message(it.asRef())))
            check(B.wire_Datagram_get_payload(item).size == input.size)
        }
    }
    bench("Write datagram") { write(datagram()).use { check(it.asRef().size == d.size) } }
    B.slab_Cache_new(65536, 64, 1L shl 20).use { cache ->
        val track = checkNotNull(B.slab_Cache_open(cache))
        var newest = checkNotNull(B.slab_Cache_begin(cache, track))
        var pushed = 0
        fun push() {
            if (++pushed % 50 == 0) newest = checkNotNull(B.slab_Cache_begin(cache, track))
            check(B.slab_Cache_push(cache, newest, input))
        }
        push()
        bench("Put frame", ::push)
        bench("Get frame") { check(B.slab_Cache_chunk(cache.asRef(), newest, 0)?.size == input.size) }
    }
    val scale = checkNotNull(B.mux_Timescale_new(90_000))
    val video = B.mux_Track_new(scale, true, B.mux_Defaults_new(0, 0, 0))
    val mp4 = fragment(payload)
    val unit = BytesRef.copyOf(byteArrayOf(0, 0, 0, 1, 0x65) + payload.drop(5).toByteArray())
    bench("Read fragment") {
        B.mux_fragment_frames(mp4, null, video).ok().use { check(it.asRef().size == 1L) }
    }
    bench("Find unit") {
        B.mux_annexb_units(unit, true).use { check(B.mux_Units_get_all(it.asRef()).size == 1L) }
    }
    bench("Rescale time") {
        check(B.mux_Timestamp_ticks(checkNotNull(B.mux_Timestamp_new(90_000, scale)), scale) == 90_000L)
    }
    fun text(s: String) = SnekStringRef.copyOf(s.encodeToByteArray())
    fun names(s: String) = B.Vec_String_new(1).also { names ->
        B.String_clone(text(s)).use { B.Vec_String_push(names, it) }
    }
    val path = text("customer/room")
    val claims = B.String_clone(path).use { root -> names("camera").use { pub ->
        names("").use { sub -> B.auth_Claims_from_fields(root, pub, sub) }
    } }
    claims.use {
        bench("Authorize path") {
            B.auth_Claims_clone(claims.asRef()).use { copy -> B.auth_Claims_authorize(copy, path).ok().close() }
        }
    }
}
