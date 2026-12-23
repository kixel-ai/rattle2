import Wasm
import Spec
import Leaf

/-!
What is claimed of `varint.wasm`, whose bytes are `Wasm.bytes`. `Proof.lean` proves it, and `Planted.lean` proves that it is
wrong for the bytes that a broken `mir2rs` gives.
-/
open Wasm2Lean Leaf

namespace Varint

/-- What an export of a module gives, by its name in the file. -/
def call {σ : Type} (host : Host σ) (fuel : Nat) (file : List Nat) (name : String) (args : List Value)
    (store : Store σ) : Option (FRes σ) := do
  let module ← decode file
  let it ← module.exports.find? fun it => it.kind == 0 && it.name == name.toList.map Char.toNat
  return invoke host fuel module it.idx args store

/-- What a caller has to promise. -/
structure Allowed (mem : Mem) (stack at_ count : BitVec 32) : Prop where
  /-- The input is in memory. -/
  inside : at_.toNat + count.toNat ≤ mem.size
  /-- It ends before the last address of 32 bits, as every slice of Rust does. -/
  ends : at_.toNat + count.toNat < 2 ^ 32
  /-- There are 16 bytes left on the stack, -/
  room : 16 ≤ stack.toNat
  /-- which is in memory, -/
  stacked : stack.toNat ≤ mem.size
  /-- and has none of the input in those 16 bytes. -/
  apart : at_.toNat + count.toNat ≤ stack.toNat - 16 ∨ stack.toNat ≤ at_.toNat

/-- An export returns this number, without a trap. It calls nothing outside, puts the stack pointer back, and changes no
memory but the 16 bytes below that. Two units of fuel are enough, so it always ends. -/
def Returns (name : String) (number : List Nat → Nat) : Prop :=
  ∀ {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ count : BitVec 32),
    Allowed mem stack at_ count →
    ∃ (result : BitVec 64) (after : Mem),
      call host (fuel + 2) Wasm.bytes name [.i32 at_, .i32 count] ⟨mem, [.i32 stack], world⟩
        = some (.ok [.i64 result] ⟨after, [.i32 stack], world⟩)
      ∧ result.toNat = number (input mem at_.toNat count.toNat)
      ∧ Mem.EqOutside (stack.toNat - 16) stack.toNat mem after

end Varint
