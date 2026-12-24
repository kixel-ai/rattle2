import Statement
import VarintInput

/-! How both proofs read a varint of either form: `f1` of the module. -/

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Lite

/-- A reader at `r` has the `n` bytes at `a` left, of `size` in all. An odd `flag` has it read moq-transport's varints. -/
structure At (mem : Mem) (r size flag a n : Nat) : Prop where
  start : (mem.read32 r).toNat = a
  left : (mem.read32 (r + 4)).toNat = n
  flagged : (mem.read8 (r + 8)).toNat = flag
  whole : (mem.read32 (r + 12)).toNat = size

/-- The form that a reader has. -/
def form (flag : Nat) : List Nat → Option (Nat × List Nat) := if flag = 0 then Spec.quic else Spec.leadingOnes

/-- What reading a varint leaves: a tag, which is all ones if there was one, the number, and the reader behind it. -/
def Got (mem after : Mem) (out r size flag a n : Nat) : Option (Nat × List Nat) → Prop
  | none => (after.read32 out).toNat ≠ 4294967295
  | some (value, rest) => (after.read32 out).toNat = 4294967295 ∧ (after.read64 (out + 8)).toNat = value
    ∧ ∃ k ≤ n, rest = input mem (a + k) (n - k) ∧ At after r size flag (a + k) (n - k)

theorem Got.of {P : Nat → Prop} {mem stored after : Mem} {out r size flag a n : Nat} (same : Mem.EqOn P mem stored)
    (there : ∀ i, i < n → P (a + i)) (h : Got stored after out r size flag a n (form flag (input stored a n))) :
    Got mem after out r size flag a n (form flag (input mem a n)) := by
  rw [input_kept same a n there] at h
  revert h; cases form flag (input mem a n) with
  | none => exact id
  | some read =>
    obtain ⟨number, rest⟩ := read
    rintro ⟨tag, value, k, le, rfl, at_⟩
    exact ⟨tag, value, k, le, input_kept same _ _ fun i less => by rw [Nat.add_assoc]; exact there _ (by omega), at_⟩

