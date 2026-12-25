// What the replays that snek-ffi/examples/replay writes share.

package replay

import (
	"bufio"
	"encoding/hex"
	"hash/maphash"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"testing"
)

type step struct {
	at   string
	call func()
}

// broken is why a step ended.
type broken string

func check(is bool, what string) {
	if !is {
		panic(broken("this isn't so: " + what))
	}
}

func must[T any](it T, err error) T {
	if err != nil {
		panic(broken("a call failed: " + err.Error()))
	}
	return it
}

func replay(t *testing.T, steps []step) {
	at := ""
	defer func() {
		switch it := recover().(type) {
		case nil:
		case broken:
			t.Fatalf("%s: %s", at, string(it))
		default:
			panic(it)
		}
	}()
	for _, it := range steps {
		at = it.at
		it.call()
	}
}

func hash[T comparable](it T) uint64 {
	return maphash.Comparable(seed, it)
}

var seed = maphash.MakeSeed()

func float32_of(bits uint32) float32 { return math.Float32frombits(bits) }
func float64_of(bits uint64) float64 { return math.Float64frombits(bits) }
func bits_of_float32(it float32) uint32 { return math.Float32bits(it) }
func bits_of_float64(it float64) uint64 { return math.Float64bits(it) }

// is_bytes says whether a borrow leads to these bytes, where they are and as a copy.
func is_bytes(got any, wanted string) bool {
	seen, copied := "", wanted
	var errs [2]error
	switch it := got.(type) {
	case interface {
		Read(func([]byte)) error
		Copy() ([]byte, error)
	}:
		errs[0] = it.Read(func(it []byte) { seen = "seen" + string(it) })
		var own []byte
		own, errs[1] = it.Copy()
		copied = string(own)
	case interface {
		Read(func(string)) error
		Copy() (string, error)
	}:
		// What it lends ends with the call.
		errs[0] = it.Read(func(it string) { seen = "seen" + it })
		copied, errs[1] = it.Copy()
	case interface{ Write(func([]byte)) error }:
		errs[0] = it.Write(func(it []byte) { seen = "seen" + string(it) })
	}
	return errs == [2]error{} && seen == "seen"+wanted && copied == wanted
}

// number is one of a list, where it lies.
func number[T any](got interface{ Read(func([]T)) error }, n int) (out T) {
	check(got.Read(func(all []T) { out = all[n] }) == nil, "a list can be read")
	return out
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
