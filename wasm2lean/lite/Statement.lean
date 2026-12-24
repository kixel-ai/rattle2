import Wasm
import Spec
import Leaf

/-!
What is claimed of `lite.wasm`, whose bytes are `Wasm.bytes`. `Proof.lean` proves it, and `Planted.lean` proves that it is
wrong for the bytes that a broken `mir2rs` gives.
-/
open Wasm2Lean Leaf

namespace Lite

/-- What a caller has to promise, who has room for `numbers` of them. -/
structure Allowed (numbers : Nat) (mem : Mem) (stack at_ count out : BitVec 32) : Prop where
  /-- The input is in memory, and not at the null address. -/
  some_ : 0 < at_.toNat
  inside : at_.toNat + count.toNat ≤ mem.size
  /-- It ends before the last address of 32 bits, as every slice of Rust does. -/
  ends : at_.toNat + count.toNat < 2 ^ 32
  room : out.toNat + 8 * numbers ≤ mem.size
  small : out.toNat + 8 * numbers < 2 ^ 32
  /-- There are 48 bytes left on the stack, which is in memory and has neither the input nor the numbers in those. -/
  deep : 48 ≤ stack.toNat
  stacked : stack.toNat ≤ mem.size
  apart : at_.toNat + count.toNat ≤ stack.toNat - 48 ∨ stack.toNat ≤ at_.toNat
  apartOut : out.toNat + 8 * numbers ≤ stack.toNat - 48 ∨ stack.toNat ≤ out.toNat

/-- The Subscribe ID, the sequence or start, Frame Start, and how many bytes the header has. -/
def groupNumbers (count : Nat) : Spec.Group × List Nat → List Nat
  | (it, rest) => [it.subscribe, it.key, it.frameStart, count - rest.length]

/-- The Subscribe ID, whether there is a sequence, that, the Timestamp, and how many bytes come before the payload. -/
def datagramNumbers (count : Nat) : Spec.Datagram × List Nat → List Nat
  | (it, payload) => [it.subscribe, if it.sequence = none then 0 else 1, it.sequence.getD 0, it.timestamp, count - payload.length]

/-- An export returns 1 and leaves these numbers at `out`, or returns 0 if there is no such header. It doesn't trap, calls nothing
outside, puts the stack pointer back, and changes no memory but the numbers and the 48 bytes below the stack pointer. Two units
of fuel are enough, so it always ends. -/
def Reads (name : String) (count : Nat) (numbers : Nat → List Nat → Option (List Nat)) : Prop :=
  ∀ {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack version at_ length out : BitVec 32),
    Allowed count mem stack at_ length out →
    ∃ (result : BitVec 32) (after : Mem),
      call host (fuel + 2) Wasm.bytes name [.i32 version, .i32 at_, .i32 length, .i32 out] ⟨mem, [.i32 stack], world⟩
        = some (.ok [.i32 result] ⟨after, [.i32 stack], world⟩)
      ∧ (match numbers version.toNat (input mem at_.toNat length.toNat) with
        | some them => result = 1#32 ∧ Holds after out.toNat them
        | none => result = 0#32)
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * count ≤ a)) mem after

/-- What is claimed of `group`, for every version. -/
def GroupReads : Prop := Reads "group" 4 fun version bytes => (Spec.group version bytes).map (groupNumbers bytes.length)

/-- What is claimed of `datagram`, for every version. -/
def DatagramReads : Prop := Reads "datagram" 5 fun version bytes => (Spec.datagram version bytes).map (datagramNumbers bytes.length)

end Lite