theorem Got.nothing {mem after : Mem} {out r size flag a n : Nat} {read : Option (Nat × List Nat)} (tag : after.read32 out = 0#32)
    (is : read = none) : Got mem after out r size flag a n read := by
  rw [is]; show _ ≠ _; rw [tag]; decide

theorem Got.found {mem after : Mem} {out r size flag a n : Nat} {read : Option (Nat × List Nat)} (more bits : Nat)
    (is : read = if n - 1 < more then none
      else some (Spec.number ((mem.read8 a).toNat % 2 ^ bits :: input mem (a + 1) more), input mem (a + 1 + more) (n - 1 - more)))
    (enough : more < n) (tag : after.read32 out = 4294967295#32)
    (value : (after.read64 (out + 8)).toNat = Spec.number ((mem.read8 a).toNat % 2 ^ bits :: input mem (a + 1) more))
    (left : At after r size flag (a + (1 + more)) (n - (1 + more))) : Got mem after out r size flag a n read := by
  rw [is, ite_eq_right (by omega)]
  refine ⟨by rw [tag]; decide, value, 1 + more, by omega, ?_, left⟩
  rw [Nat.add_assoc, Nat.sub_sub]

theorem few_ones {mem : Mem} {a n k : Nat} (is : Spec.ones (mem.read8 a).toNat = k) (few : n = 0 ∨ n - 1 < k) :
    Spec.leadingOnes (input mem a n) = none := by
  by_cases empty : n = 0
  · rw [empty, ones_nothing]
  · rw [ones_more _ _ _ _ _ is rfl (by omega), ite_eq_left (by omega)]

theorem few_quic {mem : Mem} {a n k : Nat} (is : (mem.read8 a).toNat / 64 = k) (few : n = 0 ∨ n - 1 < 2 ^ k - 1) :
    Spec.quic (input mem a n) = none := by
  by_cases empty : n = 0
  · rw [empty, quic_nothing]
  · rw [quic_more _ _ _ _ _ is rfl (by omega), ite_eq_left (by omega)]

set_option maxHeartbeats 4000000 in
theorem varint {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g out r : BitVec 32) (size flag a n : Nat)
    (at_ : At mem r.toNat size flag a n) (flags : flag < 2) (some_ : 0 < a) (inside : a + n ≤ mem.size) (ends : a + n < 2 ^ 32)
    (whole : n ≤ size) (reader : r.toNat + 20 ≤ mem.size) (room : out.toNat + 16 ≤ mem.size) (small : r.toNat + 20 < 2 ^ 32)
    (apart : out.toNat + 16 ≤ r.toNat ∨ r.toNat + 20 ≤ out.toNat) (apartR : a + n ≤ r.toNat ∨ r.toNat + 20 ≤ a)
    (apartO : a + n ≤ out.toNat ∨ out.toNat + 16 ≤ a) :
    Runs (Wasm.f1 host (fuel + 1) mem world g out r) g world fun values after => values = []
      ∧ Mem.EqOn (fun x => (x < out.toNat ∨ out.toNat + 16 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 20 ≤ x)) mem after
      ∧ Got mem after out.toNat r.toNat size flag a n (form flag (input mem a n)) := by
  obtain ⟨start, left, flagged, sized⟩ := at_
  have odd (x : BitVec 8) : (BitVec.setWidth 32 x &&& 1#32).toNat = x.toNat % 2 := by revert x; decide
  rw [Wasm.f1.eq_succ, Wasm.f1.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f1.n1.eq, Wasm.f1.n2.eq, Wasm.f1.n3.eq, Wasm.f1.n4.eq, Wasm.f1.n5.eq,
    Wasm.f1.n6.eq, Wasm.f1.n7.eq, Wasm.f1.n8.eq, Wasm.f1.n9.eq, Wasm.f1.n10.eq, Wasm.f1.n11.eq, Wasm.f1.n12.eq, Wasm.f1.n13.eq,
    Wasm.f1.n14.eq, Wasm.f1.n15.eq, Wasm.f1.n16.eq, Wasm.f1.n17.eq, Wasm.f1.n18.eq, Wasm.f1.n19.eq, Wasm.f1.n20.eq, Wasm.f1.n21.eq,
    Wasm.f1.n22.eq, Wasm.f1.n23.eq, Wasm.f1.n24.eq, Wasm.f1.n25.eq, Wasm.f1.n26.eq, Wasm.f1.n27.eq, Wasm.f1.n28.eq, Wasm.f1.n29.eq,
    Wasm.f1.n30.eq, Wasm.f1.n31.eq, Wasm.f1.n32.eq, Wasm.f1.n33.eq, Wasm.f1.n34.eq]
  numbers
  simp -implicitDefEqProofs only [odd]
  have byte := (mem.read8 a).isLt
  have signed := sign (mem.read8 a)
  have up4 : (r + 4#32).toNat = r.toNat + 4 := by place
  have up8 : (r + 8#32).toNat = r.toNat + 8 := by place
  have up12 : (r + 12#32).toNat = r.toNat + 12 := by place
  have up16 : (r + 16#32).toNat = r.toNat + 16 := by place
  simp -implicitDefEqProofs only [up4, up8, up12, up16]
  repeat' step
  all_goals
    refine Runs.ok ⟨rfl, by kept, ?_⟩
    subst start
    first
      | (refine Got.nothing (by looked) ?_
         rw [form]
         first
          | (rw [ite_eq_left (by omega)]
             have kind : (mem.read8 (mem.read32 r.toNat).toNat).toNat / 64 = 0 ∨ (mem.read8 (mem.read32 r.toNat).toNat).toNat / 64 = 1
               ∨ (mem.read8 (mem.read32 r.toNat).toNat).toNat / 64 = 2 ∨ (mem.read8 (mem.read32 r.toNat).toNat).toNat / 64 = 3 := by omega
             rcases kind with k | k | k | k <;> first | (exfalso; omega) | exact few_quic k (by omega))
          | (rw [ite_eq_right (by omega)]
             rcases ones_cases (mem.read8 (mem.read32 r.toNat).toNat) with
               ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ <;>
               first | (exfalso; omega) | exact few_ones k (by omega)))
      | (rw [form, ite_eq_left (by omega)]
         (first
          | refine Got.found 0 6 (quic_more _ _ _ 0 _ (by omega) rfl (by omega)) (by omega) ?_ ?_ ?_
          | refine Got.found 1 6 (quic_more _ _ _ 1 _ (by omega) rfl (by omega)) (by omega) ?_ ?_ ?_
          | refine Got.found 3 6 (quic_more _ _ _ 2 _ (by omega) rfl (by omega)) (by omega) ?_ ?_ ?_
          | refine Got.found 7 6 (quic_more _ _ _ 3 _ (by omega) rfl (by omega)) (by omega) ?_ ?_ ?_)
         · looked
         · looked; summed
         · exact ⟨by looked; place, by looked; place, by looked; place, by looked; place⟩)
      | (rw [form, ite_eq_right (by omega)]
         rcases ones_cases (mem.read8 (mem.read32 r.toNat).toNat) with
           ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ | ⟨k, _⟩ <;>
           first
            | (exfalso; omega)
            | refine Got.found _ _ (ones_more _ _ _ _ _ k rfl (by omega)) (by omega) ?_ ?_ ?_
         · looked
         · looked; summed
         · exact ⟨by looked; place, by looked; place, by looked; place, by looked; place⟩)

end Lite
