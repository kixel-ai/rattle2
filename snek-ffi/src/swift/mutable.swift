public struct NAMEMut: ~Copyable {
    fileprivate let raw: CTYPE_mut
    fileprivate let owner: Handle
    public var count: Int { CTYPE_mut_len(raw) }

    public func withMutableSpan<R>(_ body: (inout MutableSpan<UInt8>) throws -> R) throws -> R {
        defer { withExtendedLifetime(owner) {} }
        var held = PREFIX_hold()
        try check(CTYPE_mut_hold(raw, &held))
        defer { _ = PREFIX_hold_release(&held) }
        let ptr = UnsafeMutableRawPointer(mutating: PREFIX_hold_ptr(&held))?.assumingMemoryBound(to: UInt8.self)
        let buffer = UnsafeMutableBufferPointer(start: ptr, count: PREFIX_hold_len(&held))
        var span = buffer.mutableSpan
        return try body(&span)
    }
}
