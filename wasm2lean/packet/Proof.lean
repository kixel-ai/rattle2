import Id
import Kind
import Finish
import Parts

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Packet

/-- What `header` returns and leaves. -/
def Said (after : Mem) (out : Nat) (values : List Value) : Option Spec.Header → Prop
  | some header => values = [.i32 1#32] ∧ Holds after out (numbers header)
  | none => values = [.i32 0#32]

theorem cons_eq {a b : Nat} {l m : List Nat} (h : a = b) (t : l = m) : a :: l = b :: m := by rw [h, t]

/-- Which branch of the definition the code took. -/
macro "chosen" : tactic => `(tactic| repeat first | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)])

/-- That the numbers that `finish` wrote are those of the header. -/
macro "ended" h:ident : tactic => `(tactic| (
  rw [Written] at $h:ident
  refine Eq.mp (congrArg (Holds _ _) ?_) $h:ident
  chosen
  refine cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ (cons_eq ?_ rfl))))))))))
    <;> (try dsimp only) <;> place))

set_option maxHeartbeats 4000000 in
/-- What is left once the first byte is read and may be one: `f0.n5`. -/
theorem behind_first {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ count l2 out f l7 l8 l9 l10 : BitVec 32)
    (l11 l12 l13 l14 l15 l16 l17 l18 : BitVec 64)
    (allowed : Allowed mem stack at_ count out) (some_ : 0 < count.toNat) (back : f + 112#32 = stack) (frame : f.toNat + 112 = stack.toNat) :
    Runs (Wasm.f0.n5 host (fuel + 2) mem world f at_ count l2 out f (at_ + 1#32) (BitVec.setWidth 32 (mem.read8 at_.toNat)) l7 l8 l9 l10
        l11 l12 l13 l14 l15 l16 l17 l18) stack world fun values after =>
      Said after out.toNat values (if (mem.read8 at_.toNat).toNat / 128 = 0 then some (.short ((mem.read8 at_.toNat).toNat / 32 % 2 = 1))
        else Spec.long count.toNat (mem.read8 at_.toNat).toNat (input mem (at_.toNat + 1) (count.toNat - 1)))
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a)) mem after := by
  obtain ⟨nonnull, inside, ends, room, small, deep, stacked, apart, apartOut⟩ := allowed
  have at8 : (f + 8#32).toNat = f.toNat + 8 := by place
  have at16 : (f + 16#32).toNat = f.toNat + 16 := by place
  have at64 : (f + 64#32).toNat = f.toNat + 64 := by place
  rw [long_input, Wasm.f0.n5.eq]
  simp -implicitDefEqProofs only [Wasm.f0.n1.eq, Wasm.f0.n2.eq, Wasm.f0.n4.eq, Wasm.f0.n6.eq, Wasm.f0.n7.eq,
    Wasm.f0.n8.eq, Wasm.f0.n9.eq, Wasm.f0.n13.eq, back, swap_eq]
  numbers
  simp -implicitDefEqProofs only [is_long]
  have byte := (mem.read8 at_.toNat).isLt
  by_cases short : (mem.read8 at_.toNat).toNat < 128
  · have spin := spin_bit (mem.read8 at_.toNat)
    repeat' step
    refine Runs.ok ⟨?_, by kept⟩
    chosen
    refine ⟨rfl, ?_⟩
    simp only [numbers, decide_eq_true_eq]
    rw [show (if (mem.read8 at_.toNat).toNat / 32 % 2 = 1 then 1 else 0) = (mem.read8 at_.toNat).toNat / 32 % 2 by split <;> omega]
    holds
  by_cases five : count.toNat < 6
  · repeat' step
    all_goals
      refine Runs.ok ⟨?_, by kept⟩
      rw [ite_eq_right (by omega)]
      by_cases four : count.toNat < 5
      · rw [ite_eq_left four]; rfl
      · rw [ite_eq_right four, show count.toNat - 5 = 0 by omega]; rfl
  rw [id_input _ _ _ _ (by omega)]
  have plus5 : (at_ + 5#32).toNat = at_.toNat + 5 := by place
  have plus1 : (at_ + 1#32).toNat = at_.toNat + 1 := by place
  simp -implicitDefEqProofs only [plus5, plus1]
  have version := swap_toNat mem (at_.toNat + 1)
  have unused := unused_bits (mem.read8 at_.toNat)
  repeat' step
  · refine Runs.ok ⟨?_, by kept⟩
    chosen; rfl
  · refine Runs.ok ⟨?_, by kept⟩
    chosen; rfl
  have lengthy := (mem.read8 (at_.toNat + 5)).isLt
  obtain ⟨d, dst⟩ : ∃ d, (mem.read8 (at_.toNat + 5)).toNat = d := ⟨_, rfl⟩
  rw [dst] at lengthy ⊢
  rw [ite_eq_right (by omega), ite_eq_right (by omega), ite_eq_right (by omega)]
  dsimp only
  rw [show at_.toNat + 5 + (1 + d) = at_.toNat + 6 + d by omega, show count.toNat - 5 - (1 + d) = count.toNat - 6 - d by omega]
  refine Runs.call (connectionId host (fuel + 1) _ world f (f + 16#32) (f + 8#32) count (at_.toNat + 6 + d) (count.toNat - 6 - d)
    ⟨?_, ?_⟩ (by omega) (by place) (by omega) (by omega) (by place) (by place) (by omega) (by omega) (by omega) (by omega)) (fun _ _ h => h.1) ?_
  · rw [at8]; looked; place
  · rw [at8]; looked; place
  rintro after ⟨-, same, got⟩
  rw [at8, at16] at same got
  have size1 := same.size
  simp only [Mem.size_write32] at size1
  replace got := got.of (P := fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a) ∨ at_.toNat ≤ a ∧ a < at_.toNat + count.toNat)
    (mem := mem) (by kept) (by intro i less; omega)
  replace same := Mem.EqOn.trans (m₁ := mem) (P := fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a) ∨ at_.toNat ≤ a ∧ a < at_.toNat + count.toNat)
    (by kept) (same.mono (by intro x h; omega))
  cases told : Spec.connectionId count.toNat (input mem (at_.toNat + 6 + d) (count.toNat - 6 - d)) with
  | none =>
    rw [told] at got; simp only [Id] at got
    repeat' step
    exact Runs.ok ⟨rfl, same.mono (by intro x h; omega)⟩
  | some read =>
    obtain ⟨src, rest⟩ := read
    rw [told] at got
    obtain ⟨tag, start, length, k, le, rfl, first, left⟩ := got
    simp only [Nat.add_assoc, Nat.reduceAdd] at start length left
    dsimp only
    rw [length_input]
    have same' := same
    replace same := same.mono (Q := fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a)) (by intro x h; omega)
    repeat' step
    -- Version 0, a Version Negotiation.
    · rw [ite_eq_left (by omega), Wasm.f0.n10.eq]
      have done := finish host (fuel + 2) after world f (after.read32 (f.toNat + 20)) count (I32.ext8s (BitVec.setWidth 32 (mem.read8 at_.toNat)))
        out f (BitVec.setWidth 32 (mem.read8 (at_.toNat + 5))) (swap (mem.read32 (at_.toNat + 1)))
        (I32.ext8s (BitVec.setWidth 32 (mem.read8 at_.toNat)) &&& 127#32) (after.read32 (f.toNat + 24)) (mem.read32 (at_.toNat + 1)) 4#32
        0#64 0#64 l13 l14 l15 l16 l17 l18 _ left (by omega) (by omega) (by omega) (by decide) (by omega)
      rw [back] at done
      refine done.weaken fun values last h => ?_
      obtain ⟨rfl, kept_, written⟩ := h
      refine ⟨⟨rfl, ?_⟩, same.trans (kept_.mono (by intro x h; omega))⟩
      rw [show (4#32).toNat = 4 by decide] at written
      simp only [numbers]
      ended written
    -- Version 1.
    · rw [ite_eq_right (by omega), ite_eq_right (by omega), Wasm.f0.n11.eq]
      simp -implicitDefEqProofs only [Wasm.f0.n1.eq, Wasm.f0.n4.eq, back]
      numbers
      refine Runs.call (kind host fuel after world f (f + 64#32) (f + 8#32) count (I32.ext8s (BitVec.setWidth 32 (mem.read8 at_.toNat)))
        (at_.toNat + 6 + d + k) (count.toNat - 6 - d - k) ⟨?_, ?_⟩ (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
        (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)) (fun _ _ h => h.1) ?_
      · rw [at8]; exact first
      · rw [at8]; exact left
      rintro last ⟨-, same2, got⟩
      rw [at8, at64] at same2 got
      have size2 := same2.size
      replace got := got.of (P := fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a) ∨ at_.toNat ≤ a ∧ a < at_.toNat + count.toNat)
        same' (by intro i less; omega)
      rw [type_only _ _ (mem.read8 at_.toNat).toNat _ (same_type _)] at got
      replace same2 := same.trans (same2.mono (Q := fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a)) (by intro x h; omega))
      cases told2 : Spec.ofType count.toNat (mem.read8 at_.toNat).toNat (input mem (at_.toNat + 6 + d + k) (count.toNat - 6 - d - k)) with
      | none =>
        rw [told2] at got; simp only [Told] at got
        repeat' step
        exact Runs.ok ⟨rfl, same2⟩
      | some read =>
        obtain ⟨kind, rest⟩ := read
        rw [told2] at got
        obtain ⟨tag2, told, k2, le2, rfl, first2, left2⟩ := got
        simp only [Nat.add_assoc, Nat.reduceAdd] at told left2
        dsimp only
        rw [length_input]
        repeat' step
        have least := (last.read8 (f.toNat + 72)).isLt
        have done := finish host (fuel + 2) last world f (after.read32 (f.toNat + 20)) count (I32.ext8s (BitVec.setWidth 32 (mem.read8 at_.toNat)))
          out f (BitVec.setWidth 32 (mem.read8 (at_.toNat + 5))) (swap (mem.read32 (at_.toNat + 1)))
          (BitVec.setWidth 32 (last.read8 (f.toNat + 73))) (after.read32 (f.toNat + 24)) (mem.read32 (at_.toNat + 1))
          (BitVec.setWidth 32 (last.read8 (f.toNat + 72))) (BitVec.setWidth 64 (last.read32 (f.toNat + 88)))
          (BitVec.setWidth 64 (last.read32 (f.toNat + 92))) (last.read64 (f.toNat + 80)) l14 l15 l16 l17 l18 _ left2 (by omega) (by omega) (by omega)
        rw [back, show (BitVec.setWidth 32 (last.read8 (f.toNat + 72))).toNat = (last.read8 (f.toNat + 72)).toNat by place] at done
        cases kind with
        | initial token length2 =>
          obtain ⟨is, at2, length2, more⟩ := told
          refine (done (by omega) (by omega)).weaken fun values final h => ?_
          obtain ⟨rfl, kept_, written⟩ := h
          refine ⟨⟨rfl, ?_⟩, same2.trans (kept_.mono (by intro x h; omega))⟩
          simp only [numbers]
          ended written
        | zeroRtt =>
          replace told : _ = 1 := told
          refine (done (by omega) (by omega)).weaken fun values final h => ?_
          obtain ⟨rfl, kept_, written⟩ := h
          refine ⟨⟨rfl, ?_⟩, same2.trans (kept_.mono (by intro x h; omega))⟩
          simp only [numbers]
          ended written
        | handshake length2 =>
          obtain ⟨is, more⟩ := told
          refine (done (by omega) (by omega)).weaken fun values final h => ?_
          obtain ⟨rfl, kept_, written⟩ := h
          refine ⟨⟨rfl, ?_⟩, same2.trans (kept_.mono (by intro x h; omega))⟩
          simp only [numbers]
          ended written
        | retry =>
          replace told : _ = 3 := told
          refine (done (by omega) (by omega)).weaken fun values final h => ?_
          obtain ⟨rfl, kept_, written⟩ := h
          refine ⟨⟨rfl, ?_⟩, same2.trans (kept_.mono (by intro x h; omega))⟩
          simp only [numbers]
          ended written
        | versionNegotiation => exact told.elim
        | unknown => exact told.elim
    -- Any other version.
    · rw [ite_eq_right (by omega), ite_eq_left (by omega)]
      have done := finish host (fuel + 2) after world f (after.read32 (f.toNat + 20)) count (I32.ext8s (BitVec.setWidth 32 (mem.read8 at_.toNat)))
        out f (BitVec.setWidth 32 (mem.read8 (at_.toNat + 5))) (swap (mem.read32 (at_.toNat + 1)))
        l7 (after.read32 (f.toNat + 24)) (mem.read32 (at_.toNat + 1)) 5#32
        0#64 0#64 l13 l14 l15 l16 l17 l18 _ left (by omega) (by omega) (by omega) (by decide) (by left; decide)
      rw [back] at done
      refine done.weaken fun values last h => ?_
      obtain ⟨rfl, kept_, written⟩ := h
      refine ⟨⟨rfl, ?_⟩, same.trans (kept_.mono (by intro x h; omega))⟩
      rw [show (5#32).toNat = 5 by decide] at written
      simp only [numbers]
      ended written

set_option maxHeartbeats 4000000 in
theorem header {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ count greased out : BitVec 32)
    (allowed : Allowed mem stack at_ count out) :
    Runs (Wasm.f0 host (fuel + 3) mem world stack at_ count greased out) stack world fun values after =>
      Said after out.toNat values (Spec.header (greased.toNat != 0) (input mem at_.toNat count.toNat))
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 128 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 88 ≤ a)) mem after := by
  obtain ⟨some_, inside, ends, room, small, deep, stacked, apart, apartOut⟩ := allowed
  obtain ⟨f, is⟩ : ∃ f, f = stack - 112#32 := ⟨_, rfl⟩
  have back : f + 112#32 = stack := by rw [is, BitVec.sub_add_cancel]
  have frame : f.toNat + 112 = stack.toNat := by rw [is]; place
  rw [Wasm.f0.eq_succ, Wasm.f0.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f0.n1.eq, Wasm.f0.n2.eq, Wasm.f0.n3.eq, Wasm.f0.n4.eq, ← is, back]
  numbers
  simp -implicitDefEqProofs only [fixed_bit]
  have allowed : Allowed mem stack at_ count out := ⟨some_, inside, ends, room, small, deep, stacked, apart, apartOut⟩
  by_cases empty : count.toNat = 0
  · repeat' step
    refine Runs.ok ⟨?_, by kept⟩
    rw [empty]; rfl
  rw [header_input _ _ _ _ (by omega)]
  have is_greased : (greased.toNat != 0) = false ↔ greased.toNat = 0 := by simp
  simp only [is_greased]
  repeat' step
  · refine Runs.ok ⟨?_, by kept⟩
    rw [ite_eq_left (by omega)]; rfl
  all_goals
    rw [ite_eq_right (by omega)]
    exact behind_first host fuel mem world stack at_ count _ out f _ _ _ _ _ _ _ _ _ _ _ _ allowed (by omega) back frame

theorem reads : Reads := by
  intro σ host fuel mem world stack at_ count greased out allowed
  obtain ⟨values, after, same, said, kept_⟩ := header host fuel mem world stack at_ count greased out allowed
  have called : call host (fuel + 3) Wasm.bytes "header" [.i32 at_, .i32 count, .i32 greased, .i32 out] ⟨mem, [.i32 stack], world⟩
      = some (.ok values ⟨after, [.i32 stack], world⟩) := by
    rw [call_eq Wasm.decode_eq (show _ = some ⟨"header".toList.map Char.toNat, 0, 0⟩ by decide)]
    exact congrArg some same
  cases is : Spec.header (greased.toNat != 0) (input mem at_.toNat count.toNat) with
  | none =>
    rw [is] at said; obtain rfl : values = _ := said
    exact ⟨0#32, after, called, rfl, kept_⟩
  | some header =>
    rw [is] at said; obtain ⟨rfl, holds_⟩ := said
    exact ⟨1#32, after, called, ⟨rfl, holds_⟩, kept_⟩

/-- The module exports no other function, so none of them traps. -/
theorem only : (Wasm.module.exports.filter (·.kind == 0)).map (·.name) = ["header"].map (·.toList.map Char.toNat) := by decide

/-- A new instance keeps the promises about the stack, for any packet and numbers above it, in the memory that it starts with. -/
theorem fresh : Wasm.module.globals = [⟨.i32, true, .i32Const 1048576#32 ;; .nil⟩]
    ∧ Wasm.module.mems.map (·.min) = [17]
    ∧ ∀ (mem : Mem) (at_ count out : BitVec 32), mem.size = 17 * Mem.pageSize → 1048576 ≤ at_.toNat →
      at_.toNat + count.toNat ≤ mem.size → 1048576 ≤ out.toNat → out.toNat + 88 ≤ mem.size →
      Allowed mem 1048576#32 at_ count out := by
  refine ⟨by decide, by decide, fun mem at_ count out size above inside aboveOut room => ?_⟩
  have : (1048576#32).toNat = 1048576 := by decide
  constructor <;> simp only [size, Mem.pageSize, this] at * <;> omega

end Packet

#print axioms Packet.reads
#print axioms Packet.only
#print axioms Packet.fresh
