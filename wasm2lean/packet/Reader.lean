import Statement
import VarintInput

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

/-! How the header's proof reads a varint: `f16` of the module. -/

namespace Packet

/-- A reader at `r` has the `n` bytes at `a` left. -/
structure At (mem : Mem) (r a n : Nat) : Prop where
  start : (mem.read32 r).toNat = a
  left : (mem.read32 (r + 4)).toNat = n

/-- What reading leaves of the `n` bytes at `a`: `rest`, which the reader at `r` is at. -/
def Behind (mem after : Mem) (r a n : Nat) (rest : List Nat) : Prop :=
  ∃ k ≤ n, rest = input mem (a + k) (n - k) ∧ At after r (a + k) (n - k)

/-- It is the same of the memory before some stores elsewhere. -/
theorem Behind.of {P : Nat → Prop} {mem stored after : Mem} {r a n : Nat} {rest : List Nat} (same : Mem.EqOn P mem stored)
    (there : ∀ i, i < n → P (a + i)) (h : Behind stored after r a n rest) : Behind mem after r a n rest := by
  obtain ⟨k, le, rfl, at_⟩ := h
  exact ⟨k, le, input_kept same _ _ fun i less => by rw [Nat.add_assoc]; exact there _ (by omega), at_⟩

/-- What reading a varint leaves: a tag, which is 0 if there was one, the number, and the reader behind it. -/
def Got (mem after : Mem) (out r a n : Nat) : Option (Nat × List Nat) → Prop
  | none => (after.read32 out).toNat ≠ 0
  | some (value, rest) => (after.read32 out).toNat = 0 ∧ (after.read64 (out + 8)).toNat = value
    ∧ Behind mem after r a n rest

theorem Got.of {P : Nat → Prop} {mem stored after : Mem} {out r a n : Nat} (same : Mem.EqOn P mem stored)
    (there : ∀ i, i < n → P (a + i)) (h : Got stored after out r a n (Spec.quic (input stored a n))) :
    Got mem after out r a n (Spec.quic (input mem a n)) := by
  rw [input_kept same a n there] at h
  revert h; cases Spec.quic (input mem a n) with
  | none => exact id
  | some => exact fun h => ⟨h.1, h.2.1, h.2.2.of same there⟩

theorem Got.nothing {mem after : Mem} {out r a n : Nat} (tag : after.read32 out = 1#32)
    (few : n = 0 ∨ n - 1 < 2 ^ ((mem.read8 a).toNat / 64) - 1) : Got mem after out r a n (Spec.quic (input mem a n)) := by
  by_cases empty : n = 0
  · rw [empty, quic_nothing]; simp [Got, tag]
  · rw [quic_more _ _ _ _ _ rfl rfl (by omega), ite_eq_left (by omega)]; simp [Got, tag]

theorem Got.found {mem after : Mem} {out r a n : Nat} (k more : Nat) (kind : (mem.read8 a).toNat / 64 = k)
    (size : 2 ^ k - 1 = more) (enough : more < n) (tag : after.read32 out = 0#32)
    (value : (after.read64 (out + 8)).toNat = Spec.number ((mem.read8 a).toNat % 2 ^ 6 :: input mem (a + 1) more))
    (left : At after r (a + (1 + more)) (n - (1 + more))) : Got mem after out r a n (Spec.quic (input mem a n)) := by
  rw [quic_more _ _ _ _ _ kind size (by omega), ite_eq_right (by omega)]
  refine ⟨by rw [tag]; decide, value, 1 + more, by omega, ?_, left⟩
  rw [Nat.add_assoc, Nat.sub_sub]

set_option maxHeartbeats 1000000 in
theorem varint {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g out r : BitVec 32) (a n : Nat)
    (at_ : At mem r.toNat a n) (some_ : 0 < a) (inside : a + n ≤ mem.size) (ends : a + n < 2 ^ 32)
    (reader : r.toNat + 8 ≤ mem.size) (room : out.toNat + 16 ≤ mem.size) (small : r.toNat + 8 < 2 ^ 32)
    (apart : out.toNat + 16 ≤ r.toNat ∨ r.toNat + 8 ≤ out.toNat) (apartR : a + n ≤ r.toNat ∨ r.toNat + 8 ≤ a)
    (apartO : a + n ≤ out.toNat ∨ out.toNat + 16 ≤ a) :
    Runs (Wasm.f16 host (fuel + 1) mem world g out r) g world fun values after => values = []
      ∧ Mem.EqOn (fun x => (x < out.toNat ∨ out.toNat + 16 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)) mem after
      ∧ Got mem after out.toNat r.toNat a n (Spec.quic (input mem a n)) := by
  obtain ⟨start, left⟩ := at_
  rw [Wasm.f16.eq_succ, Wasm.f16.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f16.n1.eq, Wasm.f16.n2.eq, Wasm.f16.n3.eq, Wasm.f16.n4.eq, Wasm.f16.n5.eq,
    Wasm.f16.n6.eq, Wasm.f16.n7.eq, Wasm.f16.n8.eq]
  numbers
  have byte := (mem.read8 a).isLt
  have kind : (mem.read8 a).toNat / 64 = 0 ∨ (mem.read8 a).toNat / 64 = 1 ∨ (mem.read8 a).toNat / 64 = 2
    ∨ (mem.read8 a).toNat / 64 = 3 := by omega
  repeat' step
  all_goals
    refine Runs.ok ⟨rfl, by kept, ?_⟩
    subst start
    first
      | (refine Got.nothing ?_ ?_
         · looked; decide
         · rcases kind with kind | kind | kind | kind <;> rw [kind] <;> omega)
      | ((first
          | refine Got.found 0 0 (by omega) rfl (by omega) ?_ ?_ ⟨?_, ?_⟩
          | refine Got.found 1 1 (by omega) rfl (by omega) ?_ ?_ ⟨?_, ?_⟩
          | refine Got.found 2 3 (by omega) rfl (by omega) ?_ ?_ ⟨?_, ?_⟩
          | refine Got.found 3 7 (by omega) rfl (by omega) ?_ ?_ ⟨?_, ?_⟩)
         · looked; first | done | decide
         · looked; summed
         · looked; place
         · looked; place)

end Packet
