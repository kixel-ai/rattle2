// Handles, borrows, goroutines and the garbage collector, as no recorded call has them.

package replay

import (
	"errors"
	"fmt"
	"runtime"
	"sync"
	"testing"
	"time"

	"replay/go/moqwire"
	"replay/go/slab"
	"replay/heap"
)

func must[T any](t *testing.T) func(T, error) T {
	return func(it T, err error) T {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return it
	}
}

func fails(t *testing.T, got, wanted error) {
	t.Helper()
	if got != wanted {
		t.Fatalf("got %v, not %v", got, wanted)
	}
}

// A cache with a group whose first chunk is `bytes`.
func filled(t *testing.T, bytes string) (*slab.Cache, *slab.GroupId) {
	t.Helper()
	cache := slab.NewCache(64, 4, 1<<20)
	track := must[*slab.TrackId](t)(cache.Open())
	defer track.Free()
	id := must[*slab.GroupId](t)(cache.Begin(track))
	if !must[bool](t)(cache.Push(id, []byte(bytes))) {
		t.Fatal("no room")
	}
	return cache, id
}

func TestUseAfterFree(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	id.Free()
	id.Free()
	_, err := cache.Chunk(id, 0)
	fails(t, err, slab.ErrFreed)
	_, err = cache.ChunkView(id, 0, func([]byte) error {
		t.Error("it lent the bytes of what was freed")
		return nil
	})
	fails(t, err, slab.ErrFreed)
	// What failed doesn't hold the cache.
	fails(t, cache.Trim(), nil)
	cache.Free()
	fails(t, cache.Trim(), slab.ErrFreed)
	_, err = cache.Used()
	fails(t, err, slab.ErrFreed)
}

// Rust's rules of borrowing, while a view lends.
func TestBorrows(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	is_there, err := cache.ChunkView(id, 0, func(lent []byte) error {
		// Any number may read.
		same(t, "a copy", must[[]byte](t)(cache.Chunk(id, 0)), []byte("abc"))
		_, err := cache.ChunkView(id, 0, func(again []byte) error {
			same(t, "a view in a view", again, lent)
			return nil
		})
		fails(t, err, nil)
		// None may write, on this goroutine or another.
		fails(t, cache.Trim(), slab.ErrBorrowed)
		done := make(chan error)
		go func() { done <- cache.Trim() }()
		fails(t, <-done, slab.ErrBorrowed)
		return nil
	})
	fails(t, err, nil)
	same(t, "a view", is_there, true)
	fails(t, cache.Trim(), nil)

	stream := slab.NewStreamSlab(16, 2)
	defer stream.Free()
	_, err = stream.TailView(4, func(tail []byte) error {
		_, err := stream.Allocated()
		fails(t, err, slab.ErrBorrowed)
		fails(t, stream.Trim(), slab.ErrBorrowed)
		copy(tail, "wxyz")
		return nil
	})
	fails(t, err, nil)
	piece := must[*slab.SliceRef](t)(stream.Publish(4))
	same(t, "what the view wrote", must[[]byte](t)(stream.Get(piece)), []byte("wxyz"))
	fails(t, stream.Release(piece), nil)
}

// What a call takes is gone, but only if it ran.
func TestTaken(t *testing.T) {
	stream, other := slab.NewStreamSlab(16, 2), slab.NewStreamSlab(16, 2)
	defer stream.Free()
	defer other.Free()
	piece := must[*slab.SliceRef](t)(stream.Append([]byte("abc")))
	_, err := stream.GetView(piece, func([]byte) error {
		fails(t, stream.Release(piece), slab.ErrBorrowed)
		fails(t, other.Release(piece), slab.ErrBorrowed)
		return nil
	})
	fails(t, err, nil)
	same(t, "its length", must[uint32](t)(piece.Len()), 3)
	fails(t, stream.Release(piece), nil)
	_, err = piece.Len()
	fails(t, err, slab.ErrFreed)
	fails(t, stream.Release(piece), slab.ErrFreed)
	piece.Free()
}

// Another goroutine frees both objects while a view reads the bytes. That neither waits nor takes them away.
func TestFreeDuringView(t *testing.T) {
	cache, id := filled(t, "abc")
	reads, freed := make(chan bool), make(chan bool)
	go func() {
		<-reads
		cache.Free()
		id.Free()
		cache.Free()
		freed <- true
	}()
	_, err := cache.ChunkView(id, 0, func(lent []byte) error {
		reads <- true
		<-freed
		same(t, "a view of a freed cache", lent, []byte("abc"))
		_, err := cache.Used()
		fails(t, err, slab.ErrFreed)
		return nil
	})
	fails(t, err, nil)
	fails(t, cache.Trim(), slab.ErrFreed)
}

func TestPanicInView(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	func() {
		defer func() { same(t, "the panic", recover(), any("stop")) }()
		cache.ChunkView(id, 0, func([]byte) error { panic("stop") })
	}()
	fails(t, cache.Trim(), nil)
}

// Goroutines that share, change and free the same cache. Each call either answers right or says why not.
func TestGoroutines(t *testing.T) {
	for range 50 {
		cache, id := filled(t, "abc")
		var all sync.WaitGroup
		for n := range 8 {
			all.Go(func() {
				for i := range 50 {
					bytes, err := cache.Chunk(id, 0)
					switch {
					case err == nil:
						same(t, "a chunk", bytes, []byte("abc"))
					case !errors.Is(err, slab.ErrFreed) && !errors.Is(err, slab.ErrBorrowed):
						t.Error(err)
					}
					if err := cache.Advance(uint64(i)); err == slab.ErrFreed {
						return
					}
					if i == 5*(n+1) && n%2 == 1 {
						cache.Free()
						id.Free()
					}
				}
			})
		}
		all.Wait()
		_, err := cache.Used()
		fails(t, err, slab.ErrFreed)
	}
}

