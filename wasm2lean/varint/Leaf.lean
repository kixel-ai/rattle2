import Wasm2Lean

/-!
What any proof about a compiled leaf function needs: conditions and shifts of bytes, as facts about numbers that `omega`
takes, and the bytes of a slice as a list. Nothing here knows of varints or of a module.
-/
open Wasm2Lean
set_option linter.unusedSimpArgs false

namespace Leaf

/-- The bytes that a caller put in memory. -/
def input (mem : Mem) (at_ count : Nat) : List Nat := (List.range count).map fun i => (mem.read8 (at_ + i)).toNat

theorem some_optK {α β : Type} (x : β) (f : β → α) (d : α) : optK (some x) f d = f x := rfl

/-! ### Conditions, as facts about numbers -/

theorem unless_zero {α : Type} (c : Bool) (a b : α) :
    (bif I32.isZero (I32.ofBool c) then a else b) = if c = true then b else a := by
  cases c <;> simp [I32.isZero_eq, I32.ofBool]

theorem if_zero {α : Type} (x : BitVec 32) (a b : α) :
    (bif I32.isZero x then a else b) = if x.toNat = 0 then a else b := by
  rw [I32.isZero_eq]
  by_cases h : x = 0#32
  · simp [h]
  · have : x.toNat ≠ 0 := fun it => h (BitVec.eq_of_toNat_eq (by simpa using it))
    simp [h, this]

theorem eq_iff {n : Nat} (x y : BitVec n) : ((x == y) = true) = (x.toNat = y.toNat) := by
  simp [BitVec.toNat_eq]

theorem ult_iff {n : Nat} (x y : BitVec n) : (x.ult y = true) = (x.toNat < y.toNat) := by simp [BitVec.ult]

theorem ule_iff {n : Nat} (x y : BitVec n) : (x.ule y = true) = (x.toNat ≤ y.toNat) := by simp [BitVec.ule]

/-! LLVM compares the first byte with its sign, so these go through all 256 of them. -/

theorem sign (x : BitVec 8) : (x.toNat < 128 ∧ (BitVec.signExtend 32 x).toNat = x.toNat)
    ∨ (128 ≤ x.toNat ∧ (BitVec.signExtend 32 x).toNat = x.toNat + 4294967040) := by
  revert x; decide

