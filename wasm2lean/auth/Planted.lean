import Statement

/-!
Checked in place of `Proof.lean` when `mir2rs` has a planted `>=` for `>`. So `Proof.lean` doesn't just fail there because
the module has another shape: nothing could prove it.
-/
open Wasm2Lean Leaf

namespace Auth

/-- A grant ends at 5, and at 5 the lease still holds. -/
theorem wrong : ¬ Due := by
  intro correct
  let host : Host Unit := ⟨fun _ _ _ _ _ => .oof, fun _ _ _ => 0, none, fun _ _ _ _ _ => .oof, 0⟩
  have ran := correct 0#32 0#64 1#32 5#64 5#64 0#32 host 0 ⟨⟨#[]⟩, 1⟩ ⟨(), []⟩
  rw [call_eq Wasm.decode_eq (show _ = some ⟨"due".toList.map Char.toNat, 0, 1⟩ by decide)] at ran
  injection ran with ran
  rw [show Spec.due (if truth 0#32 then some (0#64).toNat else none) (deadline 1#32 5#64) (5#64).toNat (truth 0#32) = .expired by
    decide] at ran
  have same := ((Wasm.f1.eq_succ ..).trans (Wasm.f1.n0.eq ..)).symm.trans ran
  injection same with values _
  injection values with value _
  injection value with value
  simp only [if_zero] at value
  exact absurd value (by decide)

end Auth

#print axioms Auth.wrong
