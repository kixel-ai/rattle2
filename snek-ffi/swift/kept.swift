// What borrows retains its lender. The last of them to go frees it, on any thread.
import Bindings
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

func drop<T: ~Copyable>(_ value: consuming T) {}

// As in snek/std.h.
let borrowed: Int32 = 3, moved: Int32 = 1, exclusive: Int32 = 2, outlived: Int32 = 6

// As `precondition`, whose argument can't throw.
func expect(_ is_so: Bool) { precondition(is_so) }

func fails(_ expected: Int32, _ body: () throws -> Void) {
    do {
        try body()
        fatalError("no status \(expected)")
    } catch BindingError.status(let status) {
        precondition(status == expected, "status \(status), not \(expected)")
    } catch { fatalError("\(error)") }
}

func says(_ ref: BytesRef, _ expected: [UInt8]) throws {
    try ref.withSpan { bytes in
        precondition(bytes.count == expected.count)
        for i in expected.indices { precondition(bytes[i] == expected[i]) }
    }
}

func page(_ bytes: [UInt8]) throws -> Page { try Page.new(BytesRef(bytes.span)) }
func owned(_ bytes: [UInt8]) throws -> Bytes { try BytesRef(bytes.span).clone() }

// ThreadSanitizer follows these threads. On Linux it doesn't see how Dispatch orders its own.
struct Threads: ~Copyable {
    private final class Body: Sendable {
        let run: @Sendable () throws -> Void
        init(_ run: @escaping @Sendable () throws -> Void) { self.run = run }
    }
    private var all: [pthread_t] = []

    mutating func start(_ body: @escaping @Sendable () throws -> Void) {
        let data = Unmanaged.passRetained(Body(body)).toOpaque()
        #if canImport(Darwin)
        var thread: pthread_t?
        let status = pthread_create(&thread, nil, { Threads.run($0) }, data)
        #else
        var thread: pthread_t? = pthread_t()
        let status = pthread_create(&thread!, nil, { Threads.run($0!) }, data)
        #endif
        precondition(status == 0)
        all.append(thread!)
    }
    private static func run(_ data: UnsafeMutableRawPointer) -> UnsafeMutableRawPointer? {
        do { try Unmanaged<Body>.fromOpaque(data).takeRetainedValue().run() } catch { fatalError("\(error)") }
        return nil
    }
    consuming func join() {
        for it in all { precondition(pthread_join(it, nil) == 0) }
    }
}

// What several threads may use.
final class Box<T: ~Copyable & Sendable>: Sendable {
    let value: T
    init(_ value: consuming T) { self.value = value }
}

@main struct Kept {
    static func reads() throws {
        let page = try page([7, 8])
        let reader = try page.reader()
        fails(borrowed) { try page.push(9) }
        expect(try reader.next() == 7)
        // What it lends is the page's, and lasts without the reader.
        let rest = try reader.asRef().rest()
        try says(rest, [8])
        expect(try reader.next() == 8)
        expect(try reader.next() == nil)
        drop(reader)
        try says(rest, [8])
        try page.push(9)
        fails(outlived) { try rest.withSpan { _ in fatalError("stale bytes") } }

        // A call that takes it ends its borrow.
        let last = try page.reader()
        expect(try sum(last) == 24)
        try page.push(1)
    }

    // A call that never began gives back what it was to take.
    static func refuses() throws {
        var kept: Page? = try page([1])
        do {
            _ = try kept.take()!.titled(SnekStringRef([0xff].span))
            fatalError("text that isn't UTF-8")
        } catch let failure as MoveFailure<Page> {
            guard case BindingError.invalidUTF8 = failure.reason else { fatalError("\(failure.reason)") }
            kept = failure.recover()
        }
        let titled = try kept.take()!.titled(SnekStringRef([2, 3].span))
        expect(try sum(titled.reader()) == 6)
    }

    static func outlives() throws {
        // No other reference is left to the page, nor then to the reader.
        let reader = try page([1, 2, 3]).reader()
        expect(try reader.next() == 1)
        let rest = try reader.asRef().rest()
        drop(reader)
        try says(rest, [2, 3])

        let over = try Reader.over(owned([4, 5]))
        expect(try over.next() == 4)
        expect(try sum(over) == 5)
    }

    static func clones() throws {
        let bytes = try owned([4, 5, 6])
        let first = try label(bytes)
        let clone = try first.asRef().clone()
        drop(first)
        fails(borrowed) { _ = try bytes.asMut() }
        drop(bytes)
        let again = try clone.asRef().clone()
        let text = try clone.asRef().get_written_text()!
        drop(clone)
        try says(text, [5, 6])
        expect(try again.asRef().get_written_number() == 4)
        drop(again)
        try says(text, [5, 6])

        // One that borrows nothing has no lender.
        let blank = Label.new_blank()
        guard case .Blank = try blank.asRef().which() else { fatalError("not blank") }
        expect(try blank.asRef().get_written_text() == nil)
        expect(try blank.asRef().clone().asRef().get_written_number() == nil)
        let written = try Label.new_written(owned([8]), 3)
        try says(written.asRef().get_written_text()!, [8])
    }

    // Each thread has its own reader. This one drops the page meanwhile.
    static func freed() throws {
        var threads = Threads()
        do {
            let page = try page(Array(1...40))
            for _ in 0..<4 {
                let reader = Box(try page.reader())
                threads.start {
                    var last: UInt8 = 0
                    while let next = try reader.value.next() {
                        precondition(next == last + 1)
                        last = next
                        let rest = try reader.value.asRef().rest()
                        precondition(rest.count == 40 - Int(last))
                        if last < 40 { try rest.withSpan { precondition($0[$0.count - 1] == 40) } }
                    }
                    precondition(last == 40)
                }
            }
            drop(page)
        }
        threads.join()
    }

    // All share one reader, whose calls that change it are one at a time, and one label that each clones.
    static func shared() throws {
        let reader = Box(try page(Array(1...40)).reader())
        let label = Box(try label(owned([4, 5, 6])))
        var threads = Threads()
        for _ in 0..<4 {
            threads.start {
                var last: UInt8 = 0
                while true {
                    do {
                        guard let next = try reader.value.next() else { return }
                        precondition(next > last)
                        last = next
                    } catch BindingError.status(let status) where status == exclusive || status == borrowed {
                        continue
                    }
                    try says(label.value.asRef().clone().asRef().get_written_text()!, [5, 6])
                }
            }
        }
        threads.join()
        expect(try reader.value.next() == nil)
    }

    static func main() throws {
        try reads()
        try refuses()
        try outlives()
        try clones()
        for _ in 0..<200 {
            try freed()
            try shared()
        }
    }
}
