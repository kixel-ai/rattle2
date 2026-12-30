// Handles, borrows, goroutines and the garbage collector, as no recorded call has them.

package replay

import (
	"reflect"
	"runtime"
	"runtime/debug"
	"strings"
	"sync"
	"testing"
	"time"

	"replay/by_hand/go/lent"
	"replay/go/boundary"
	"replay/go/moqwire"
	"replay/go/slab"
	"replay/heap"
)

func fails(t *testing.T, got, wanted error) {
	t.Helper()
	if got != wanted {
		t.Fatalf("got %v, not %v", got, wanted)
	}
}

func same[T comparable](t *testing.T, what string, got, wanted T) {
	t.Helper()
	if got != wanted {
		t.Fatalf("%s: got %v, not %v", what, got, wanted)
	}
}

func journal_of(all ...byte) *boundary.Journal {
	it := boundary.NewJournal()
	for _, one := range all {
		check(it.Push(one) == nil, "a journal takes a byte")
	}
	return it
}

func bytes_of(text string) *boundary.Bytes {
	return must(boundary.Bytes_View([]byte(text)).Clone())
}

// ok leaves out what a call gave.
func ok[T any](_ T, err error) error { return err }

func TestMoves(t *testing.T) {
	journal := journal_of(7)
	must(journal.Finish())
	fails(t, ok(journal.Finish()), boundary.ErrFreed)
	fails(t, journal.Push(7), boundary.ErrFreed)
	fails(t, ok(journal.AsRef()), boundary.ErrFreed)
	journal.Free()

	// A call that is refused takes nothing.
	one, other := boundary.NewJournal(), boundary.NewJournal()
	reader := must(one.Reader())
	fails(t, one.Append(other), boundary.ErrBorrowed)
	reader.Free()
	fails(t, other.Append(other), boundary.ErrBorrowed)
	fails(t, other.Push(7), nil)
	fails(t, one.Append(other), nil)
	fails(t, other.Push(7), boundary.ErrFreed)
	one.Free()

	// Bytes move as any other does, and end what was lent of them.
	own := bytes_of("ab")
	lent := must(own.AsRef())
	event := must(boundary.Event_NewData(own))
	fails(t, ok(own.AsRef()), boundary.ErrFreed)
	fails(t, ok(lent.Copy()), boundary.ErrFreed)
	fails(t, ok(lent.Hash()), boundary.ErrFreed)
	// It isn't that variant, and stays.
	check(!must(event.IntoNoted()).Some, "it isn't Noted")
	same(t, "the variant", must(must(event.AsRef()).Which()), boundary.EventKind_Data)
	own = must(event.IntoData())
	same(t, "the bytes", string(must(must(own.AsRef()).Copy())), "ab")
	fails(t, ok(event.AsRef()), boundary.ErrFreed)
	own.Free()
}

func TestUseAfterFree(t *testing.T) {
	journal := journal_of(7)
	lent := must(must(journal.AsRef()).Bytes())
	journal.Free()
	journal.Free()
	fails(t, journal.Push(7), boundary.ErrFreed)
	fails(t, ok(journal.AsRef()), boundary.ErrFreed)
	fails(t, ok(lent.Copy()), boundary.ErrFreed)
	fails(t, ok(lent.CopyInto(make([]byte, 1))), boundary.ErrFreed)
	fails(t, ok(lent.At(0)), boundary.ErrFreed)
	var none *boundary.Journal
	none.Free()
	// What failed doesn't hold the other argument.
	other := journal_of(8)
	fails(t, other.Append(journal), boundary.ErrFreed)
	fails(t, other.Push(9), nil)
	other.Free()
}

