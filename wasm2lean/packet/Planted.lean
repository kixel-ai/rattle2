import Statement

/-!
Checked in place of `Proof.lean` when `mir2rs` has a planted `<=` for `<`. So `Proof.lean` doesn't just fail there because
the module has another shape: nothing could prove it.
-/
open Wasm2Lean Leaf

namespace Packet

/-- `count <= 1` holds of every packet of one byte, so it takes that for an empty one. -/
theorem refused {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ greased out : BitVec 32) :
    call host (fuel + 3) Wasm.bytes "header" [.i32 at_, .i32 1#32, .i32 greased, .i32 out] ⟨mem, [.i32 stack], world⟩
      = some (.ok [.i32 0#32] ⟨mem, [.i32 (stack - 112#32 + 112#32)], world⟩) := by
  rw [call_eq Wasm.decode_eq (show _ = some ⟨"header".toList.map Char.toNat, 0, 0⟩ by decide)]
  refine congrArg some ((Wasm.f0.eq_succ ..).trans ?_)
  rw [Wasm.f0.n0.eq, if_zero, ite_eq_right (by decide), Wasm.f0.n1.eq, Wasm.f0.n4.eq]

set_option maxRecDepth 4000 in
/-- A short header at 217, and nothing behind it. -/
theorem wrong : ¬ Reads := by
  intro correct
  obtain ⟨one, is⟩ : ∃ one : Mem, one = ⟨⟨(Array.replicate 217 0).push 0x40⟩, 1⟩ := ⟨_, rfl⟩
  have allowed : Allowed one 216#32 217#32 1#32 0#32 := by rw [is]; constructor <;> decide
  have want : Spec.header ((0#32).toNat != 0) (input one (217#32).toNat (1#32).toNat) = some (.short false) := by rw [is]; decide
  let host : Host Unit := ⟨fun _ _ _ _ _ => .oof, fun _ _ _ => 0, none, fun _ _ _ _ _ => .oof, 0⟩
  obtain ⟨result, after, ran, says, _⟩ := correct host 0 one ⟨(), []⟩ 216#32 217#32 1#32 0#32 0#32 allowed
  rw [want] at says
  rw [refused] at ran
  injection ran with ran
  injection ran with values _
  injection values with value _
  injection value with value
  exact absurd (value.trans says.1) (by decide)

end Packet

#print axioms Packet.wrong
