// What the replays that snek-ffi/examples/replay writes share.

package replay

import (
	"bufio"
	"encoding/hex"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"testing"
)

func some[T any](it T) *T {
	return &it
}

func zero[T any](T) (it T) {
	return it
}

func same[T any](t *testing.T, at string, got, wanted T) {
	t.Helper()
	if !reflect.DeepEqual(got, wanted) {
		t.Fatalf("%s: got %+v, and Rattle's interpreter gives %+v", at, got, wanted)
	}
}

// held is what each package has for a value in Rust's memory.
type held[T any] interface {
	Copy() (T, error)
	View(func(T)) error
	Free()
}

// holds compares it in place and as a copy, which has to outlive it, and frees it.
func holds[T any](t *testing.T, at string, got held[T], wanted T) {
	t.Helper()
	viewed := false
	err := got.View(func(it T) {
		viewed = true
		same(t, at, it, wanted)
	})
	same(t, at, err, nil)
	same(t, at, viewed, true)
	copied, err := got.Copy()
	same(t, at, err, nil)
	got.Free()
	same(t, at, copied, wanted)
	if _, err := got.Copy(); err == nil {
		t.Fatalf("%s: it gave a copy after Free", at)
	}
}

func lines(t *testing.T, library, name string) *bufio.Scanner {
	file, err := os.Open(filepath.Join(os.Getenv("RATTLE"), library, "mir", name+".txt"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { file.Close() })
	it := bufio.NewScanner(file)
	it.Buffer(nil, 1<<20)
	return it
}

// The first cases of a file, which the interpreter answered in another. The crates' own tests try all of them.
func cases(t *testing.T, library, name string, answer func([]byte) uint64) {
	inputs, answers := lines(t, library, "cases"), lines(t, library, name)
	for n := range 64 {
		if !inputs.Scan() || !answers.Scan() {
			t.Fatal(name, "has too few cases")
		}
		bytes, err := hex.DecodeString(inputs.Text())
		if err != nil {
			t.Fatal(err)
		}
		if got := strconv.FormatUint(answer(bytes), 10); got != answers.Text() {
			t.Fatalf("case %d of %s: got %s, and Rattle's interpreter gives %s", n, name, got, answers.Text())
		}
	}
}