// Only the pointer that a call returned owns a value. `go vet` warns of these copies, but `go test` doesn't.
func TestCopiedHandle(t *testing.T) {
	journal := journal_of(7)
	defer journal.Free()
	saved := *journal
	fails(t, saved.Push(8), boundary.ErrFreed)
	fails(t, ok(saved.AsRef()), boundary.ErrFreed)
	saved.Free()
	fails(t, new(boundary.Journal).Push(8), boundary.ErrFreed)
	new(boundary.Journal).Free()
	fails(t, ok(boundary.JournalRef{}.Bytes()), boundary.ErrFreed)
	fails(t, ok(boundary.Operators(boundary.BytesRef{})), boundary.ErrFreed)
	// What was copied isn't harmed.
	fails(t, journal.Push(8), nil)
	// A zero value of one that only the library makes is refused at once.
	func() {
		defer func() { check(recover() != nil, "a made up value is refused") }()
		boundary.Acked{}.Packet()
	}()
	func() {
		defer func() { check(recover() != nil, "a number that no variant has is refused") }()
		boundary.Refused(4).Debug()
	}()
}

const large = 50021

// costs says that the library and Go allocated this often in `run`, and `larges` of the library's and `copied` bytes or more of Go's were large.
func costs(t *testing.T, rust, larges, in_go, copied int, run func()) {
	t.Helper()
	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	all, all_large, is_counted := heap.Count(large, run)
	runtime.ReadMemStats(&after)
	if is_counted && (all != rust || all_large != larges) {
		t.Fatalf("the library allocated %d times, not %d, and %d of these were large, not %d", all, rust, all_large, larges)
	}
	if got := int(after.Mallocs - before.Mallocs); got != in_go {
		t.Fatalf("Go allocated %d times, not %d", got, in_go)
	}
	if got := int(after.TotalAlloc - before.TotalAlloc); got < copied || got > copied+copied/4+1000 {
		t.Fatalf("Go allocated %d bytes, not about %d", got, copied)
	}
}

// Finalizers free the library's values on another thread, at any time, and what that allocates isn't the caller's.
func TestCountsOwnThread(t *testing.T) {
	// So the other goroutine is on another thread.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	view := boundary.Bytes_View(make([]byte, large))
	clone := func() { must(view.Clone()).Free() }
	start, done := make(chan bool), make(chan bool)
	go func() {
		<-start
		clone()
		done <- true
	}()
	all, larges, is_counted := heap.Count(large, func() {
		start <- true
		<-done
	})
	if !is_counted {
		t.Skip("only AddressSanitizer says what is allocated")
	}
	check(all == 0 && larges == 0, "another thread's allocations aren't counted")
	_, larges, _ = heap.Count(large, clone)
	same(t, "this thread's large allocations", larges, 1)
}

// What goes from one call into another stays where it is, and costs a handle in C and one in Go for each that a call gives.
func TestStays(t *testing.T) {
	// The collector allocates too, and what it frees would count too.
	runtime.LockOSThread()
	defer runtime.UnlockOSThread()
	defer debug.SetGCPercent(debug.SetGCPercent(-1))
	own := strings.Repeat("x", large)
	numbers := make([]uint32, large)
	numbers[large-1] = 9
	view, view_numbers := boundary.String_View(own).Value, boundary.VecU32_View(numbers)
	costs(t, 0, 0, 0, 0, func() { must(view.Hash()) })

	// Only these copy.
	var name *boundary.String
	var levels *boundary.VecU32
	costs(t, 2, 1, 1, 0, func() { name = must(view.Clone()) })
	costs(t, 2, 1, 1, 0, func() { levels = must(view_numbers.Clone()) })
	// The library allocates nothing while Go reads.
	costs(t, 0, 0, 1, large, func() { own = must(must(name.AsRef()).Copy()) })
	costs(t, 0, 0, 1, 4*large, func() { numbers = must(must(levels.AsRef()).Copy()) })
	body := bytes_of(own)
	// Into a slice that is there already, nothing is allocated on either side.
	room := make([]uint32, large)
	costs(t, 0, 0, 0, 0, func() { same(t, "what was copied", must(must(levels.AsRef()).CopyInto(room)), large) })
	same(t, "the last copied", room[large-1], 9)
	costs(t, 0, 0, 0, 0, func() { same(t, "one of them", must(must(levels.AsRef()).At(large-1)), 9) })

	// A message of them, through a call of the crate's and back.
	samples := boundary.NewVecSample(0)
	var kind *boundary.Kind
	costs(t, 1, 0, 1, 0, func() {
		kind = must(boundary.Kind_NewLevels(levels, struct {
			V0 uint8
			V1 bool
		}{1, true}))
	})
	var message *boundary.Message
	costs(t, 1, 0, 1, 0, func() {
		message = must(boundary.Message_FromFields(name, [4]byte{1, 2, 3, 4}, body, samples, kind, boundary.Option[struct {
			V0 uint16
			V1 boundary.Column
		}]{}))
	})
	costs(t, 0, 0, 0, 0, func() {
		lent := must(message.AsRef())
		got, err := lent.GetName()
		check(err == nil && got.Len() == large, "a name")
		check(must(must(lent.GetBody()).Hash()) != 0, "a hash")
	})
	costs(t, 3, 0, 3, 0, func() {
		parts := must(message.IntoParts())
		name, body, kind = parts.V0, parts.V1, parts.V2
	})
	costs(t, 1, 0, 1, 0, func() { levels = must(kind.IntoLevels()).Value.V0 })
	same(t, "the last number", number(must(levels.AsRef()), large-1), 9)
	name.Free()
	body.Free()
	levels.Free()
}

