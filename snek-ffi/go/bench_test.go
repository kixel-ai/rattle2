// What a call costs, in CPU time of the whole process, with the garbage collector's:
//
//	go test -run - -bench . -cpu 1 -benchtime 1000000x

package replay

import (
	"syscall"
	"testing"

	"replay/go/moqwire"
	"replay/go/slab"
)

func cpu() int64 {
	var it syscall.Rusage
	syscall.Getrusage(syscall.RUSAGE_SELF, &it)
	return it.Utime.Nano() + it.Stime.Nano()
}

func measure(b *testing.B, name string, call func()) {
	b.Run(name, func(b *testing.B) {
		b.ReportAllocs()
		start := cpu()
		for range b.N {
			call()
		}
		b.ReportMetric(float64(cpu()-start)/float64(b.N), "cpu-ns/op")
	})
}

var sink int

func look(at []byte) { sink += int(at[0]) }

func BenchmarkCalls(b *testing.B) {
	payload := make([]byte, 1200)
	cache := slab.NewCache(65536, 64, 1<<20)
	defer cache.Free()
	track := must(cache.Open()).Value
	id := must(cache.Begin(track)).Value
	must(cache.Push(id, slab.Bytes_View(payload)))
	chunk := func() slab.BytesRef { return must(cache.AsRef().Chunk(id, 0)).Value }

	measure(b, "scalar", func() { sink += int(moqwire.LedgerFlow(0, 0)) })
	measure(b, "method", func() { sink += int(must(cache.AsRef().Used())) })
	measure(b, "copy", func() { look(must(chunk().Copy())) })
	measure(b, "read", func() { check(chunk().Read(look) == nil, "it is lent") })
	lent := chunk()
	measure(b, "again", func() { check(lent.Read(look) == nil, "it is lent still") })
	measure(b, "plain", func() { sink += int(must(cache.AsRef().Frame(id, 0)).Value.First()) })
	measure(b, "handle", func() { slab.Bytes_Zeroed(1).Free() })
	measure(b, "garbage", func() { slab.Bytes_Zeroed(1) })

	version := moqwire.Version_Lite07
	write := func(message *moqwire.Message) *moqwire.Bytes {
		return must(moqwire.Write(version, message)).Value
	}
	seen := func(bytes *moqwire.Bytes) {
		check(must(bytes.AsRef()).Read(look) == nil, "it is there")
		bytes.Free()
	}
	group := func() *moqwire.Message {
		return moqwire.Message_NewGroup(moqwire.Group{Subscribe: 7, Key: 900, FrameStart: 3})
	}
	datagram := func() *moqwire.Message {
		body := must(moqwire.Bytes_View(payload).Clone())
		return must(moqwire.Message_NewDatagram(must(moqwire.Datagram_FromFields(7, moqwire.Option[uint64]{}, 900, body))))
	}
	for _, it := range []struct {
		name string
		kind moqwire.Kind
		make func() *moqwire.Message
		see  func(moqwire.MessageRef)
	}{
		{"group", moqwire.Kind_Group, group, func(it moqwire.MessageRef) { sink += int(must(it.GetGroup()).Value.Key) }},
		{"datagram", moqwire.Kind_Datagram, datagram, func(it moqwire.MessageRef) {
			check(must(must(it.GetDatagram()).Value.GetPayload()).Read(look) == nil, "it is there")
		}},
	} {
		written := must(must(write(it.make()).AsRef()).Copy())
		read := func() *moqwire.Read { return must(moqwire.Read_(version, it.kind, moqwire.Bytes_View(written))).Value }
		measure(b, "read_"+it.name, func() {
			one := read()
			it.see(must(one.AsRef().GetMessage()))
			one.Free()
		})
		measure(b, "write_"+it.name, func() { seen(write(it.make())) })
		// What one call gave goes into the next.
		measure(b, "forward_"+it.name, func() { seen(write(must(read().IntoFields()).V0)) })
	}
}
