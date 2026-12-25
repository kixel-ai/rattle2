// As test.c, from Go. The recorded calls have what each function gives alone.

package replay

import (
	"testing"
	"unsafe"

	moq "replay/go/rattle2moq"
)

func place(it moq.BytesRef) (out unsafe.Pointer) {
	check(it.Read(func(it []byte) { out = unsafe.Pointer(&it[0]) }) == nil, "a borrow can be read")
	return out
}

func TestBetweenCrates(t *testing.T) {
	unit := append([]byte{0, 0, 1, 0x65}, make([]byte, 5000)...)
	prefixed := must(moq.MuxToLengthPrefixed(moq.Bytes_View(unit))).Value
	made := place(must(prefixed.AsRef()))

	// It moves into a message of `wire`, and stays where it is.
	datagram := must(moq.WireDatagram_FromFields(3, moq.Option[uint64]{}, 4, prefixed))
	message := must(moq.WireMessage_NewDatagram(datagram))
	inside := must(must(message.AsRef().GetDatagram()).Value.GetPayload())
	check(place(inside) == made, "the payload stays")

	// `slab` takes what `wire` writes, and `wire` reads what `slab` has.
	wanted := must(message.AsRef().Clone())
	written := must(moq.WireWrite(moq.WireVersion_Lite07, message)).Value
	cache := moq.NewSlabCache(1<<16, 4, 1<<20)
	group := must(cache.Begin(must(cache.Open()).Value)).Value
	check(must(cache.Push(group, must(written.AsRef()))), "a frame fits")
	chunk := must(cache.AsRef().Chunk(group, 0)).Value
	read := must(moq.WireRead_(moq.WireVersion_Lite07, moq.WireKind_Datagram, chunk))
	check(read.Ok && must(must(read.Value.AsRef().GetMessage()).Equal(wanted.AsRef())), "it comes back")
}

// What no recorded call does.
func TestOthers(t *testing.T) {
	moq.NewMuxSplitter().AsRef()
	own := []byte{1}
	check(moq.Bytes_ViewMut(own).Write(func(it []byte) { it[0] = 2 }) == nil && own[0] == 2, "a write in place")
}
