// Asynchronous calls that race with the cancellation of their Swift task and with `shutdown()`.
import Bindings

func page(_ bytes: [UInt8]) throws -> Page { try Page.new(BytesRef(bytes.span)) }

func size(_ page: consuming Page) throws -> UInt64 {
    switch try routed(page, false) {
    case .ok: fatalError("a page came back")
    case .err(let size): return size
    }
}

enum End: Equatable { case page(UInt64), size(UInt64), cancelled, closed }

func end(_ bytes: Int, _ success: Bool) async throws -> End {
    do {
        switch try await routed_async(page([UInt8](repeating: 7, count: bytes)), success) {
        case .ok(let page): return .page(try size(page))
        case .err(let size): return .size(size)
        }
    } catch is CancellationError {
        return .cancelled
    } catch BindingError.closed {
        return .closed
    }
}

@main struct Tasks {
    static func results() async throws {
        let doubled = try await doubled_async(21)
        precondition(doubled == 42)
        try await ended_async(page([1]))
        let second = try await either_async(page([1]), page([1, 2]), false)
        let count = try size(second)
        precondition(count == 2)
        let ok = try await end(3, true), err = try await end(4, false)
        precondition(ok == .page(3) && err == .size(4))
    }

    // A refused call starts nothing. One that would move gives its page back, and several stay with the caller.
    static func refused() async throws {
        let whole = try page([1, 2])
        let reader = try whole.reader()
        var back: Page?
        do {
            _ = try await routed_async(whole, true)
            fatalError("moved a borrowed page")
        } catch let failure as MoveFailure<Page> {
            back = failure.recover()
        }
        _ = try sum(reader)
        let one = back.take()!, other = try page([3])
        let first = try await either_async(one, other, true)
        let count = try size(first)
        precondition(count == 2)
        do {
            _ = try await either_async(one, other, true)
            fatalError("moved a page twice")
        } catch BindingError.status(let status) { precondition(status == 1) }
    }

    static func cancelled() async throws {
        // Before it starts, which it can't miss.
        let early = Task {
            while !Task.isCancelled { await Task.yield() }
            return try await end(1, true)
        }
        early.cancel()
        let got = try await early.value
        precondition(got == .cancelled || got == .page(1))

        // While it runs. A result that lost drops its page, which AddressSanitizer sees.
        try await withThrowingTaskGroup(of: Void.self) { group in
            for worker in 0..<8 {
                group.addTask {
                    for n in 0..<200 {
                        let success = n % 2 == 0
                        let call = Task { try await end(5, success) }
                        for _ in 0..<(n + worker) % 16 { await Task.yield() }
                        call.cancel()
                        let got = try await call.value
                        precondition(got == .cancelled || got == (success ? .page(5) : .size(5)))
                    }
                }
            }
            try await group.waitForAll()
        }
    }

    // This is for good, so it comes last.
    static func closed() async throws {
        try await withThrowingTaskGroup(of: Void.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    while true {
                        let got = try await end(2, true)
                        if got == .closed { return }
                        precondition(got == .page(2))
                    }
                }
            }
            for _ in 0..<2 { group.addTask { shutdown() } }
            try await group.waitForAll()
        }
        let late = try await end(2, true)
        precondition(late == .closed)
        let count = try size(page([1, 2, 3]))
        precondition(count == 3)
    }

    static func main() async throws {
        try await results()
        try await refused()
        try await cancelled()
        try await closed()
    }
}
