/-!
What a varint is, from the two standards alone. Nothing here knows of WebAssembly, `wasm2lean`, Rattle or the code.
-/
namespace Spec

/-- The number that some bytes are, with the most significant first. -/
def number (bytes : List Nat) : Nat := bytes.foldl (fun high byte => high * 256 + byte) 0

/-- `more` bytes follow the first, of which the lowest `bits` bits count. Gives the number, and the bytes behind it. -/
def take (more bits first : Nat) (rest : List Nat) : Option (Nat × List Nat) :=
  if rest.length < more then none else some (number (first % 2 ^ bits :: rest.take more), rest.drop more)

/-- RFC 9000, section 16: the two most significant bits of the first byte are the base-2 logarithm of the length. -/
def quic : List Nat → Option (Nat × List Nat)
  | [] => none
  | first :: rest => take (2 ^ (first / 64) - 1) 6 first rest

/-- How many of a byte's most significant bits are 1 before the first 0. -/
def ones (byte : Nat) : Nat := ((List.range 8).takeWhile fun i => byte.testBit (7 - i)).length

/-- moq-transport, draft 18 and later, section 1.4.1: as many bytes follow as the first has leading ones, and its bits
after the first 0 count. Draft 17 is the same but has no form of 7 bytes. -/
def leadingOnes : List Nat → Option (Nat × List Nat)
  | [] => none
  | first :: rest => take (ones first) (7 - ones first) first rest

/-- What an export of `rattle/varint` reads: a byte whose lowest bit says the form, and then the varint. -/
def read : List Nat → Option (Nat × List Nat)
  | [] => none
  | form :: bytes => if form % 2 = 0 then quic bytes else leadingOnes bytes

/-- What `value` returns: the number, or 0 if there is none. -/
def value (bytes : List Nat) : Nat :=
  match read bytes with
  | some (value, _) => value
  | none => 0

/-- What `rest` returns: how many bytes are left behind the number, and one more, or 0 if there is no number. -/
def rest (bytes : List Nat) : Nat :=
  match read bytes with
  | some (_, rest) => rest.length + 1
  | none => 0

-- RFC 9000's examples, in A.1, and moq-transport's, in table 2.
example : quic [0xc2, 0x19, 0x7c, 0x5e, 0xff, 0x14, 0xe8, 0x8c] = some (151288809941952652, []) := by decide
example : quic [0x9d, 0x7f, 0x3e, 0x7d] = some (494878333, []) := by decide
example : quic [0x7b, 0xbd] = some (15293, []) := by decide
example : quic [0x25] = some (37, []) := by decide
example : quic [0x40, 0x25] = some (37, []) := by decide
example : leadingOnes [0x25] = some (37, []) := by decide
example : leadingOnes [0x80, 0x25] = some (37, []) := by decide
example : leadingOnes [0xbb, 0xbd] = some (15293, []) := by decide
example : leadingOnes [0xed, 0x7f, 0x3e, 0x7d] = some (226442877, []) := by decide
example : leadingOnes [0xfa, 0xa1, 0xa0, 0xe4, 0x03, 0xd8] = some (2893212287960, []) := by decide
example : leadingOnes [0xfc, 0x89, 0x98, 0xab, 0xc6, 0x6b, 0xc0] = some (151288809941952, []) := by decide
example : leadingOnes [0xfe, 0xfa, 0x31, 0x8f, 0xa8, 0xe3, 0xca, 0x11] = some (70423237261249041, []) := by decide
example : leadingOnes [0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff] = some (18446744073709551615, []) := by decide

end Spec
