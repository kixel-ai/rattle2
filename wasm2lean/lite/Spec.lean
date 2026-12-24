import Varints

/-!
What starts a group's stream and a datagram in moq-lite, from its drafts alone. Nothing here knows of WebAssembly, `wasm2lean`,
Rattle or the code. A version is the number of its draft, from 1 to 7.
-/
namespace Spec

/-- Up to moq-lite-06 a varint is QUIC's, and since moq-lite-07 it is moq-transport's. -/
def varint (version : Nat) : List Nat → Option (Nat × List Nat) := if version ≤ 6 then quic else leadingOnes

/-- One varint after another. -/
def varints (version : Nat) : Nat → List Nat → Option (List Nat × List Nat)
  | 0, bytes => some ([], bytes)
  | count + 1, bytes =>
    match varint version bytes with
    | none => none
    | some (value, rest) =>
      match varints version count rest with
      | none => none
      | some (values, rest) => some (value :: values, rest)

structure Group where
  subscribe : Nat
  /-- The group's sequence, which since moq-lite-07 is when it starts. -/
  key : Nat
  /-- The first frame on the stream: 0 before moq-lite-06, which has no field for it. -/
  frameStart : Nat
  deriving DecidableEq

/-- GROUP: Subscribe ID, Group Sequence or Group Start, and since moq-lite-06 Frame Start. Gives what is behind it too. -/
def group (version : Nat) (bytes : List Nat) : Option (Group × List Nat) :=
  if version < 1 ∨ 7 < version then none
  else if version < 6 then
    match varints version 2 bytes with
    | some ([subscribe, key], rest) => some (⟨subscribe, key, 0⟩, rest)
    | _ => none
  else
    match varints version 3 bytes with
    | some ([subscribe, key, frameStart], rest) => some (⟨subscribe, key, frameStart⟩, rest)
    | _ => none

structure Datagram where
  subscribe : Nat
  /-- Since moq-lite-07 a datagram has none. -/
  sequence : Option Nat
  timestamp : Nat
  deriving DecidableEq

/-- A datagram, which came with moq-lite-05: Subscribe ID, Group Sequence and Timestamp. In moq-lite-07 a Type came before
these, which has to be 0, and the sequence went. Gives the payload too. -/
def datagram (version : Nat) (bytes : List Nat) : Option (Datagram × List Nat) :=
  if version < 5 ∨ 7 < version then none
  else if version < 7 then
    match varints version 3 bytes with
    | some ([subscribe, sequence, timestamp], payload) => some (⟨subscribe, some sequence, timestamp⟩, payload)
    | _ => none
  else
    match varints version 3 bytes with
    | some ([type, subscribe, timestamp], payload) => if type = 0 then some (⟨subscribe, none, timestamp⟩, payload) else none
    | _ => none

example : group 3 [0x07, 0x40, 0x25] = some (⟨7, 37, 0⟩, []) := by decide
example : group 6 [0x07, 0x40, 0x25, 0x01, 0xff] = some (⟨7, 37, 1⟩, [0xff]) := by decide
example : group 7 [0x07, 0x80, 0x25, 0x01] = some (⟨7, 37, 1⟩, []) := by decide
example : datagram 5 [1, 2, 3, 4] = some (⟨1, some 2, 3⟩, [4]) := by decide
example : datagram 7 [0, 2, 3, 4] = some (⟨2, none, 3⟩, [4]) := by decide
example : datagram 7 [1, 2, 3, 4] = none := by decide

end Spec
