import Leaf

/-!
The definition of a varint on bytes in memory, for every leaf that reads one.
-/
open Wasm2Lean Leaf

namespace Leaf

theorem ones_cases (x : BitVec 8) : (Spec.ones x.toNat = 0 ∧ x.toNat < 128)
    ∨ (Spec.ones x.toNat = 1 ∧ 128 ≤ x.toNat ∧ x.toNat < 192) ∨ (Spec.ones x.toNat = 2 ∧ 192 ≤ x.toNat ∧ x.toNat < 224)
    ∨ (Spec.ones x.toNat = 3 ∧ 224 ≤ x.toNat ∧ x.toNat < 240) ∨ (Spec.ones x.toNat = 4 ∧ 240 ≤ x.toNat ∧ x.toNat < 248)
    ∨ (Spec.ones x.toNat = 5 ∧ 248 ≤ x.toNat ∧ x.toNat < 252) ∨ (Spec.ones x.toNat = 6 ∧ 252 ≤ x.toNat ∧ x.toNat < 254)
    ∨ (Spec.ones x.toNat = 7 ∧ x.toNat = 254) ∨ (Spec.ones x.toNat = 8 ∧ x.toNat = 255) := by
  revert x; decide

theorem take_input (mem : Mem) (a n more bits first : Nat) :
    Spec.take more bits first (input mem a n) = if n < more then none
      else some (Spec.number (first % 2 ^ bits :: input mem a more), input mem (a + more) (n - more)) := by
  unfold Spec.take
  rw [length_input]
  split
  · rfl
  · rw [input_take _ _ _ _ (by omega), input_drop]

theorem quic_input (mem : Mem) (a n : Nat) (h : 0 < n) :
    Spec.quic (input mem a n) = Spec.take (2 ^ ((mem.read8 a).toNat / 64) - 1) 6 (mem.read8 a).toNat
      (input mem (a + 1) (n - 1)) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ]; rfl

theorem leadingOnes_input (mem : Mem) (a n : Nat) (h : 0 < n) :
    Spec.leadingOnes (input mem a n) = Spec.take (Spec.ones (mem.read8 a).toNat) (7 - Spec.ones (mem.read8 a).toNat)
      (mem.read8 a).toNat (input mem (a + 1) (n - 1)) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ]; rfl

/-- A varint of QUIC whose first byte asks for `more` of them. -/
theorem quic_more (mem : Mem) (a n k more : Nat) (kind : (mem.read8 a).toNat / 64 = k) (size : 2 ^ k - 1 = more) (some_ : 0 < n) :
    Spec.quic (input mem a n) = if n - 1 < more then none
      else some (Spec.number ((mem.read8 a).toNat % 2 ^ 6 :: input mem (a + 1) more), input mem (a + 1 + more) (n - 1 - more)) := by
  rw [quic_input _ _ _ some_, kind, size, take_input]

/-- One of moq-transport whose first byte starts with `k` ones. -/
theorem ones_more (mem : Mem) (a n k bits : Nat) (is : Spec.ones (mem.read8 a).toNat = k) (size : 7 - k = bits) (some_ : 0 < n) :
    Spec.leadingOnes (input mem a n) = if n - 1 < k then none
      else some (Spec.number ((mem.read8 a).toNat % 2 ^ bits :: input mem (a + 1) k), input mem (a + 1 + k) (n - 1 - k)) := by
  rw [leadingOnes_input _ _ _ some_, is, size, take_input]

theorem ones_nothing (mem : Mem) (a : Nat) : Spec.leadingOnes (input mem a 0) = none := rfl

theorem quic_nothing (mem : Mem) (a : Nat) : Spec.quic (input mem a 0) = none := rfl

end Leaf