// collect has the garbage collector run what it frees, until `done`.
func collect(t *testing.T, done func() bool) {
	t.Helper()
	for end := time.Now().Add(20 * time.Second); !done(); {
		if time.Now().After(end) {
			t.Fatal("the garbage collector didn't free it")
		}
		runtime.GC()
		time.Sleep(time.Millisecond)
	}
}

// A few rounds of it, for what must not happen.
func settle(t *testing.T) {
	for range 3 {
		ran := make(chan bool, 1)
		runtime.AddCleanup(new([64]byte), func(int) { ran <- true }, 0)
		collect(t, func() bool { return len(ran) != 0 })
	}
}

func TestGarbage(t *testing.T) {
	if heap.Used() == 0 {
		t.Skip("only AddressSanitizer says what is allocated")
	}
	before := heap.Used()
	func() {
		for range 100 {
			filled(t, "abc")
		}
	}()
	made := heap.Used() - before
	if made < 100*64 {
		t.Fatal("it was freed too early")
	}
	// Rust keeps a little of each handle for the next one.
	is_free := func() bool { return heap.Used()-before < made/4 }
	collect(t, is_free)

	// Free doesn't wait for that, and the collector then frees nothing again.
	for range 100 {
		cache, id := filled(t, "abc")
		cache.Free()
		id.Free()
	}
	if !is_free() {
		t.Fatalf("Free left %d bytes of %d", heap.Used()-before, made)
	}
	settle(t)
}

// What Go still has stays, also in a call that is the last to use it.
func TestNoEarlyFree(t *testing.T) {
	cache, id := filled(t, "abc")
	settle(t)
	same(t, "a chunk", must[[]byte](t)(cache.Chunk(id, 0)), []byte("abc"))
	_, err := cache.ChunkView(id, 0, func(lent []byte) error {
		settle(t)
		same(t, "a view", lent, []byte("abc"))
		return nil
	})
	fails(t, err, nil)
}

// deep needs so much stack that Go moves it, and then looks at each pointer there.
func deep(n int) (sum byte) {
	var all [1024]byte
	all[n%1024] = 1
	if n > 0 {
		sum = deep(n - 1)
	}
	return sum + all[n%1024]
}

// Nothing at all and what is empty differ, and Rust's address of what is empty is none that Go allows.
func TestEmpty(t *testing.T) {
	// Slabs without bytes, so that Rust has no memory to point into.
	stream := slab.NewStreamSlab(0, 2)
	defer stream.Free()
	look := func(lent []byte) error {
		// A new goroutine starts with a small stack. Go only looks at what is used later.
		done := make(chan bool)
		go func() {
			deep(1000)
			same(t, "an empty view", string(lent), "")
			close(done)
		}()
		<-done
		return errView
	}
	is_there, err := stream.TailView(0, look)
	same(t, "whether there is a tail", is_there, true)
	fails(t, err, errView)
	piece := must[*slab.SliceRef](t)(stream.Publish(0))
	same(t, "an empty copy", must[[]byte](t)(stream.Get(piece)), []byte{})
	fails(t, stream.Release(piece), nil)
	same(t, "no bytes", must[[]byte](t)(stream.Get(must[*slab.SliceRef](t)(slab.NewStreamSlab(8, 2).Append([]byte("abc"))))), nil)
}

// Bytes beside a pointer of Go's, as in a pool of packets, whose memory C may not get as a whole.
func TestBytesInside(t *testing.T) {
	type packet struct {
		bytes [4]byte
		from  *string
	}
	it := &packet{[4]byte{1, 2, 3, 4}, some("a peer")}
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	same(t, "whether it fits", must[bool](t)(cache.Push(id, it.bytes[1:])), true)
	same(t, "a chunk", must[[]byte](t)(cache.Chunk(id, 1)), []byte{2, 3, 4})
	message := moqwire.Message_Datagram{Value: moqwire.Datagram{Payload: it.bytes[1:]}}
	bytes := must[[]byte](t)(moqwire.Write(moqwire.Version_Lite07, message))
	read := must[moqwire.Read](t)(moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Datagram, bytes))
	same(t, "a message", read.Message, moqwire.Message(message))
	same(t, "a peer", *it.from, "a peer")
}

func panics(t *testing.T, call func()) {
	t.Helper()
	defer func() {
		if recover() == nil {
			t.Error("it didn't panic")
		}
	}()
	call()
}

func TestValues(t *testing.T) {
	asks := func(prefix string) moqwire.Message {
		return moqwire.Message_AnnounceRequest{Value: moqwire.AnnounceRequest{Prefix: prefix}}
	}
	_, err := moqwire.Write(moqwire.Version_Lite05, asks("caf\xc3\xa9"))
	fails(t, err, nil)
	_, err = moqwire.Write(moqwire.Version_Lite05, asks("caf\xc3"))
	fails(t, err, moqwire.ErrText)
	panics(t, func() { moqwire.Write(moqwire.Version_Lite05, nil) })
	panics(t, func() { moqwire.Write(moqwire.Version(99), asks("a")) })
	same(t, "a name", fmt.Sprint(moqwire.Version_Lite07, moqwire.Version(99)), "Lite07 Version(99)")
}
