// As test.c, from Go. The recorded calls have what each function gives alone.

package replay

import (
	"testing"

	moq "replay/go/snekmoq"
)

func TestBetweenCrates(t *testing.T) {
	unit := append([]byte{0, 0, 1, 0x65}, make([]byte, 5000)...)
	prefixed := must(moq.MuxToLengthPrefixed(moq.Bytes_View(unit))).Value
	made := must(must(prefixed.AsRef()).Copy())

	// It moves into a message of `wire`.
	datagram := must(moq.WireDatagram_FromFields(3, moq.Option[uint64]{}, 4, prefixed))
	message := must(moq.WireMessage_NewDatagram(datagram))
	inside := must(must(must(message.AsRef()).GetDatagram()).Value.GetPayload())
	check(string(must(inside.Copy())) == string(made), "the payload stays")
	room := make([]byte, len(made)+1)
	check(must(inside.CopyInto(room)) == len(made) && string(room[:len(made)]) == string(made), "it fits in Go's own")

	// `slab` takes what `wire` writes, and `wire` reads what `slab` has.
	wanted := must(must(message.AsRef()).Clone())
	written := must(moq.WireWrite(moq.WireVersion_Lite07, message)).Value
	cache := moq.NewSlabCache(1<<16, 4, 1<<20)
	group := must(cache.Begin(must(cache.Open()).Value)).Value
	check(must(cache.Push(group, must(written.AsRef()))), "a frame fits")
	chunk := must(must(cache.AsRef()).Chunk(group, 0)).Value
	read := must(moq.WireRead_(moq.WireVersion_Lite07, moq.WireKind_Datagram, chunk))
	check(read.Ok && must(must(must(read.Value.AsRef()).GetMessage()).Equal(must(wanted.AsRef()))), "it comes back")
}

// What no recorded call does.
func TestOthers(t *testing.T) {
	must(moq.NewMuxSplitter().AsRef())
	own := []byte{1}
	check(must(moq.Bytes_ViewMut(own).CopyFrom([]byte{2})) == 1 && own[0] == 2, "a write in place")
}