theorem positive (x : BitVec 8) : (BitVec.slt 4294967295#32 (BitVec.signExtend 32 x) = true) = (x.toNat < 128) := by
  revert x; decide

theorem positive' (x : BitVec 8) :
    (BitVec.slt 4294967295#32 (I32.ext8s (BitVec.setWidth 32 x)) = true) = (x.toNat < 128) := by
  revert x; decide

theorem seven (x : BitVec 8) :
    (BitVec.signExtend 32 x &&& 4294967294#32).toNat = 4294967292 ↔ 252 ≤ x.toNat ∧ x.toNat < 254 := by
  revert x; decide

theorem differs {n : Nat} (x y : BitVec n) : ((x != y) = true) = (x.toNat ≠ y.toNat) := by simp [BitVec.toNat_eq]

/-! ### Shifted bytes, as sums -/

/-- A word is this number, and only bits of the mask are set. -/
structure Sum (x mask : BitVec 64) (number : Nat) : Prop where
  bits : ∀ i : Nat, x.getLsbD i = true → mask.getLsbD i = true
  toNat : x.toNat = number

theorem Sum.le {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) : n ≤ mask.toNat := by
  have : x &&& mask = x := BitVec.eq_of_getLsbD_eq fun i _ => by
    have := h.bits i
    simp only [BitVec.getLsbD_and]
    revert this
    cases x.getLsbD i <;> cases mask.getLsbD i <;> simp
  rw [← h.toNat, ← this, BitVec.toNat_and]
  exact Nat.and_le_right

theorem Sum.byte (x : BitVec 8) : Sum (BitVec.setWidth 64 x) 255#64 x.toNat := by
  refine ⟨fun i h => ?_, by have := x.isLt; rw [BitVec.toNat_setWidth]; omega⟩
  have : i < 8 := by
    by_cases it : i < 8
    · exact it
    · simp [BitVec.getLsbD_of_ge x i (by omega)] at h
  clear h; revert i; decide

/-- The lowest `k` bits. -/
theorem Sum.low (x : BitVec 64) (k : Nat) (h : k < 64) :
    Sum (x &&& BitVec.ofNat 64 (2 ^ k - 1)) (BitVec.ofNat 64 (2 ^ k - 1)) (x.toNat % 2 ^ k) := by
  refine ⟨fun i it => by simp only [BitVec.getLsbD_and, Bool.and_eq_true] at it; exact it.2, ?_⟩
  have : 2 ^ k < 2 ^ 64 := Nat.pow_lt_pow_right (by decide) h
  rw [BitVec.toNat_and, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega), Nat.and_two_pow_sub_one_eq_mod]

theorem Sum.shl {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) (k : BitVec 64) (small : k.toNat < 64)
    (fits : mask.toNat * 2 ^ k.toNat < 2 ^ 64) : Sum (I64.shl x k) (I64.shl mask k) (n * 2 ^ k.toNat) := by
  have amount : (k &&& 63#64).toNat = k.toNat := by
    rw [BitVec.toNat_and, BitVec.toNat_ofNat, show 63 % 2 ^ 64 = 2 ^ 6 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod,
      Nat.mod_eq_of_lt small]
  refine ⟨fun i => ?_, ?_⟩
  · have := h.bits (i - k.toNat)
    simp only [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.getLsbD_shiftLeft, Bool.and_eq_true]
    exact fun it => ⟨it.1, this it.2⟩
  · rw [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.toNat_shiftLeft, Nat.shiftLeft_eq, h.toNat]
    exact Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt (Nat.mul_le_mul_right _ h.le) fits)

theorem Sum.or {x y m n : BitVec 64} {a b : Nat} (h : Sum x m a) (i : Sum y n b) (apart : m &&& n = 0#64)
    (fits : m.toNat + n.toNat < 2 ^ 64) : Sum (x ||| y) (m ||| n) (a + b) := by
  refine ⟨fun k => ?_, ?_⟩
  · simp only [BitVec.getLsbD_or, Bool.or_eq_true]
    exact fun it => it.imp (h.bits k) (i.bits k)
  · have : x ||| y = x + y := by
      refine (BitVec.add_eq_or_of_and_eq_zero x y (BitVec.eq_of_getLsbD_eq fun k _ => ?_)).symm
      have both := congrArg (·.getLsbD k) apart
      have a := h.bits k; have b := i.bits k
      simp only [BitVec.getLsbD_and, BitVec.getLsbD_zero] at both ⊢
      revert a b both
      cases x.getLsbD k <;> cases y.getLsbD k <;> cases m.getLsbD k <;> cases n.getLsbD k <;> simp
    have := h.le; have := i.le
    rw [‹x ||| y = _›, BitVec.toNat_add, h.toNat, i.toNat]
    omega

/-- Finds the number that bytes make, when they are shifted next to each other. -/
macro "sum" : tactic => `(tactic| repeat first
  | with_reducible exact Sum.byte _
  | with_reducible exact Sum.low _ 8 (by decide)
  | with_reducible exact Sum.low _ 7 (by decide)
  | with_reducible exact Sum.low _ 6 (by decide)
  | with_reducible apply Sum.or
  | with_reducible apply Sum.shl
  | decide)

/-! ### The definition, on memory -/

theorem length_input (mem : Mem) (a n : Nat) : (input mem a n).length = n := by simp [input]

theorem input_succ (mem : Mem) (a n : Nat) :
    input mem a (n + 1) = (mem.read8 a).toNat :: input mem (a + 1) n := by
  simp only [input, List.range_succ_eq_map, List.map_cons, List.map_map, Nat.add_zero]
  congr 1
  apply List.map_congr_left
  intro i _
  simp only [Function.comp, Nat.succ_eq_add_one, show a + (i + 1) = a + 1 + i by omega]

/-- The bytes behind the first, by their places from it. -/
theorem input_behind (mem : Mem) (a n : Nat) :
    input mem (a + 1) n = (List.range n).map fun i => (mem.read8 (a + (i + 1))).toNat := by
  simp only [input, show ∀ i, a + 1 + i = a + (i + 1) by omega]

theorem input_drop (mem : Mem) (a n k : Nat) : (input mem a n).drop k = input mem (a + k) (n - k) := by
  induction k generalizing a n with
  | zero => rfl
  | succ k ih =>
    cases n with
    | zero => simp [input]
    | succ n => rw [input_succ, List.drop_succ_cons, ih, show a + 1 + k = a + (k + 1) by omega,
        show n + 1 - (k + 1) = n - k by omega]

theorem input_take (mem : Mem) (a n k : Nat) (h : k ≤ n) : (input mem a n).take k = input mem a k := by
  simp [input, ← List.map_take, List.take_range, Nat.min_eq_left h]

theorem add_toNat (x : BitVec 32) (k : Nat) (h : x.toNat + k < 2 ^ 32) :
    (x + BitVec.ofNat 32 k).toNat = x.toNat + k := by
  rw [BitVec.toNat_add, BitVec.toNat_ofNat]; omega

/-! ### Calls -/

theorem returned {σ α : Type} (mem : Mem) (g : BitVec 32) (world : World σ)
    (ok : Unit → Mem → BitVec 32 × Unit → World σ → α) (trap : Store σ → α) (exit : BitVec 32 → Store σ → α)
    (fuel invalid unsupported : α) :
    callRetK [] [.i32] (.ok [] ⟨mem, [.i32 g], world⟩) ok trap exit fuel invalid unsupported = ok () mem (g, ()) world :=
  rfl

end Leaf