// Rust's rules of borrowing.
func TestBorrows(t *testing.T) {
	journal := journal_of(7)
	defer journal.Free()
	lent := must(must(journal.AsRef()).Bytes())
	same(t, "what it reads", string(must(lent.Copy())), "\x07")
	fails(t, journal.Push(8), nil)
	fails(t, ok(lent.Copy()), boundary.ErrOutlived)
	fails(t, ok(lent.Hash()), boundary.ErrOutlived)

	place := must(journal.BytesMut())
	same(t, "what was written", must(place.CopyFrom([]byte("wx"))), 2)
	fails(t, boundary.Reverse(place), nil)
	same(t, "what the holder reads", string(must(place.Copy())), "xw")
	same(t, "one of them", must(place.At(1)), 'w')
	// Only as much as fits goes either way.
	same(t, "what fits", must(place.CopyFrom([]byte("yzz"))), 2)
	one := make([]byte, 1)
	same(t, "what there is room for", must(place.CopyInto(one)), 1)
	same(t, "the first", one[0], 'y')
	same(t, "what was written", string(must(must(must(journal.AsRef()).Bytes()).Copy())), "yz")
	fails(t, boundary.Reverse(place), boundary.ErrOutlived)
	fails(t, ok(place.CopyFrom(one)), boundary.ErrOutlived)
	fails(t, ok(place.Copy()), boundary.ErrOutlived)
	// A copy is the caller's own, whatever it does to it.
	lent = must(must(journal.AsRef()).Bytes())
	must(lent.Copy())[0] = 0
	same(t, "what it was a copy of", string(must(lent.Copy())), "yz")
	// No item is there, as with a slice. The panic leaves nothing held.
	for _, at := range []int{-1, 2} {
		func() {
			defer func() { check(recover() != nil, "an index out of range panics") }()
			_, _ = lent.At(at)
		}()
	}
	fails(t, journal.Push(8), nil)
	// The library changes bytes of Go's too.
	own := []byte("abc")
	fails(t, boundary.Reverse(boundary.Bytes_ViewMut(own)), nil)
	same(t, "what the library wrote", string(own), "cba")

	// One of a part lasts as long as the whole.
	shelf := must(boundary.Shelf_FromFields(journal_of(5), boundary.Column_TryFromU32(3).Value))
	inside := must(must(must(shelf.AsRef()).GetJournal()).Bytes())
	same(t, "what is in a part", string(must(inside.Copy())), "\x05")
	shelves := boundary.NewVecShelf(1)
	fails(t, shelves.Push(shelf), nil)
	fails(t, ok(inside.Copy()), boundary.ErrFreed)
	inside = must(must(must(must(shelves.AsRef()).Get(0)).GetJournal()).Bytes())
	same(t, "what is in a list", string(must(inside.Copy())), "\x05")
	shelves.Free()
}

