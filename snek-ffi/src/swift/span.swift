// A Swift span is opened only inside the C call. A foreign span, conversely,
// is opened only after checking the epoch and holding it until the body exits.
public struct NAMERef: ~Escapable {
    fileprivate let owner: Handle?
    private let raw: CTYPE_ref
    private let local: Span<ITEM>
    public var count: Int { owner == nil ? local.count : CTYPE_ref_len(raw) }

    @_lifetime(copy input)
    public init(_ input: Span<ITEM>) {
        local = input
        owner = nil
        raw = .init()
    }

    @_lifetime(immortal)
    fileprivate init(_ ref: CTYPE_ref, _ handle: Handle) {
        local = .init()
        owner = handle
        raw = ref
    }

    fileprivate func withRaw<R>(_ body: (CTYPE_ref) throws -> R) throws -> R {
        if let owner {
            defer { withExtendedLifetime(owner) {} }
            return try body(raw)
        }
        return try local.withUnsafeBufferPointer { buffer in
            VIEW
        }
    }

    public func withSpan<R>(_ body: (Span<ITEM>) throws -> R) throws -> R {
        guard let owner else { return try body(local) }
        defer { withExtendedLifetime(owner) {} }
        var held = PREFIX_hold()
        try check(CTYPE_ref_hold(raw, &held))
        defer { _ = PREFIX_hold_release(&held) }
        let ptr = PREFIX_hold_ptr(&held)?.assumingMemoryBound(to: ITEM.self)
        let buffer = UnsafeBufferPointer<ITEM>(start: ptr, count: PREFIX_hold_len(&held))
        return try body(buffer.span)
    }
}
