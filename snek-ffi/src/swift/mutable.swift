public struct NAMEMut {
    fileprivate let raw: CTYPE_mut
    fileprivate let owner: Handle
    public var count: Int { raw.len }

    public func withMutableSpan<R>(_ body: (inout MutableSpan<UInt8>) throws -> R) throws -> R {
        defer { withExtendedLifetime(owner) {} }
        var status: Int32 = 0
        var held = PREFIX_hold_room()
        PREFIX_hold(raw.node, raw.epoch, true, &status, &held)
        try check(status)
        defer { PREFIX_release(raw.node, raw.epoch, true, &held) }
        let buffer = UnsafeMutableBufferPointer(start: raw.ptr, count: raw.len)
        var span = buffer.mutableSpan
        return try body(&span)
    }
}