// Goroutines free everything while others copy the bytes. Those get all of them, or none.
func TestFreeDuringCopy(t *testing.T) {
	for range 200 {
		journal := journal_of('a', 'b', 'c')
		lent := must(must(journal.AsRef()).Bytes())
		var all sync.WaitGroup
		for range 4 {
			all.Go(func() {
				var room [3]byte
				for {
					n, err := lent.CopyInto(room[:])
					if err != nil {
						if err != boundary.ErrFreed {
							t.Error(err)
						}
						return
					}
					if string(room[:n]) != "abc" {
						t.Errorf("it reads %q", room[:n])
					}
				}
			})
		}
		all.Go(journal.Free)
		all.Wait()
		fails(t, journal.Push(1), boundary.ErrFreed)
	}
}

// No type of this package shows a caller where its items lie, as Go couldn't keep them from being changed or kept.
func TestNothingEscapes(t *testing.T) {
	for _, it := range []any{boundary.BytesRef{}, boundary.BytesMut{}, boundary.StringRef{}, boundary.VecU32Ref{}} {
		of := reflect.TypeOf(it)
		for n := range of.NumMethod() {
			method := of.Method(n)
			for i := range method.Type.NumIn() {
				check(method.Type.In(i).Kind() != reflect.Func, method.Name+" calls back")
			}
			check(method.Name != "Read" && method.Name != "Write", method.Name+" is gone")
		}
	}
}

// A call that changes Go's own bytes has them alone.
func TestOverlaps(t *testing.T) {
	own := []byte{1, 2, 3, 4}
	all, first, last := lent.Bytes_ViewMut(own), lent.Bytes_ViewMut(own[:3]), lent.Bytes_ViewMut(own[2:])
	fails(t, lent.Exchange(all, all), lent.ErrExclusive)
	fails(t, lent.Exchange(first, last), lent.ErrExclusive)
	fails(t, lent.Exchange(last, first), lent.ErrExclusive)
	fails(t, lent.Copied(all, lent.Bytes_View(own)), lent.ErrBorrowed)
	fails(t, lent.Copied(first, lent.Bytes_View(own[2:])), lent.ErrBorrowed)
	fails(t, ok(lent.Same(lent.Bytes_View(own))), lent.ErrOutlived)
	same(t, "what a refused call leaves", string(own), "\x01\x02\x03\x04")
	fails(t, lent.Exchange(lent.Bytes_ViewMut(own[:2]), last), nil)
	same(t, "what is side by side", string(own), "\x03\x04\x01\x02")
	fails(t, lent.Copied(lent.Bytes_ViewMut(own[:2]), lent.Bytes_View(own[2:])), nil)
	same(t, "what was copied", string(own), "\x01\x02\x01\x02")
	kept := must(lent.Bytes_View(own).Clone())
	defer kept.Free()
	same(t, "what lends on what it has", string(must(must(lent.Same(must(kept.AsRef()))).Copy())), string(own))
	fails(t, lent.Exchange(must(kept.AsMut()), must(kept.AsMut())), lent.ErrOutlived)
}

// A view of what is on the stack leads there still once Go has moved that.
func TestMovedStack(t *testing.T) {
	done := make(chan bool)
	go func() {
		// A new goroutine starts with a small stack.
		var own [16]byte
		own[0] = 1
		view := lent.Bytes_ViewMut(own[:8])
		deep(1000)
		check(lent.Exchange(view, lent.Bytes_ViewMut(own[8:])) == nil, "both halves are there")
		check(own[8] == 1 && own[0] == 0, "it changes what is there now")
		close(done)
	}()
	<-done
}

// Goroutines that share, change and free the same cache. Each call either answers right or says why not.
func TestGoroutines(t *testing.T) {
	for range 50 {
		cache, id := filled("abc")
		var all sync.WaitGroup
		for n := range 8 {
			all.Go(func() {
				for i := range 50 {
					var got []byte
					own, err := cache.AsRef()
					if err == nil {
						var lent slab.Option[slab.BytesRef]
						if lent, err = own.Chunk(id, 0); err == nil {
							got, err = lent.Value.Copy()
						}
					}
					switch err {
					case nil:
						if string(got) != "abc" {
							t.Errorf("a chunk is %q", got)
						}
					case slab.ErrFreed, slab.ErrExclusive, slab.ErrOutlived:
					default:
						t.Error(err)
					}
					if err := cache.Advance(uint64(i)); err == slab.ErrFreed {
						return
					}
					if i == 5*(n+1) && n%2 == 1 {
						cache.Free()
					}
				}
			})
		}
		all.Wait()
		fails(t, ok(cache.AsRef()), slab.ErrFreed)
	}
}

