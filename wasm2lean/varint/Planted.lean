import Statement

/-!
Checked in place of `Proof.lean` when `mir2rs` has a planted `<=` for `<`. So `Proof.lean` doesn't just fail there because
the module has another shape: nothing could prove it.
-/
open Wasm2Lean Leaf

namespace Varint

/-- 0x40 is the first of two bytes in QUIC's form, but the second is missing. -/
def cut : Mem := ⟨⟨#[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40]⟩, 1⟩

theorem wrong : ¬ Returns "value" Spec.value := by
  intro correct
  have allowed : Allowed cut 16#32 16#32 2#32 := by constructor <;> decide
  let host : Host Unit := ⟨fun _ _ _ _ _ => .oof, fun _ _ _ => 0, none, fun _ _ _ _ _ => .oof, 0⟩
  obtain ⟨result, after, ran, same, _⟩ := correct host 0 cut ⟨(), []⟩ 16#32 16#32 2#32 allowed
  have want : Spec.value (input cut 16 2) = 0 := by decide
  have exported : Wasm.module.exports.find? (fun it => it.kind == 0 && it.name == "value".toList.map Char.toNat)
      = some ⟨"value".toList.map Char.toNat, 0, 3⟩ := by decide
  have run : call host 2 Wasm.bytes "value" [.i32 16#32, .i32 2#32] ⟨cut, [.i32 16#32], ⟨(), []⟩⟩
      = some (Wasm.f3 host 2 cut ⟨(), []⟩ 16#32 16#32 2#32) := by
    unfold call; rw [Wasm.decode_eq, Option.bind_eq_bind, Option.bind_some, exported]; rfl
  have second : cut.read8 17 = 0x40#8 := by decide
  have size : cut.size = 18 := by decide
  rw [run, Wasm.f3.eq_succ, Wasm.f3.n0.eq, if_zero, ite_eq_right (by decide), Wasm.f3.n1.eq, unless_zero,
    ite_eq_right (by decide), Mem.load8_eq_some (by decide), some_optK, Wasm.f1.eq_succ, Wasm.f1.n0.eq] at ran
  simp (decide := true) only [unless_zero, Wasm.f1.n1.eq, Mem.load8_eq_some, some_optK, ite_true, ite_false] at ran
  -- `first <= 0x40` holds, so it takes 0x40 for a number of one byte.
  simp only [show 16#32 - 16#32 = 0#32 by decide, show (16#32 + 1#32).toNat = 17 by decide, Nat.add_zero, second,
    Wasm.f1.n13.eq, show (0#32).toNat = 0 by decide, Nat.zero_add] at ran
  simp (disch := (simp only [Mem.size_write32, Mem.size_write64, size]; decide)) only [Mem.store64_eq_some,
    Mem.store32_eq_some, some_optK, returned, Mem.load64_eq_some, Mem.load32_eq_some, Mem.read32_write32_same,
    Wasm.f3.n2.eq, if_zero] at ran
  injection ran with ran
  injection ran with values _
  injection values with value _
  injection value with value
  rw [show (16#32).toNat = 16 by decide, show (2#32).toNat = 2 by decide, want, ← value] at same
  exact absurd same (by decide)

end Varint

#print axioms Varint.wrong
