
// Only asynchronous calls need what follows.
import Dispatch

// The library takes one dispatcher, before the first call. Work never waits, so any of the queue's threads may run it.
private let dispatching: Void = PREFIX_set_dispatcher({ _, work in
    // Swift has no raw pointer that another thread may get.
    let address = UInt(bitPattern: work)
    DispatchQueue.global().async { PREFIX_work_run(OpaquePointer(bitPattern: address)) }
}, nil)

/// Ends asynchronous calls for good, and blocks until each that started is done. A later one throws `BindingError.closed`.
/// What the library gave still works.
public func shutdown() {
    PREFIX_shutdown()
}

// One asynchronous call. Its caller has it, and so does the library until it called back. The last of them to go frees the task.
private final class AsyncCall<Value: ~Copyable>: @unchecked Sendable {
    private enum State { case pending, completed, cancelled, closed }
    private let lock = NSLock()
    private var state = State.pending
    private var value: Value?
    private var waiter: CheckedContinuation<Void, Never>?
    private var task: OpaquePointer?

    init() { value = nil }
    deinit { PREFIX_task_free(task) }

    func own(_ task: OpaquePointer) {
        lock.lock()
        defer { lock.unlock() }
        self.task = task
    }

    // Whoever ends it first takes the waiter, so that nobody resumes it twice. A result that comes later is dropped.
    private func end(_ state: State, _ value: consuming Value?) -> Bool {
        lock.lock()
        guard self.state == .pending else {
            lock.unlock()
            return false
        }
        self.state = state
        self.value = consume value
        let waiter = self.waiter
        self.waiter = nil
        lock.unlock()
        waiter?.resume()
        return true
    }

    func complete(_ value: consuming Value) { _ = end(.completed, consume value) }
    func refuse() { _ = end(.closed, nil) }
    private func cancel() {
        // Only the caller cancels, which has the task.
        if end(.cancelled, nil) { PREFIX_task_cancel(task) }
    }

    private func wait(_ waiter: CheckedContinuation<Void, Never>) {
        lock.lock()
        let isPending = state == .pending
        if isPending { self.waiter = waiter }
        lock.unlock()
        if !isPending { waiter.resume() }
    }

    private func take() throws -> Value {
        lock.lock()
        defer { lock.unlock() }
        switch state {
        case .cancelled: throw CancellationError()
        case .closed: throw BindingError.closed
        case .pending, .completed: return value.take()!
        }
    }

    func result() async throws -> Value {
        await withTaskCancellationHandler {
            await withCheckedContinuation { wait($0) }
        } onCancel: {
            cancel()
        }
        return try take()
    }
}
