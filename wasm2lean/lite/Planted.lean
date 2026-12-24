import Statement

/-!
Checked in place of `Proof.lean` when `mir2rs` has a planted `<=` for `<`. So `Proof.lean` doesn't just fail there because
the module has another shape: nothing could prove it.
-/
open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Lite

/-- A reader of QUIC's varints at `r` has the `n` bytes at `a` left, of `size` in all. -/
structure At (mem : Mem) (r size a n : Nat) : Prop where
  start : (mem.read32 r).toNat = a
  left : (mem.read32 (r + 4)).toNat = n
  flagged : (mem.read8 (r + 8)).toNat = 0
  whole : (mem.read32 (r + 12)).toNat = size

set_option maxHeartbeats 1000000 in
/-- `first <= 0x40` holds of 0x40 too, so it takes that for a number of one byte. -/
theorem taken {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g out r : BitVec 32) (size a n : Nat)
    (at_ : At mem r.toNat size a n) (byte : (mem.read8 a).toNat ≤ 0x40) (more : 0 < n) (some_ : 0 < a) (ends : a + n < 2 ^ 32)
    (inside : a + n ≤ mem.size) (reader : r.toNat + 20 ≤ mem.size) (small : r.toNat + 20 < 2 ^ 32)
    (room : out.toNat + 16 ≤ mem.size) (apart : r.toNat + 20 ≤ out.toNat) :
    Runs (Wasm.f1 host (fuel + 1) mem world g out r) g world fun values after => values = []
      ∧ Mem.EqOn (fun x => (x < out.toNat ∨ out.toNat + 16 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 20 ≤ x)) mem after
      ∧ (after.read32 out.toNat).toNat = 4294967295 ∧ At after r.toNat size (a + 1) (n - 1) := by
  obtain ⟨start, left, flagged, sized⟩ := at_
  have odd (x : BitVec 8) : (BitVec.setWidth 32 x &&& 1#32).toNat = x.toNat % 2 := by revert x; decide
  rw [Wasm.f1.eq_succ, Wasm.f1.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f1.n1.eq, Wasm.f1.n2.eq, Wasm.f1.n3.eq, Wasm.f1.n4.eq, Wasm.f1.n5.eq,
    Wasm.f1.n6.eq, Wasm.f1.n7.eq, Wasm.f1.n8.eq, Wasm.f1.n9.eq, Wasm.f1.n10.eq, Wasm.f1.n11.eq, Wasm.f1.n12.eq, Wasm.f1.n13.eq,
    Wasm.f1.n14.eq, Wasm.f1.n15.eq, Wasm.f1.n23.eq, Wasm.f1.n26.eq, Wasm.f1.n28.eq]
  numbers
  simp -implicitDefEqProofs only [odd]
  have signed := sign (mem.read8 a)
  have up4 : (r + 4#32).toNat = r.toNat + 4 := by place
  have up8 : (r + 8#32).toNat = r.toNat + 8 := by place
  have up12 : (r + 12#32).toNat = r.toNat + 12 := by place
  have up16 : (r + 16#32).toNat = r.toNat + 16 := by place
  simp -implicitDefEqProofs only [up4, up8, up12, up16]
  subst start
  repeat' step
  refine Runs.ok ⟨rfl, by kept, ?_, ?_⟩
  · looked; rfl
  · exact ⟨by looked; place, by looked; place, by looked; exact flagged, by looked; exact sized⟩

/-- So it accepts two bytes that start with 0x40, as if they were two numbers. -/
theorem accepted {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ out : BitVec 32)
    (allowed : Allowed 4 mem stack at_ 2#32 out) (first : (mem.read8 at_.toNat).toNat ≤ 0x40)
    (second : (mem.read8 (at_.toNat + 1)).toNat ≤ 0x40) :
    Runs (Wasm.f2 host (fuel + 2) mem world stack 3#32 at_ 2#32 out) stack world fun values _ => values = [.i32 1#32] := by
  obtain ⟨some_, inside, ends, room, small, deep, stacked, apart, apartOut⟩ := allowed
  obtain ⟨f, is⟩ : ∃ f, f = stack - 48#32 := ⟨_, rfl⟩
  have back : f + 48#32 = stack := by rw [is, BitVec.sub_add_cancel]
  have frame : f.toNat + 48 = stack.toNat := by rw [is]; place
  have bound := stack.isLt
  have at12 : (f + 12#32).toNat = f.toNat + 12 := by place
  have at32 : (f + 32#32).toNat = f.toNat + 32 := by place
  simp only [show (2#32).toNat = 2 by decide] at inside ends apart
  rw [Wasm.f2.eq_succ, Wasm.f2.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f2.n1.eq, Wasm.f2.n2.eq, Wasm.f2.n3.eq, Wasm.f2.n4.eq, ← is, back]
  numbers
  simp (decide := true) only [ite_true, ite_false]
  repeat' step
  refine Runs.call (taken host fuel _ world f _ _ 2 at_.toNat 2 ?_ ?_ (by omega) some_ ends (by place) (by place) (by place)
    (by place) (by place)) (fun _ _ h => h.1) ?_
  · rw [at12]; exact ⟨by looked, by looked; rfl, by looked; decide, by looked; rfl⟩
  · looked; exact first
  rw [at12, at32]
  rintro after ⟨-, same, tag, left⟩
  have size_ := same.size
  simp only [Mem.size_write8, Mem.size_write32] at size_
  have byte := same.read8 (at_.toNat + 1) (by intro i less; omega)
  revert byte; looked; intro byte
  repeat' step
  refine Runs.call (taken host fuel _ world f _ _ 2 (at_.toNat + 1) 1 ?_ (by rw [byte]; exact second) (by omega) (by omega) (by omega)
    (by omega) (by omega) (by omega) (by omega) (by omega)) (fun _ _ h => h.1) ?_
  · rw [at12]; exact left
  rw [at12, at32]
  rintro last ⟨-, same, tag, start, left, -, whole⟩
  have size_ := same.size
  simp only [Nat.add_assoc, Nat.reduceAdd] at left whole
  repeat' step
  exact Runs.ok rfl

set_option maxRecDepth 4000 in
/-- 0x40 and 0x25 are the two bytes of one number, 37, and the group's sequence is missing. -/
theorem wrong : ¬ GroupReads := by
  intro correct
  obtain ⟨cut, is⟩ : ∃ cut : Mem, cut = ⟨⟨((Array.replicate 97 0).push 0x40).push 0x25⟩, 1⟩ := ⟨_, rfl⟩
  have allowed : Allowed 4 cut 96#32 97#32 2#32 0#32 := by rw [is]; constructor <;> decide
  have want : Spec.group (3#32).toNat (input cut (97#32).toNat (2#32).toNat) = none := by rw [is]; decide
  let host : Host Unit := ⟨fun _ _ _ _ _ => .oof, fun _ _ _ => 0, none, fun _ _ _ _ _ => .oof, 0⟩
  obtain ⟨values, last, same, one⟩ := accepted host 0 cut ⟨(), []⟩ 96#32 97#32 0#32 allowed (by rw [is]; decide) (by rw [is]; decide)
  obtain ⟨result, after, ran, says, _⟩ := correct host 0 cut ⟨(), []⟩ 96#32 3#32 97#32 2#32 0#32 allowed
  dsimp only at says; rw [want, Option.map_none] at says
  rw [call_eq Wasm.decode_eq (show _ = some ⟨"group".toList.map Char.toNat, 0, 2⟩ by decide)] at ran
  injection ran with ran
  have both := same.symm.trans ran
  injection both with both _
  rw [one] at both
  injection both with value _
  injection value with value
  exact absurd (value.trans says) (by decide)

end Lite

#print axioms Lite.wrong
