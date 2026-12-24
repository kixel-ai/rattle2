import Reader

/-! How `header` writes down the numbers of a header: the end of `f0` of the module. -/

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Packet

/-- Eleven numbers at `out`, from the parts that the code has at the end. `tag` says what kind the code has. -/
def Written (after : Mem) (out tag unused version dst at_ count token tokens length read : Nat) : Prop :=
  Holds after out (
    if tag = 0 then [0, 0, version, 6, dst, at_, count, token, tokens, length, read]
    else if tag = 1 then [1, 0, version, 6, dst, at_, count, 0, 0, 0, read]
    else if tag = 2 then [2, 0, version, 6, dst, at_, count, 0, 0, length, read]
    else if tag = 3 then [3, 0, version, 6, dst, at_, count, 0, 0, 0, read]
    else if tag = 4 then [5, unused, version, 6, dst, at_, count, 0, 0, 0, read]
    else [6, 0, version, 6, dst, at_, count, 0, 0, 0, read])

theorem lowest (x : BitVec 32) : (x &&& 255#32).toNat = x.toNat % 256 := by
  rw [BitVec.toNat_and, show (255#32).toNat = 2 ^ 8 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]
theorem lowest64 (x : BitVec 64) : (x &&& 255#64).toNat = x.toNat % 256 := by
  rw [BitVec.toNat_and, show (255#64).toNat = 2 ^ 8 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]

/-- That the numbers in memory are these. -/
macro "holds" : tactic => `(tactic| (
  simp -implicitDefEqProofs only [Holds, Nat.add_assoc, Nat.reduceAdd]
  (try looked)
  simp -implicitDefEqProofs only [lowest64, BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod, true_and, and_true]
  repeat' with_reducible apply And.intro
  all_goals place))

set_option maxHeartbeats 2000000 in
theorem finish {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g l0 l1 l2 out f l5 l6 l7 l8 l9 l10 : BitVec 32)
    (l11 l12 l13 l14 l15 l16 l17 l18 : BitVec 64) (m : Nat) (left : (mem.read32 (f.toNat + 12)).toNat = m) (less : m ≤ l1.toNat)
    (frame : f.toNat + 16 ≤ mem.size) (room : out.toNat + 88 ≤ mem.size) (tag : l10.toNat < 6) (unused : l10.toNat ≠ 4 ∨ l7.toNat < 256) :
    Runs (Wasm.f0.n12 host fuel mem world g l0 l1 l2 out f l5 l6 l7 l8 l9 l10 l11 l12 l13 l14 l15 l16 l17 l18) (f + 112#32) world
      fun values after => values = [.i32 1#32] ∧ Mem.EqOn (fun x => x < out.toNat ∨ out.toNat + 88 ≤ x) mem after
        ∧ Written after out.toNat l10.toNat l7.toNat l6.toNat l5.toNat l0.toNat l8.toNat l11.toNat l12.toNat l13.toNat (l1.toNat - m) := by
  rw [Wasm.f0.n12.eq]
  simp -implicitDefEqProofs only [Wasm.f0.n14.eq, Wasm.f0.n15.eq, Wasm.f0.n16.eq, Wasm.f0.n17.eq, Wasm.f0.n18.eq, Wasm.f0.n19.eq,
    Wasm.f0.n13.eq, Wasm.f0.n9.eq, Wasm.f0.n4.eq]
  numbers
  simp -implicitDefEqProofs only [lowest]
  repeat' step
  all_goals
    refine Runs.ok ⟨rfl, by kept, ?_⟩
    rw [Written]
    repeat first | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
    holds

end Packet
