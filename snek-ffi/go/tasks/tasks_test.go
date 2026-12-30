// Calls that take a context, which race with its end, with Free and with Close. `test.sh` runs them with AddressSanitizer, which
// also sees what nobody freed, and `async.sh` with Go's race detector.

package tasks

import (
	"context"
	"errors"
	"runtime"
	"sync"
	"testing"

	"replay/by_hand/go/kept"
	"replay/by_hand/go/lent"
)

func must[T any](it T, err error) T {
	if err != nil {
		panic(err)
	}
	return it
}

func fails(t *testing.T, got, wanted error) {
	t.Helper()
	if !errors.Is(got, wanted) {
		t.Fatalf("got %v, not %v", got, wanted)
	}
}

func same[T comparable](t *testing.T, got, wanted T) {
	t.Helper()
	if got != wanted {
		t.Fatalf("got %v, not %v", got, wanted)
	}
}

func page(size int) *kept.Page {
	return must(kept.NewPage(kept.Bytes_View(make([]byte, size))))
}

func marks(all ...uint32) *lent.VecMark {
	it := lent.NewVecMark(uint(len(all)))
	for _, one := range all {
		if err := it.Push(lent.NewMark(one)); err != nil {
			panic(err)
		}
	}
	return it
}

func size(t *testing.T, it *kept.Page) uint64 {
	t.Helper()
	got, err := kept.Routed(it, false)
	fails(t, err, nil)
	return got.Error
}

func sum(t *testing.T, it *lent.VecMark) uint32 {
	t.Helper()
	got, err := lent.Taken(it)
	fails(t, err, nil)
	return got
}

// late ends only once the call looks at it for the second time, which is after the result came.
type late struct {
	context.Context
	looks int
}

func (it *late) Err() error {
	it.looks++
	if it.looks > 1 {
		return context.Canceled
	}
	return nil
}

func TestResults(t *testing.T) {
	ctx := context.Background()
	same(t, must(kept.DoubledContext(ctx, 21)), 42)
	fails(t, kept.EndedContext(ctx, page(3)), nil)
	same(t, size(t, must(kept.EitherContext(ctx, page(3), page(4), false))), 4)

	ok := must(kept.RoutedContext(ctx, page(5), true))
	same(t, ok.Ok, true)
	same(t, size(t, ok.Value), 5)
	failed := must(kept.RoutedContext(ctx, page(6), false))
	same(t, failed.Ok, false)
	same(t, failed.Error, 6)

	same(t, must(lent.TakenContext(ctx, marks(7, 8))), 15)
	for _, success := range []bool{true, false} {
		got := must(lent.RoutedContext(ctx, marks(7), success))
		same(t, got.Ok, success)
		own, none := got.Value, got.Error
		if !success {
			own, none = none, own
		}
		same(t, none, nil)
		same(t, sum(t, own), 7)
	}
}

// A refused call starts nothing and takes nothing.
func TestRefused(t *testing.T) {
	ctx := context.Background()
	moved, whole := page(1), page(2)
	fails(t, kept.Ended(moved), nil)
	_, err := kept.EitherContext(ctx, whole, moved, true)
	fails(t, err, kept.ErrFreed)
	reader := must(whole.Reader())
	_, err = kept.RoutedContext(ctx, whole, true)
	fails(t, err, kept.ErrBorrowed)
	reader.Free()
	same(t, size(t, whole), 2)
}

func TestEndedContext(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	whole := page(2)
	_, err := kept.RoutedContext(ctx, whole, true)
	fails(t, err, context.Canceled)
	same(t, size(t, whole), 2)

	expired, stop := context.WithTimeout(context.Background(), 0)
	defer stop()
	_, err = kept.DoubledContext(expired, 1)
	fails(t, err, context.DeadlineExceeded)

	// The result came first, but the context wins, and frees it.
	for _, success := range []bool{true, false} {
		got, err := lent.RoutedContext(&late{Context: context.Background()}, marks(7), success)
		fails(t, err, context.Canceled)
		same(t, got, lent.Result[*lent.VecMark, *lent.VecMark]{})
	}
}

// Whoever wins, the result has one owner.
func TestCancelRacesCompletion(t *testing.T) {
	var all sync.WaitGroup
	for worker := range 8 {
		all.Go(func() {
			for n := range 200 {
				ctx, cancel := context.WithCancel(context.Background())
				given := marks(7)
				ended := make(chan struct{})
				go func() {
					for range (n + worker) % 16 {
						runtime.Gosched()
					}
					cancel()
					close(ended)
				}()
				got, err := lent.RoutedContext(ctx, given, n%2 == 0)
				if err == nil {
					if got.Ok != (n%2 == 0) {
						t.Error("the wrong outcome")
					}
				} else if err != context.Canceled || got.Value != nil || got.Error != nil {
					t.Errorf("got %v with %v", got, err)
				}
				got.Value.Free()
				got.Error.Free()
				given.Free()
				<-ended
			}
		})
	}
	all.Wait()
}

func TestFreeRacesStart(t *testing.T) {
	for range 500 {
		given := page(3)
		freed := make(chan struct{})
		go func() {
			given.Free()
			close(freed)
		}()
		got, err := kept.RoutedContext(context.Background(), given, true)
		if err != nil {
			fails(t, err, kept.ErrFreed)
		} else {
			same(t, size(t, got.Value), 3)
		}
		<-freed
	}
}

// This is for good, so it comes last.
func TestCloseRacesCalls(t *testing.T) {
	ctx := context.Background()
	var ready, all sync.WaitGroup
	for range 8 {
		ready.Add(1)
		all.Go(func() {
			ready.Done()
			for {
				given := page(3)
				got, err := kept.RoutedContext(ctx, given, true)
				given.Free()
				if err != nil {
					if err != kept.ErrClosed {
						t.Errorf("got %v", err)
					}
					return
				}
				got.Value.Free()
			}
		})
	}
	ready.Wait()
	for range 2 {
		all.Go(kept.Close)
	}
	all.Wait()
	lent.Close()
	lent.Close()

	// It takes nothing, and other calls still work.
	given := page(4)
	_, err := kept.RoutedContext(ctx, given, true)
	fails(t, err, kept.ErrClosed)
	same(t, size(t, given), 4)
	_, err = lent.TakenContext(ctx, nil)
	fails(t, err, lent.ErrClosed)
	ended, cancel := context.WithCancel(ctx)
	cancel()
	_, err = kept.DoubledContext(ended, 1)
	fails(t, err, context.Canceled)
}
