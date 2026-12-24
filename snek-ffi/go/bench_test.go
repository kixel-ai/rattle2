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

func costs(b *testing.B, call func()) {
	b.ReportAllocs()
	start := cpu()
	for range b.N {
		call()
	}
	b.ReportMetric(float64(cpu()-start)/float64(b.N), "cpu-ns/op")
}

func ok(b *testing.B, err error) {
	if err != nil {
		b.Fatal(err)
	}
}

var sink int

func BenchmarkCalls(b *testing.B) {
	payload := make([]byte, 1200)
	cache := slab.NewCache(65536, 64, 1<<20)
	defer cache.Free()
	track, err := cache.Open()
	ok(b, err)
	defer track.Free()
	id, err := cache.Begin(track)
	ok(b, err)
	defer id.Free()
	_, err = cache.Push(id, payload)
	ok(b, err)
	b.Run("scalar", func(b *testing.B) {
		costs(b, func() { sink += int(moqwire.LedgerFlow(0, 0)) })
	})
	b.Run("method", func(b *testing.B) {
		costs(b, func() {
			it, err := cache.Used()
			ok(b, err)
			sink += int(it)
		})
	})
	look := func(lent []byte) { sink += int(lent[0]) }
	b.Run("copy", func(b *testing.B) {
		costs(b, func() {
			lent, err := cache.Chunk(id, 0)
			ok(b, err)
			it, err := lent.Copy()
			ok(b, err)
			lent.Free()
			sink += int(it[0])
		})
	})
	b.Run("view", func(b *testing.B) {
		costs(b, func() {
			lent, err := cache.Chunk(id, 0)
			ok(b, err)
			ok(b, lent.View(look))
			lent.Free()
		})
	})
	b.Run("again", func(b *testing.B) {
		lent, err := cache.Chunk(id, 0)
		ok(b, err)
		defer lent.Free()
		costs(b, func() { ok(b, lent.View(look)) })
	})
	b.Run("forgotten", func(b *testing.B) {
		costs(b, func() {
			lent, err := cache.Chunk(id, 0)
			ok(b, err)
			ok(b, lent.View(look))
		})
	})
	b.Run("handle", func(b *testing.B) {
		costs(b, func() {
			it, err := cache.Frame(id, 0)
			ok(b, err)
			it.Free()
		})
	})
	b.Run("garbage", func(b *testing.B) {
		costs(b, func() {
			_, err := cache.Frame(id, 0)
			ok(b, err)
		})
	})
	group := moqwire.Message_Group{Value: moqwire.Group{Subscribe: 7, Key: 900, FrameStart: 3}}
	datagram := moqwire.Message_Datagram{Value: moqwire.Datagram{Subscribe: 7, Timestamp: 900, Payload: payload}}
	for _, it := range []struct {
		name    string
		kind    moqwire.Kind
		message moqwire.Message
	}{{"group", moqwire.Kind_Group, group}, {"datagram", moqwire.Kind_Datagram, datagram}} {
		b.Run("write_"+it.name, func(b *testing.B) {
			costs(b, func() {
				bytes, err := moqwire.Write(moqwire.Version_Lite07, moqwire.Copy(it.message))
				ok(b, err)
				ok(b, bytes.View(look))
				bytes.Free()
			})
		})
		written, err := moqwire.Write(moqwire.Version_Lite07, moqwire.Copy(it.message))
		ok(b, err)
		bytes, err := written.Copy()
		ok(b, err)
		b.Run("read_"+it.name, func(b *testing.B) {
			costs(b, func() {
				read, err := moqwire.Read_(moqwire.Version_Lite07, it.kind, bytes)
				ok(b, err)
				ok(b, read.View(func(read moqwire.Read) { sink += int(read.Consumed) }))
				read.Free()
			})
		})
	}
}
