import Wasm
import Spec
import Leaf

/-!
What is claimed of `packet.wasm`, whose bytes are `Wasm.bytes`. `Proof.lean` proves it, and `Planted.lean` proves that it is
wrong for the bytes that a broken `mir2rs` gives.
-/
open Wasm2Lean Leaf

namespace Packet

/-- What a caller has to promise. -/
structure Allowed (mem : Mem) (stack at_ count out : BitVec 32) : Prop where
  /-- The packet is in memory, and not at the null address. -/
  some_ : 0 < at_.toNat
  inside : at_.toNat + count.toNat ≤ mem.size
  /-- It ends before the last address of 32 bits, as every slice of Rust does. -/
  ends : at_.toNat + count.toNat < 2 ^ 32
  /-- There is room for 11 numbers. -/
  room : out.toNat + 88 ≤ mem.size
  small : out.toNat + 88 < 2 ^ 32
  /-- There are 128 bytes left on the stack, which is in memory and has neither the packet nor the numbers in those. -/
  deep : 128 ≤ stack.toNat
  stacked : stack.toNat ≤ mem.size
  apart : at_.toNat + count.toNat ≤ stack.toNat - 128 ∨ stack.toNat ≤ at_.toNat
  apartOut : out.toNat + 88 ≤ stack.toNat - 128 ∨ stack.toNat ≤ out.toNat

/-- The numbers that say what a header is: its kind, the bits of the first byte that its kind has, its version, where the two
connection IDs are, where the token is, the Length, and how many bytes were read. What a kind doesn't have is 0. -/
def numbers : Spec.Header → List Nat
  | .short spin => [4, if spin then 1 else 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
  | .long version dst src kind read =>
    let (kind, bits, token, length) : Nat × Nat × Spec.Span × Nat := match kind with
      | .initial token length => (0, 0, token, length)
      | .zeroRtt => (1, 0, ⟨0, 0⟩, 0)
      | .handshake length => (2, 0, ⟨0, 0⟩, length)
      | .retry => (3, 0, ⟨0, 0⟩, 0)
      | .versionNegotiation unused => (5, unused, ⟨0, 0⟩, 0)
      | .unknown => (6, 0, ⟨0, 0⟩, 0)
    [kind, bits, version, dst.start, dst.length, src.start, src.length, token.start, token.length, length, read]

/-- `header` returns 1 and leaves the header's numbers at `out`, or returns 0 if the packet has none. It doesn't trap, calls
nothing outside, puts the stack pointer back, and changes no memory but those 88 bytes and the 128 below the stack pointer.
Three units of fuel are enough, so it always ends. -/
def Reads : Prop :=
  ∀ {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ count greased out : BitVec 32),
    Allowed mem stack at_ count out →
    ∃ (result : BitVec 32) (after : Mem),
      call host (fuel + 3) Wasm.bytes "header" [.i32 at_, .i32 count, .i32 greased, .i32 out] ⟨mem, [.i32 stack], world⟩
        = some (.ok [.i32 result] ⟨after, [.i32 stack], world⟩)
      ∧ (match Spec.header (greased.toNat != 0) (input mem at_.toNat count.toNat) with
        | some header => result = 1#32 ∧ Holds after out.toNat (numbers header)
        | none => result = 0#32)
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a)) mem after

end Packet