// A cache with a group whose first chunk is `text`.
func filled(text string) (*slab.Cache, slab.GroupId) {
	cache := slab.NewCache(64, 4, 1<<20)
	id := must(cache.Begin(must(cache.Open()).Value)).Value
	check(must(cache.Push(id, slab.Bytes_View([]byte(text)))), "there is room")
	return cache, id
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
			filled("abc")
		}
	}()
	made := heap.Used() - before
	check(made > 100*64, "nothing is freed too early")
	is_free := func() bool { return heap.Used()-before < made/4 }
	collect(t, is_free)

	// Free doesn't wait for that, and the collector then frees nothing again.
	for range 100 {
		cache, _ := filled("abc")
		cache.Free()
	}
	check(is_free(), "Free frees at once")
	settle(t)
}

// What borrows keeps its lender as it was, and from the collector.
func TestKeeps(t *testing.T) {
	journal := journal_of(7, 8)
	reader := must(journal.Reader())
	fails(t, journal.Push(9), boundary.ErrBorrowed)
	fails(t, ok(journal.Finish()), boundary.ErrBorrowed)
	same(t, "the first", must(reader.Next()), boundary.Option[uint8]{Some: true, Value: 7})
	// What it lends is the journal's, and lasts without it.
	rest := must(must(reader.AsRef()).Rest())
	reader.Free()
	fails(t, ok(reader.Next()), boundary.ErrFreed)
	fails(t, ok(reader.AsRef()), boundary.ErrFreed)
	same(t, "the rest", string(must(rest.Copy())), "\x08")
	fails(t, journal.Push(9), nil)
	fails(t, ok(rest.Copy()), boundary.ErrOutlived)
	reader = must(journal.Reader())
	rest = must(must(reader.AsRef()).Rest())
	journal.Free()
	fails(t, ok(reader.Next()), boundary.ErrOutlived)
	fails(t, ok(must(reader.AsRef()).Rest()), boundary.ErrOutlived)
	fails(t, ok(rest.Copy()), boundary.ErrFreed)
	reader.Free()

	bytes := bytes_of("\x04ab")
	slip := must(boundary.Slip_(bytes))
	other := must(must(slip.AsRef()).Clone())
	must(boundary.SlipNumber(slip))
	fails(t, ok(boundary.SlipNumber(slip)), boundary.ErrFreed)
	fails(t, ok(bytes.AsMut()), boundary.ErrBorrowed)
	same(t, "to whom", string(must(must(must(other.AsRef()).GetWrittenTo()).Value.Copy())), "ab")
	other.Free()
	fails(t, ok(bytes.AsMut()), nil)
	bytes.Free()
	blank := boundary.Slip_NewBlank()
	check(!must(must(blank.AsRef()).GetWrittenTo()).Some, "a blank one is to nobody")
	blank.Free()
}

// The collector ends what lent something only after all that keeps it, and then does.
func TestKeptIsNoGarbage(t *testing.T) {
	reader := must(journal_of('a', 'b').Reader())
	slip := must(must(must(boundary.Slip_(bytes_of("\x04ab"))).AsRef()).Clone())
	settle(t)
	rest := must(must(reader.AsRef()).Rest())
	same(t, "the first", must(reader.Next()).Value, 'a')
	reader = nil
	settle(t)
	same(t, "the rest", string(must(rest.Copy())), "ab")
	same(t, "to whom", string(must(must(must(slip.AsRef()).GetWrittenTo()).Value.Copy())), "ab")
	if heap.Used() == 0 {
		t.Skip("only AddressSanitizer says what is allocated")
	}
	round := func() {
		for range 100 {
			text := strings.Repeat("x", 1000)
			must(must(must(boundary.Slip_(bytes_of(text))).AsRef()).Clone())
		}
	}
	before := heap.Used()
	round()
	made := heap.Used() - before
	check(made > 100*1000, "nothing is freed too early")
	// The library keeps the nodes of the handles for later ones. If a round left more than those, ten would leave too much.
	for range 10 {
		collect(t, func() bool { return heap.Used()-before < made/3 })
		round()
	}
	collect(t, func() bool { return heap.Used()-before < made/3 })
}

