import Reader

/-! How the header's proof reads a connection ID: `f1` of the module. -/

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Packet

/-- What reading a connection ID leaves: a tag, which is 255 if there was one, where it is, and the reader behind it. -/
def Id (mem after : Mem) (out r a n : Nat) : Option (Spec.Span × List Nat) → Prop
  | none => (after.read8 out).toNat ≠ 255
  | some (id, rest) => (after.read8 out).toNat = 255 ∧ (after.read32 (out + 4)).toNat = id.start
    ∧ (after.read32 (out + 8)).toNat = id.length ∧ Behind mem after r a n rest

theorem Id.of {P : Nat → Prop} {mem stored after : Mem} {out r a n size : Nat} (same : Mem.EqOn P mem stored)
    (there : ∀ i, i < n → P (a + i)) (h : Id stored after out r a n (Spec.connectionId size (input stored a n))) :
    Id mem after out r a n (Spec.connectionId size (input mem a n)) := by
  rw [input_kept same a n there] at h
  revert h; cases Spec.connectionId size (input mem a n) with
  | none => exact id
  | some => exact fun h => ⟨h.1, h.2.1, h.2.2.1, h.2.2.2.of same there⟩

theorem id_input (mem : Mem) (a n size : Nat) (h : 0 < n) : Spec.connectionId size (input mem a n)
    = if 20 < (mem.read8 a).toNat ∨ n - 1 < (mem.read8 a).toNat then none
      else some (⟨size - (n - 1), (mem.read8 a).toNat⟩, input mem (a + (1 + (mem.read8 a).toNat)) (n - (1 + (mem.read8 a).toNat))) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ, Spec.connectionId, length_input, input_drop, Nat.add_assoc, Nat.add_sub_cancel,
    show n + 1 - (1 + (mem.read8 a).toNat) = n - (mem.read8 a).toNat by omega]

theorem connectionId {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g out r size : BitVec 32)
    (a n : Nat) (at_ : At mem r.toNat a n) (some_ : 0 < a) (inside : a + n ≤ mem.size) (ends : a + n < 2 ^ 32)
    (whole : n ≤ size.toNat) (reader : r.toNat + 8 ≤ mem.size) (room : out.toNat + 12 ≤ mem.size)
    (small : r.toNat + 8 < 2 ^ 32) (apart : out.toNat + 12 ≤ r.toNat ∨ r.toNat + 8 ≤ out.toNat)
    (apartR : a + n ≤ r.toNat ∨ r.toNat + 8 ≤ a) (apartO : a + n ≤ out.toNat ∨ out.toNat + 12 ≤ a) :
    Runs (Wasm.f1 host (fuel + 1) mem world g out r size) g world fun values after => values = []
      ∧ Mem.EqOn (fun x => (x < out.toNat ∨ out.toNat + 12 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)) mem after
      ∧ Id mem after out.toNat r.toNat a n (Spec.connectionId size.toNat (input mem a n)) := by
  obtain ⟨start, left⟩ := at_
  rw [Wasm.f1.eq_succ, Wasm.f1.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f1.n1.eq, Wasm.f1.n2.eq, Wasm.f1.n3.eq, Wasm.f1.n4.eq, Wasm.f1.n5.eq,
    Wasm.f1.n6.eq]
  numbers
  have byte := (mem.read8 a).isLt
  repeat' step
  all_goals
    refine Runs.ok ⟨rfl, by kept, ?_⟩
    subst start
    first
      | (by_cases empty : n = 0
         · rw [empty]; show _ ≠ _; looked; decide
         · rw [id_input _ _ _ _ (by omega), ite_eq_left (by omega)]; show _ ≠ _; looked; decide)
      | (rw [id_input _ _ _ _ (by omega), ite_eq_right (by omega)]
         refine ⟨?_, ?_, ?_, 1 + (mem.read8 (mem.read32 r.toNat).toNat).toNat, by omega, rfl, ?_, ?_⟩
         · looked; decide
         · looked; place
         · looked; place
         · looked; place
         · looked; place)

end Packet
