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

// A copy of what a call returned, which it frees.
func copied[T any](t *testing.T) func(held[T], error) T {
	return func(it held[T], err error) T {
		t.Helper()
		fails(t, err, nil)
		defer it.Free()
		return must[T](t)(it.Copy())
	}
}

func TestUseAfterFree(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	id.Free()
	id.Free()
	_, err := cache.Chunk(id, 0)
	fails(t, err, slab.ErrFreed)
	// What failed doesn't hold the cache.
	fails(t, cache.Trim(), nil)
	cache.Free()
	fails(t, cache.Trim(), slab.ErrFreed)
	_, err = cache.Used()
	fails(t, err, slab.ErrFreed)
}

// Neither a loan nor what a call returned gives anything after Free, whatever became of it.
func TestHeldAfterFree(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	stream := slab.NewStreamSlab(16, 2)
	defer stream.Free()
	lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	tail := must[*slab.BytesMut](t)(stream.Tail(4))
	path := must[*moqwire.Text](t)(moqwire.JoinPaths("a", "b"))
	// It has nothing to free, but is no different.
	group := moqwire.Message_Group{Value: moqwire.Group{Subscribe: 7, Key: 9}}
	bytes := copied[[]byte](t)(moqwire.Write(moqwire.Version_Lite07, moqwire.Copy[moqwire.Message](group)))
	read := must[*moqwire.Held[moqwire.Read]](t)(moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Group, bytes))
	ended(t, held[[]byte](lent), slab.ErrFreed)
	ended(t, held[[]byte](tail), slab.ErrFreed)
	ended(t, held[string](path), moqwire.ErrFreed)
	ended(t, held[moqwire.Read](read), moqwire.ErrFreed)

	// There is none, which has nothing to free.
	none, err := cache.Chunk(id, 1)
	same(t, "no chunk", none == nil && err == nil, true)
	none.Free()
	var no_tail *slab.BytesMut
	no_tail.Free()
	frame, err := cache.Frame(id, 1)
	same(t, "no frame", frame == nil && err == nil, true)
	frame.Free()
}

func ended[T any](t *testing.T, it held[T], freed error) {
	t.Helper()
	it.Free()
	it.Free()
	_, err := it.Copy()
	fails(t, err, freed)
	fails(t, it.View(func(T) { t.Error("it lent what was freed") }), freed)
}

// Only the pointer that a call returned is an object or a loan. `go vet` warns of these copies, but `go test` doesn't.
func TestCopiedHandle(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	saved := *cache
	fails(t, saved.Trim(), slab.ErrFreed)
	saved.Free()
	fails(t, new(slab.Cache).Trim(), slab.ErrFreed)
	new(slab.Cache).Free()

	lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	defer lent.Free()
	copied := *lent
	ended(t, held[[]byte](&copied), slab.ErrFreed)
	ended(t, held[[]byte](new(slab.Bytes)), slab.ErrFreed)
	path := must[*moqwire.Text](t)(moqwire.JoinPaths("a", "b"))
	defer path.Free()
	other := *path
	ended(t, held[string](&other), moqwire.ErrFreed)
	// What was copied isn't harmed.
	same(t, "a chunk", must[[]byte](t)(lent.Copy()), []byte("abc"))
	same(t, "a path", must[string](t)(path.Copy()), "a/b")
}

// Rust's rules of borrowing, as long as something is lent.
func TestBorrows(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	// Any number may read.
	again := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	fails(t, lent.View(func(lent []byte) {
		fails(t, again.View(func(again []byte) {
			same(t, "a view", again, []byte("abc"))
			same(t, "whether nothing was copied", &again[0] == &lent[0], true)
		}), nil)
	}), nil)
	// None may write, on this goroutine or another, until the last loan ended.
	fails(t, cache.Trim(), slab.ErrBorrowed)
	done := make(chan error)
	go func() { done <- cache.Trim() }()
	fails(t, <-done, slab.ErrBorrowed)
	// The key was only for the call.
	id.Free()
	again.Free()
	again.Free()
	fails(t, cache.Trim(), slab.ErrBorrowed)
	lent.Free()
	fails(t, cache.Trim(), nil)

	stream := slab.NewStreamSlab(16, 2)
	defer stream.Free()
	tail := must[*slab.BytesMut](t)(stream.Tail(4))
	_, err := stream.Allocated()
	fails(t, err, slab.ErrBorrowed)
	fails(t, tail.View(func(bytes []byte) {
		copy(bytes, "wxyz")
		// Nothing reads what a view may write.
		_, err := tail.Copy()
		fails(t, err, slab.ErrBorrowed)
		fails(t, tail.View(nil), slab.ErrBorrowed)
	}), nil)
	fails(t, stream.Trim(), slab.ErrBorrowed)
	tail.Free()
	piece := must[*slab.SliceRef](t)(stream.Publish(4))
	same(t, "what the view wrote", copied[[]byte](t)(stream.Get(piece)), []byte("wxyz"))
	fails(t, stream.Release(piece), nil)
}

