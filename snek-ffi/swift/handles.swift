// Drop the only Swift owner on this thread while the other one holds the bytes.
// The C handle must live until the last borrow ends, even under optimization.
import Bindings
import Dispatch

func drop(_ value: consuming Cache) {}

@main struct Handles {
    static func main() throws {
        let cache = Cache.new(64, 1, 64)
        let group = try cache.begin(cache.open()!)!
        let pushed = try cache.push(group, BytesRef([UInt8](1...4).span))
        precondition(pushed)
        let held = DispatchSemaphore(value: 0)
        let dropped = DispatchSemaphore(value: 0)
        let done = DispatchSemaphore(value: 0)
        let ref = try cache.asRef()
        DispatchQueue.global().async {
            let id = try! ref.chunk(group, 0)!
            try! id.withSpan { bytes in
                held.signal()
                dropped.wait()
                precondition(bytes[0] == 1 && bytes[3] == 4)
            }
            done.signal()
        }
        held.wait()
        drop(cache)
        dropped.signal()
        done.wait()

        let store = StreamSlab.new(8, 1)
        let tail = try store.tail(1)!
        try tail.withMutableSpan { bytes in
            bytes[0] = 7
            do {
                _ = try store.publish(1)
                fatalError("published under an exclusive hold")
            } catch BindingError.status { }
        }
        let piece = try store.publish(1)!
        let chunk = try store.asRef().get(piece.asRef())!
        var pending: SliceRef? = consume piece
        try chunk.withSpan { bytes in
            precondition(bytes[0] == 7)
            do {
                try store.release(pending.take()!)
                fatalError("released a piece under a shared hold")
            } catch let failure as MoveFailure<SliceRef> {
                pending = failure.recover()
                precondition(failure.recover() == nil)
            }
        }
        precondition(try! pending!.asRef().len() == 1)
        try store.release(pending.take()!)
        do {
            try chunk.withSpan { _ in fatalError("stale bytes") }
        } catch BindingError.status { }
    }
}
