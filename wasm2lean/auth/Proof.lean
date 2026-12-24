import Statement

/-!
The bytes of `auth.wasm` do what `Spec` says. `Wasm` is what `wasm2lean` lifted from those bytes: `Wasm.f0` is `asked`,
`Wasm.f1` is `due` and `Wasm.f2` is `ends`. The kernel checks its equations against the bytes.
-/
open Wasm2Lean Leaf

namespace Auth

theorem truth_eq (x : BitVec 32) : truth x = (x != 0#32) := by
  rw [Bool.eq_iff_iff, differs]; simp [truth]

theorem asked_correct : Asked := by
  intro subscribes publish subscribe
  refine ⟨bif I32.isZero subscribes then publish else subscribe, ?_, ?_⟩
  · intro σ host fuel mem world
    rw [call_eq Wasm.decode_eq (show _ = some ⟨"asked".toList.map Char.toNat, 0, 0⟩ by decide)]
    exact congrArg some ((Wasm.f0.eq_succ ..).trans (Wasm.f0.n0.eq ..))
  · rw [if_zero]; unfold Spec.asked truth
    by_cases h : subscribes.toNat = 0 <;> simp [h]

theorem due_correct : Due := by
  intro asks next ends expires now requested σ host fuel mem world
  rw [call_eq Wasm.decode_eq (show _ = some ⟨"due".toList.map Char.toNat, 0, 1⟩ by decide)]
  refine congrArg some (((Wasm.f1.eq_succ ..).trans (Wasm.f1.n0.eq ..)).trans ?_)
  simp only [unless_zero, truth_eq, deadline, Spec.due, eq_iff, ule_iff, BitVec.toNat_eq]
  by_cases never : ends.toNat = 0 <;> by_cases once : ends.toNat = 1 <;> by_cases again : next.toNat ≤ now.toNat
    <;> by_cases over : expires.toNat ≤ now.toNat <;> first | omega | skip
  all_goals
    have again' : next.ule now = decide (next.toNat ≤ now.toNat) := rfl
    cases requested != 0#32 <;> cases asks != 0#32 <;> simp [never, once, again, over, again', number, I32.ofBool]

/-- Next to the byte is a 1, and the byte is compared where it is. -/
theorem slash (next : BitVec 32) :
    ((((I32.shl next 8#32) ||| 1#32) &&& 65280#32) != 12032#32) = !decide (next.toNat % 256 = 47) := by
  have : ((I32.shl next 8#32) ||| 1#32) &&& 65280#32 = (BitVec.setWidth 32 (BitVec.setWidth 8 next)) <<< 8 := by
    refine BitVec.eq_of_getLsbD_eq fun i h => ?_
    have mask : ∀ i, i < 32 → (65280#32).getLsbD i = decide (8 ≤ i ∧ i < 16) := by decide
    have one : ∀ i, i < 32 → (1#32).getLsbD i = decide (i = 0) := by decide
    simp only [I32.shl, BitVec.getLsbD_and, BitVec.getLsbD_or, mask i h, one i h]
    by_cases low : i < 8
    · simp [low, show ¬ 8 ≤ i by omega]
    · by_cases high : i < 16
      · simp [low, h, high, show 8 ≤ i by omega, show i - 8 < 8 by omega, show i - 8 < 32 by omega, show i ≠ 0 by omega]
      · simp [low, h, high, show ¬ i - 8 < 8 by omega]
  rw [this, show next.toNat % 256 = (BitVec.setWidth 8 next).toNat by simp]
  generalize BitVec.setWidth 8 next = byte
  revert byte; decide

theorem flag (c : Bool) (next : BitVec 32) : (I32.ofBool c &&& ((I32.shl next 8#32) ||| 1#32)) = I32.ofBool c := by
  cases c
  · exact BitVec.zero_and
  refine BitVec.eq_of_getLsbD_eq fun i h => ?_
  have one : ∀ i, i < 32 → (1#32).getLsbD i = decide (i = 0) := by decide
  simp only [I32.ofBool, I32.shl, Bool.cond_true, BitVec.getLsbD_and, BitVec.getLsbD_or, one i h]
  by_cases first : i = 0 <;> simp [first]

theorem ends_correct : Ends := by
  intro more next escaped σ host fuel mem world
  rw [call_eq Wasm.decode_eq (show _ = some ⟨"ends".toList.map Char.toNat, 0, 2⟩ by decide)]
  refine congrArg some (((Wasm.f2.eq_succ ..).trans (Wasm.f2.n0.eq ..)).trans ?_)
  have both (a b : Bool) : I32.ofBool a ||| I32.ofBool b = I32.ofBool (a || b) := by cases a <;> cases b <;> rfl
  have truth_more : truth more = !decide (more.toNat = 0) := by simp [truth]; rfl
  simp only [if_zero, truth_more, truth_eq escaped]
  by_cases none : more.toNat = 0
  · simp only [none, ite_true, decide_true, Bool.not_true]
    cases escaped != 0#32 <;> rfl
  · simp only [none, ite_false, decide_false, Bool.not_false, ite_true, both, flag, slash, Spec.Ends]
    cases escaped != 0#32 <;> by_cases it : next.toNat % 256 = 47 <;> simp [it] <;> decide

/-- The module exports no other function, so none of them traps. -/
theorem only : (Wasm.module.exports.filter (·.kind == 0)).map (·.name)
    = ["asked", "due", "ends"].map (·.toList.map Char.toNat) := by decide

end Auth

#print axioms Auth.asked_correct
#print axioms Auth.due_correct
#print axioms Auth.ends_correct
#print axioms Auth.only