// Goroutines use what borrows while others free it and what lent it.
func TestKeptRaces(t *testing.T) {
	for n := range 200 {
		journal, bytes := boundary.NewJournal(), bytes_of("\x04ab")
		for one := range 40 {
			fails(t, journal.Push(byte(one+1)), nil)
		}
		reader, slip := must(journal.Reader()), must(boundary.Slip_(bytes))
		is_refused := func(err error) bool {
			switch err {
			case nil:
				return false
			case boundary.ErrFreed, boundary.ErrOutlived, boundary.ErrExclusive, boundary.ErrBorrowed:
			default:
				t.Error(err)
			}
			return true
		}
		var all sync.WaitGroup
		for range 2 {
			all.Go(func() {
				last := byte(0)
				for {
					next, err := reader.Next()
					if err == boundary.ErrExclusive || err == boundary.ErrBorrowed {
						runtime.Gosched()
						continue
					}
					if is_refused(err) || !next.Some {
						return
					}
					if next.Value <= last {
						t.Errorf("%d after %d", next.Value, last)
					}
					last = next.Value
				}
			})
			all.Go(func() {
				for range 20 {
					if lent, err := reader.AsRef(); !is_refused(err) {
						if rest, err := lent.Rest(); !is_refused(err) {
							if it, err := rest.Copy(); !is_refused(err) && len(it) != 0 && it[len(it)-1] != 40 {
								t.Errorf("the last is %d", it[len(it)-1])
							}
						}
					}
					lent, err := slip.AsRef()
					if is_refused(err) {
						continue
					}
					own, err := lent.Clone()
					if is_refused(err) {
						continue
					}
					if to, err := must(own.AsRef()).GetWrittenTo(); !is_refused(err) {
						check(to.Some && to.Value.Len() == 2, "to whom")
					}
					own.Free()
				}
			})
		}
		all.Go(func() {
			if n%2 == 0 {
				reader.Free()
			}
			journal.Free()
			bytes.Free()
			slip.Free()
		})
		all.Wait()
		reader.Free()
	}
}

// What Go still has a borrow of stays, also in a call that is the last to use it.
func TestNoEarlyFree(t *testing.T) {
	cache, id := filled("abc")
	settle(t)
	lent := must(must(cache.AsRef()).Chunk(id, 0)).Value
	settle(t)
	same(t, "a chunk", string(must(lent.Copy())), "abc")
	all := boundary.NewVecString(1)
	fails(t, all.Push(must(boundary.String_View("inside").Value.Clone())), nil)
	inside := must(must(all.AsRef()).Get(0))
	settle(t)
	same(t, "a part of a list", must(inside.Copy()), "inside")
}

