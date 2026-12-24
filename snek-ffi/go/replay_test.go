// What the replays that snek-ffi/examples/replay writes share.

package replay

import (
	"bufio"
	"encoding/hex"
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"testing"
)

// What each view returns, for its caller to get back.
var errView = errors.New("what the view returned")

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