// What a call takes is gone, but only if it ran.
func TestTaken(t *testing.T) {
	stream, other := slab.NewStreamSlab(16, 2), slab.NewStreamSlab(16, 2)
	defer stream.Free()
	defer other.Free()
	piece := must[*slab.SliceRef](t)(stream.Append([]byte("abc")))
	lent := must[*slab.Bytes](t)(stream.Get(piece))
	fails(t, stream.Release(piece), slab.ErrBorrowed)
	lent.Free()
	same(t, "its length", must[uint32](t)(piece.Len()), 3)
	fails(t, stream.Release(piece), nil)
	_, err := piece.Len()
	fails(t, err, slab.ErrFreed)
	fails(t, stream.Release(piece), slab.ErrFreed)
	piece.Free()
}

// Another goroutine frees everything while a view reads the bytes. That neither waits nor takes them away.
func TestFreeDuringView(t *testing.T) {
	cache, id := filled(t, "abc")
	lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	reads, freed := make(chan bool), make(chan bool)
	go func() {
		<-reads
		cache.Free()
		id.Free()
		cache.Free()
		lent.Free()
		freed <- true
	}()
	fails(t, lent.View(func(bytes []byte) {
		reads <- true
		<-freed
		same(t, "a view of a freed cache", bytes, []byte("abc"))
		_, err := cache.Used()
		fails(t, err, slab.ErrFreed)
		_, err = lent.Copy()
		fails(t, err, slab.ErrFreed)
	}), nil)
	fails(t, cache.Trim(), slab.ErrFreed)
}

func TestPanicInView(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	func() {
		lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
		defer lent.Free()
		defer func() { same(t, "the panic", recover(), any("stop")) }()
		lent.View(func([]byte) { panic("stop") })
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
					lent, err := cache.Chunk(id, 0)
					switch {
					case err == nil:
						same(t, "a chunk", copied[[]byte](t)(lent, nil), []byte("abc"))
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

// The garbage collector ends a loan that nobody freed, and so what that blocked.
func TestForgottenLoan(t *testing.T) {
	cache, id := filled(t, "abc")
	defer cache.Free()
	defer id.Free()
	func() {
		lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
		settle(t)
		// The collector ends none that Go still has.
		fails(t, cache.Trim(), slab.ErrBorrowed)
		fails(t, lent.View(func(bytes []byte) {
			settle(t)
			same(t, "a view", bytes, []byte("abc"))
		}), nil)
	}()
	collect(t, func() bool { return cache.Trim() == nil })
}

// What Go still has stays, also in a call that is the last to use it, and what lent it stays with it.
func TestNoEarlyFree(t *testing.T) {
	cache, id := filled(t, "abc")
	settle(t)
	lent := must[*slab.Bytes](t)(cache.Chunk(id, 0))
	settle(t)
	fails(t, lent.View(func(bytes []byte) {
		settle(t)
		same(t, "a view", bytes, []byte("abc"))
	}), nil)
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
	look := func(lent []byte) {
		// A new goroutine starts with a small stack. Go only looks at what is used later.
		done := make(chan bool)
		go func() {
			deep(1000)
			same(t, "an empty view", string(lent), "")
			close(done)
		}()
		<-done
	}
	tail := must[*slab.BytesMut](t)(stream.Tail(0))
	fails(t, tail.View(look), nil)
	tail.Free()
	piece := must[*slab.SliceRef](t)(stream.Publish(0))
	same(t, "an empty copy", copied[[]byte](t)(stream.Get(piece)), []byte{})
	fails(t, stream.Release(piece), nil)
	none, err := stream.Get(must[*slab.SliceRef](t)(slab.NewStreamSlab(8, 2).Append([]byte("abc"))))
	same(t, "no bytes", none == nil && err == nil, true)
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
	same(t, "a chunk", copied[[]byte](t)(cache.Chunk(id, 1)), []byte{2, 3, 4})
	message := moqwire.Message_Datagram{Value: moqwire.Datagram{Payload: it.bytes[1:]}}
	bytes := copied[[]byte](t)(moqwire.Write(moqwire.Version_Lite07, moqwire.Copy[moqwire.Message](message)))
	read := copied[moqwire.Read](t)(moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Datagram, bytes))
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
	asks := func(prefix string) moqwire.Copied[moqwire.Message] {
		return moqwire.Copy[moqwire.Message](moqwire.Message_AnnounceRequest{Value: moqwire.AnnounceRequest{Prefix: prefix}})
	}
	_, err := moqwire.Write(moqwire.Version_Lite05, asks("caf\xc3\xa9"))
	fails(t, err, nil)
	_, err = moqwire.Write(moqwire.Version_Lite05, asks("caf\xc3"))
	fails(t, err, moqwire.ErrText)
	panics(t, func() { moqwire.Write(moqwire.Version_Lite05, moqwire.Copied[moqwire.Message]{}) })
	panics(t, func() { moqwire.Write(moqwire.Version(99), asks("a")) })
	same(t, "a name", fmt.Sprint(moqwire.Version_Lite07, moqwire.Version(99)), "Lite07 Version(99)")
}
