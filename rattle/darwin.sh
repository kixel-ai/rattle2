#!/usr/bin/env bash
# darwin.sh FILE IDENTIFIER
#
# Finishes a Mach-O executable that we link for macOS, so that its bytes depend only on its code and IDENTIFIER, and checks that it
# has no path of the builder and needs no library but the system's.
set -euo pipefail

[ $# = 2 ] || {
	echo "usage: $0 FILE IDENTIFIER" >&2; exit 2
}
file=$1

# The linker signs with the name of the file that it writes. The UUID below is a hash of the file, so that name can't stay.
codesign --remove-signature "$file"
python3 -I - "$file" <<'PY'
import hashlib
import struct
import sys

path = sys.argv[1]
data = bytearray(open(path, "rb").read())
if data[:4] != b"\xcf\xfa\xed\xfe":
    raise SystemExit(f"error: {path} is not a little-endian 64-bit Mach-O")
ncmds = struct.unpack_from("<I", data, 16)[0]
offset = 32
for _ in range(ncmds):
    if offset + 8 > len(data):
        raise SystemExit(f"error: {path} has a truncated Mach-O load command")
    command, size = struct.unpack_from("<II", data, offset)
    if size < 8 or offset + size > len(data):
        raise SystemExit(f"error: {path} has an invalid Mach-O load command")
    if command == 0x1b:
        if size < 24:
            raise SystemExit(f"error: {path} has a short LC_UUID command")
        uuid_offset = offset + 8
        data[uuid_offset:uuid_offset + 16] = b"\0" * 16
        uuid = bytearray(hashlib.sha256(data).digest()[:16])
        uuid[6] = (uuid[6] & 0x0f) | 0x40
        uuid[8] = (uuid[8] & 0x3f) | 0x80
        data[uuid_offset:uuid_offset + 16] = uuid
        open(path, "wb").write(data)
        break
    offset += size
else:
    raise SystemExit(f"error: {path} has no LC_UUID command")
PY
codesign --force --sign - --identifier "$2" --timestamp=none "$file"

if LC_ALL=C grep -aqE '/(Users|nix/store)/' "$file"; then
	echo "error: $file contains a builder path" >&2
	exit 1
fi
if ! otool -L "$file" | awk 'NR > 1 && $1 !~ "^/usr/lib/" && $1 !~ "^/System/Library/" { found = 1 } END { exit found }'; then
	echo "error: $file links a non-system library" >&2
	exit 1
fi
