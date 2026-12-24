import Varints

/-!
What a QUIC packet's header says, and where its parts are, from RFC 8999 and RFC 9000. Nothing here knows of WebAssembly,
`wasm2lean`, Rattle or the code.

In two places it refuses more than they do, as `kuic` does:

- A connection ID of more than 20 bytes in any version. Only version 1 has that limit, and RFC 8999 allows 255.
- A fixed bit of 0 in any version, unless it is `greased`. A client has to ignore that bit in a Version Negotiation.
-/
namespace Spec

/-- Which bytes of the packet a part is. -/
structure Span where
  start : Nat
  length : Nat
  deriving DecidableEq

/-- RFC 9000, table 5, and the two kinds of long header that aren't of version 1. -/
inductive Kind where
  /-- `length` counts the packet number and all after it. -/
  | initial (token : Span) (length : Nat)
  /-- Read whole. -/
  | zeroRtt
  | handshake (length : Nat)
  | retry
  /-- With the 7 bits of the first byte that mean nothing. -/
  | versionNegotiation (unused : Nat)
  /-- Of another version, of which only what RFC 8999 says is known. -/
  | unknown
  deriving DecidableEq

inductive Header where
  /-- What comes next is the connection ID, whose length only the receiver knows. -/
  | short (spin : Bool)
  /-- `read` bytes are before the packet number, or before what isn't known. -/
  | long (version : Nat) (dst src : Span) (kind : Kind) (read : Nat)
  deriving DecidableEq

/-- RFC 9000, section 17.2: a byte says how many bytes a connection ID has, which is at most 20 in version 1, and here in all.
Gives where the ID is in a packet of `size` bytes, and what is behind it. -/
def connectionId (size : Nat) : List Nat → Option (Span × List Nat)
  | [] => none
  | length :: rest =>
    if 20 < length ∨ rest.length < length then none else some (⟨size - rest.length, length⟩, rest.drop length)

/-- What is after the connection IDs in version 1: sections 17.2.2 to 17.2.5. The type is in the two bits of 0x30. -/
def ofType (size first : Nat) (rest : List Nat) : Option (Kind × List Nat) :=
  if first / 16 % 4 = 0 then
    match quic rest with
    | none => none
    | some (token, rest) =>
      if rest.length < token then none else
      match quic (rest.drop token) with
      | none => none
      | some (length, behind) => some (.initial ⟨size - rest.length, token⟩ length, behind)
  else if first / 16 % 4 = 1 then
    match quic rest with
    | none => none
    | some (length, rest) => if rest.length < length then none else some (.zeroRtt, rest.drop length)
  else if first / 16 % 4 = 2 then
    match quic rest with
    | none => none
    | some (length, rest) => some (.handshake length, rest)
  else some (.retry, rest)

/-- A long header, after its first byte. Version 0 is a Version Negotiation: section 17.2.1. -/
def long (size first : Nat) (rest : List Nat) : Option Header :=
  if rest.length < 4 then none else
  let version := number (rest.take 4)
  match connectionId size (rest.drop 4) with
  | none => none
  | some (dst, rest) =>
    match connectionId size rest with
    | none => none
    | some (src, rest) =>
      if version = 0 then some (.long version dst src (.versionNegotiation (first % 128)) (size - rest.length))
      else if version ≠ 1 then some (.long version dst src .unknown (size - rest.length))
      else
        match ofType size first rest with
        | none => none
        | some (kind, rest) => some (.long version dst src kind (size - rest.length))

/-- The header at the start of a datagram, or nothing if it ends early or is refused. The bit 0x80 says that it is long, 0x40 is
the fixed bit, and 0x20 is a short header's spin bit: sections 17.2 and 17.3.1. The fixed bit may only be 0 where it is
`greased`: RFC 9287. The Length isn't held against the bytes that are left, but for 0-RTT, which is read whole. -/
def header (greased : Bool) : List Nat → Option Header
  | [] => none
  | first :: rest =>
    if greased = false ∧ first / 64 % 2 = 0 then none
    else if first / 128 = 0 then some (.short (first / 32 % 2 = 1))
    else long (rest.length + 1) first rest

-- RFC 9001's examples, in A.2 to A.5, with what is after the Length left out.
example : header false [0xc3, 0, 0, 0, 1, 8, 0x83, 0x94, 0xc8, 0xf0, 0x3e, 0x51, 0x57, 0x08, 0, 0, 0x44, 0x9e]
    = some (.long 1 ⟨6, 8⟩ ⟨15, 0⟩ (.initial ⟨16, 0⟩ 1182) 18) := by decide
example : header false [0xc1, 0, 0, 0, 1, 0, 8, 0xf0, 0x67, 0xa5, 0x50, 0x2a, 0x42, 0x62, 0xb5, 0, 0x40, 0x75]
    = some (.long 1 ⟨6, 0⟩ ⟨7, 8⟩ (.initial ⟨16, 0⟩ 117) 18) := by decide
example : header false [0xff, 0, 0, 0, 1, 0, 8, 0xf0, 0x67, 0xa5, 0x50, 0x2a, 0x42, 0x62, 0xb5, 0x74, 0x6f, 0x6b, 0x65, 0x6e]
    = some (.long 1 ⟨6, 0⟩ ⟨7, 8⟩ .retry 15) := by decide
example : header false [0x4c, 0xfe, 0x41, 0x89] = some (.short false) := by decide

end Spec
