// A borrow that the library cuts from Go's own memory, over the hand-written `snek-ffi/cut`.

package replay

import (
	"runtime"
	"testing"

	"replay/by_hand/go/cut"
)

// A borrow of nothing at the end of Go's memory leads nowhere behind it. There may be memory that Go freed, and its garbage
// collector stops the program for a pointer to that.
func TestCutToNothing(t *testing.T) {
	const size = 5 << 13 // Whole pages, so that the next one of these starts where this ends.
	var kept [][]byte
	func() {
		all := make([][]byte, 64)
		for n := range all {
			all[n] = make([]byte, size)
		}
		for n := 0; n < len(all); n += 2 {
			kept = append(kept, all[n])
		}
	}()
	runtime.GC()
	var ends []cut.BytesRef
	for _, own := range kept {
		own[size-1] = 7
		last := must(cut.After(cut.Bytes_View(own), size-1))
		check(is_bytes(last, "\x07"), "the last byte")
		fails(t, last.Read(func(it []byte) { check(&it[0] == &own[size-1], "it is no copy") }), nil)
		ends = append(ends, must(cut.After(last, 1)))
	}
	runtime.GC()
	for _, end := range ends {
		check(end.Len() == 0 && is_bytes(end, ""), "nothing is left")
		// It can go into another call.
		check(is_bytes(must(cut.After(end, 0)), ""), "nothing of nothing")
	}
	check(is_bytes(must(cut.After(cut.Bytes_View(nil), 0)), ""), "nothing of none")
	runtime.KeepAlive(kept)
}
