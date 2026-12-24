import Statement

/-! What the header's proof needs of bits, and of the definition on bytes in memory. -/

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Packet

/-! ### The first byte, by all 256 of them -/

theorem is_long (x : BitVec 8) : (BitVec.slt (I32.ext8s (BitVec.setWidth 32 x)) 0#32 = true) = (128 ≤ x.toNat) := by revert x; decide
theorem fixed_bit (x : BitVec 8) : (BitVec.setWidth 32 x &&& 64#32).toNat = x.toNat / 64 % 2 * 64 := by revert x; decide
theorem spin_bit (x : BitVec 8) :
    (I32.shrU (I32.ext8s (BitVec.setWidth 32 x) &&& 224#32) 5#32 &&& 1#32).toNat = x.toNat / 32 % 2 := by revert x; decide
theorem unused_bits (x : BitVec 8) : (I32.ext8s (BitVec.setWidth 32 x) &&& 127#32).toNat = x.toNat % 128 := by revert x; decide
theorem same_type (x : BitVec 8) : (I32.ext8s (BitVec.setWidth 32 x)).toNat / 16 % 4 = x.toNat / 16 % 4 := by revert x; decide

/-! ### The version, whose four bytes LLVM swaps -/

/-- The bytes of a word in the other order. -/
def swap (x : BitVec 32) : BitVec 32 :=
  I32.shrU ((x ^^^ I32.rotr x 16#32) &&& 4278255360#32) 8#32 ^^^ I32.rotr x 8#32

theorem swap_eq (x : BitVec 32) :
    I32.shrU ((x ^^^ I32.rotr x 16#32) &&& 4278255360#32) 8#32 ^^^ I32.rotr x 8#32 = swap x := rfl

theorem twice (a b : Bool) : (a != (b != a)) = b := by cases a <;> cases b <;> rfl

theorem swap_bytes (x : BitVec 32) : swap x
    = x.extractLsb' 0 8 ++ (x.extractLsb' 8 8 ++ (x.extractLsb' 16 8 ++ x.extractLsb' 24 8)) := by
  apply BitVec.eq_of_getLsbD_eq
  intro i less
  rw [BitVec.getLsbD_append (n := 8) (m := 24), BitVec.getLsbD_append (n := 8) (m := 16), BitVec.getLsbD_append (n := 8) (m := 8)]
  simp only [BitVec.getLsbD_extractLsb']
  have : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 ∨ i = 8 ∨ i = 9 ∨ i = 10 ∨ i = 11 ∨ i = 12 ∨ i = 13 ∨ i = 14
    ∨ i = 15 ∨ i = 16 ∨ i = 17 ∨ i = 18 ∨ i = 19 ∨ i = 20 ∨ i = 21 ∨ i = 22 ∨ i = 23 ∨ i = 24 ∨ i = 25 ∨ i = 26 ∨ i = 27 ∨ i = 28
    ∨ i = 29 ∨ i = 30 ∨ i = 31 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [swap, I32.shrU, I32.rotr, twice]

theorem swap_toNat (m : Mem) (a : Nat) : (swap (m.read32 a)).toNat = Spec.number (input m a 4) := by
  have b0 := (m.read8 a).isLt; have b1 := (m.read8 (a + 1)).isLt; have b2 := (m.read8 (a + 2)).isLt; have b3 := (m.read8 (a + 3)).isLt
  have join (n : Nat) (x : BitVec 8) (y : BitVec n) : (x ++ y).toNat = x.toNat * 2 ^ n + y.toNat := by
    rw [BitVec.toNat_append, ← Nat.shiftLeft_add_eq_or_of_lt y.isLt, Nat.shiftLeft_eq]
  rw [swap_bytes]
  simp only [join, BitVec.extractLsb'_toNat, Nat.shiftRight_eq_div_pow, read32_toNat]
  generalize whole : (m.read8 a).toNat + 256 * (m.read8 (a + 1)).toNat + 65536 * (m.read8 (a + 2)).toNat
    + 16777216 * (m.read8 (a + 3)).toNat = v
  have v0 : v / 2 ^ 0 % 2 ^ 8 = (m.read8 a).toNat := by omega
  have v1 : v / 2 ^ 8 % 2 ^ 8 = (m.read8 (a + 1)).toNat := by omega
  have v2 : v / 2 ^ 16 % 2 ^ 8 = (m.read8 (a + 2)).toNat := by omega
  have v3 : v / 2 ^ 24 % 2 ^ 8 = (m.read8 (a + 3)).toNat := by omega
  rw [v0, v1, v2, v3]
  simp only [Spec.number, input, List.range, List.range.loop, List.map, List.foldl, Nat.add_zero, Nat.reducePow]
  omega

/-! ### The definition, on memory -/

theorem header_input (mem : Mem) (a n : Nat) (greased : Bool) (h : 0 < n) : Spec.header greased (input mem a n)
    = if greased = false ∧ (mem.read8 a).toNat / 64 % 2 = 0 then none
      else if (mem.read8 a).toNat / 128 = 0 then some (.short ((mem.read8 a).toNat / 32 % 2 = 1))
      else Spec.long n (mem.read8 a).toNat (input mem (a + 1) (n - 1)) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ, Spec.header, length_input, Nat.add_sub_cancel]

theorem long_input (mem : Mem) (a n first : Nat) : Spec.long n first (input mem (a + 1) (n - 1))
    = if n < 5 then none else
      match Spec.connectionId n (input mem (a + 5) (n - 5)) with
      | none => none
      | some (dst, rest) =>
        match Spec.connectionId n rest with
        | none => none
        | some (src, rest) =>
          if Spec.number (input mem (a + 1) 4) = 0 then some (.long (Spec.number (input mem (a + 1) 4)) dst src (.versionNegotiation (first % 128)) (n - rest.length))
          else if Spec.number (input mem (a + 1) 4) ≠ 1 then some (.long (Spec.number (input mem (a + 1) 4)) dst src .unknown (n - rest.length))
          else
            match Spec.ofType n first rest with
            | none => none
            | some (kind, rest) => some (.long (Spec.number (input mem (a + 1) 4)) dst src kind (n - rest.length)) := by
  rw [Spec.long, length_input]
  by_cases few : n < 5
  · rw [ite_eq_left few, ite_eq_left (by omega)]
  · rw [ite_eq_right few, ite_eq_right (by omega), input_take _ _ _ _ (by omega), input_drop,
      show a + 1 + 4 = a + 5 by omega, show n - 1 - 4 = n - 5 by omega]
    rfl

theorem type_only (size first other : Nat) (rest : List Nat) (same : first / 16 % 4 = other / 16 % 4) :
    Spec.ofType size first rest = Spec.ofType size other rest := by
  rw [Spec.ofType, Spec.ofType, same]

end Packet
