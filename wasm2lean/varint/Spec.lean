import Varints

/-!
What the exports of `varint.wasm` give, by the standards' definition of a varint. Nothing here knows of WebAssembly,
`wasm2lean`, Rattle or the code.
-/
namespace Spec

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

end Spec