// Bytes beside a pointer of Go's, as in a pool of packets, whose memory C may not get as a whole.
func TestBytesInside(t *testing.T) {
	type packet struct {
		bytes [4]byte
		from  *string
	}
	peer := "a peer"
	it := &packet{[4]byte{1, 2, 3, 4}, &peer}
	cache, id := filled("abc")
	defer cache.Free()
	check(must(cache.Push(id, slab.Bytes_View(it.bytes[1:]))), "it fits")
	check(is_bytes(must(must(cache.AsRef()).Chunk(id, 1)).Value, "\x02\x03\x04"), "the bytes in it")
	same(t, "a peer", *it.from, "a peer")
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

// Nothing at all and what is empty differ, and no address that Rattle has for either stops Go.
func TestEmpty(t *testing.T) {
	journal := boundary.NewJournal()
	defer journal.Free()
	empty := must(must(journal.AsRef()).Bytes())
	done := make(chan bool)
	go func() {
		// A new goroutine starts with a small stack.
		deep(1000)
		check(is_bytes(empty, "") && empty.Len() == 0, "an empty borrow")
		close(done)
	}()
	<-done
	same(t, "a hash", must(empty.Hash()), must(boundary.Bytes_View(nil).Hash()))
	check(is_bytes(must(must(boundary.String_View("").Value.Clone()).AsRef()), ""), "empty text")
	stream := slab.NewStreamSlab(8, 2)
	defer stream.Free()
	piece := must(stream.Append(slab.Bytes_View([]byte("abc"))))
	other := slab.NewStreamSlab(8, 2)
	defer other.Free()
	check(!must(must(other.AsRef()).Get(must(piece.AsRef()))).Some, "another stream has none")
	fails(t, stream.Release(piece), nil)
	fails(t, stream.Release(piece), slab.ErrFreed)
}

func TestValues(t *testing.T) {
	check(boundary.String_View("caf\xc3\xa9").Some && !boundary.String_View("caf\xc3").Some, "text is UTF-8")
	// Those that hide their fields, and have six bytes of padding.
	one, again, other := boundary.NewAcked(5, 9).Value, boundary.NewAcked(5, 9).Value, boundary.NewAcked(5, 8).Value
	check(one.Equal(again) && one.Hash() == again.Hash() && !one.Equal(other), "values compare as in Rattle")
	// Those that show them compare in Go.
	check(boundary.Stamp{IsPaid: true, Day: 4} == boundary.Stamp{IsPaid: true, Day: 4}, "stamps compare")
	for _, it := range []any{one, boundary.Sample{}, boundary.Signal{}, boundary.BytesRef{}} {
		check(!reflect.TypeOf(it).Comparable(), "== doesn't compile where it isn't Rattle's")
	}
	texts := map[boundary.Stamp]string{{Day: 4}: "four"}
	same(t, "what a stamp finds", texts[boundary.Stamp{Day: 4}], "four")
	a, b := must(bytes_of("ab").AsRef()), boundary.Bytes_View([]byte("ab"))
	check(must(a.Equal(b)) && must(a.Hash()) == must(b.Hash()), "bytes compare wherever they are")
	check(!must(a.Equal(boundary.Bytes_View([]byte("ac")))), "other bytes differ")
	why := boundary.Code_TryFromArrayU82([2]uint8{9, 2})
	check(!why.Ok && why.Error.Tag == boundary.NoCode_Order && why.Error.Order.Low == 9, "why there is none")
	code := boundary.Code_TryFromArrayU82([2]uint8{2, 9})
	same(t, "a code's parts", code.Value.IntoTupleU8U8(), struct{ V0, V1 uint8 }{2, 7})
	same(t, "the number that Rattle gives it", int(boundary.Refused_Unknown), 7)
}

// Writes a message, reads it back, and has the library compare the two. The bytes stay the library's.
func TestMessages(t *testing.T) {
	text := func(it string) *moqwire.String { return must(moqwire.String_View(it).Value.Clone()) }
	payload := must(moqwire.Bytes_View([]byte("payload")).Clone())
	datagram := must(moqwire.Datagram_FromFields(3, moqwire.Option[uint64]{}, 4, payload))
	for _, it := range []struct {
		kind    moqwire.Kind
		message *moqwire.Message
	}{
		{moqwire.Kind_Group, moqwire.Message_NewGroup(moqwire.Group{Subscribe: 1, Key: 1<<64 - 1, FrameStart: 2})},
		{moqwire.Kind_Datagram, must(moqwire.Message_NewDatagram(datagram))},
		{moqwire.Kind_AuthError, must(moqwire.Message_NewAuthError(must(moqwire.AuthError_FromFields(6, text("expired")))))},
	} {
		wanted := must(must(it.message.AsRef()).Clone())
		written := must(moqwire.Write(moqwire.Version_Lite07, it.message))
		check(written.Ok, "it can be written")
		lent := must(written.Value.AsRef())
		read := must(moqwire.Read_(moqwire.Version_Lite07, it.kind, lent))
		check(read.Ok, "it can be read")
		same(t, "how much was read", int(must(must(read.Value.AsRef()).GetConsumed())), lent.Len())
		check(must(must(must(read.Value.AsRef()).GetMessage()).Equal(must(wanted.AsRef()))), "it comes back")
	}
	short := must(moqwire.Read_(moqwire.Version_Lite07, moqwire.Kind_Group, moqwire.Bytes_View(nil)))
	check(!short.Ok && short.Value == nil && short.Error.Tag == moqwire.ReadError_Short, "nothing is no message")
}
