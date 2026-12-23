import Statement

/-!
The bytes of `varint.wasm` do what `Spec` says. `Wasm` is what `wasm2lean` lifted from those bytes: `Wasm.f3` is `value`,
`Wasm.f0` is `rest`, and `Wasm.f1` is the reader that both call. The kernel checks its equations against the bytes.
-/
open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Varint

/-! ### The definition, on memory -/

/-- An address is in memory, which a store doesn't make smaller, or two are apart. -/
macro "bounds" : tactic => `(tactic| ((try simp -implicitDefEqProofs only [Mem.size_write32, Mem.size_write64]); omega))

/-- What the reader leaves for the exports: the number, and how much is behind it, or a null pointer for none. -/
def Left (after : Mem) (out : Nat) : Option (Nat × List Nat) → Prop
  | none => (after.read32 (out + 8)).toNat = 0
  | some (value, rest) =>
    (after.read32 (out + 8)).toNat ≠ 0 ∧ (after.read64 out).toNat = value
      ∧ (after.read32 (out + 12)).toNat = rest.length

/-- The reader returns, changes only its 16 bytes at `out`, and leaves what is there. -/
def Finds {σ : Type} (mem : Mem) (world : World σ) (stack : BitVec 32) (out : Nat) (got : FRes σ)
    (want : Option (Nat × List Nat)) : Prop :=
  ∃ after, got = .ok [] ⟨after, [.i32 stack], world⟩ ∧ Mem.EqOutside out (out + 16) mem after ∧ Left after out want

theorem Finds.branch {σ : Type} {mem : Mem} {world : World σ} {stack : BitVec 32} {out : Nat} {want : Option (Nat × List Nat)}
    {c : Prop} [Decidable c] {a b : FRes σ} (yes : c → Finds mem world stack out a want)
    (no : ¬c → Finds mem world stack out b want) : Finds mem world stack out (if c then a else b) want := by
  by_cases h : c
  · rw [ite_eq_left h]; exact yes h
  · rw [ite_eq_right h]; exact no h

theorem Finds.want {σ : Type} {mem : Mem} {world : World σ} {stack : BitVec 32} {out : Nat} {got : FRes σ}
    {c : Prop} [Decidable c] {a b : Option (Nat × List Nat)} (yes : c → Finds mem world stack out got a)
    (no : ¬c → Finds mem world stack out got b) : Finds mem world stack out got (if c then a else b) := by
  by_cases h : c
  · rw [ite_eq_left h]; exact yes h
  · rw [ite_eq_right h]; exact no h

theorem ones_cases (x : BitVec 8) : (Spec.ones x.toNat = 0 ∧ x.toNat < 128)
    ∨ (Spec.ones x.toNat = 1 ∧ 128 ≤ x.toNat ∧ x.toNat < 192) ∨ (Spec.ones x.toNat = 2 ∧ 192 ≤ x.toNat ∧ x.toNat < 224)
    ∨ (Spec.ones x.toNat = 3 ∧ 224 ≤ x.toNat ∧ x.toNat < 240) ∨ (Spec.ones x.toNat = 4 ∧ 240 ≤ x.toNat ∧ x.toNat < 248)
    ∨ (Spec.ones x.toNat = 5 ∧ 248 ≤ x.toNat ∧ x.toNat < 252) ∨ (Spec.ones x.toNat = 6 ∧ 252 ≤ x.toNat ∧ x.toNat < 254)
    ∨ (Spec.ones x.toNat = 7 ∧ x.toNat = 254) ∨ (Spec.ones x.toNat = 8 ∧ x.toNat = 255) := by
  revert x; decide

theorem take_input (mem : Mem) (a n more bits first : Nat) :
    Spec.take more bits first (input mem a n) = if n < more then none
      else some (Spec.number (first % 2 ^ bits :: input mem a more), input mem (a + more) (n - more)) := by
  unfold Spec.take
  rw [length_input]
  split
  · rfl
  · rw [input_take _ _ _ _ (by omega), input_drop]

theorem quic_input (mem : Mem) (a n : Nat) (h : 0 < n) :
    Spec.quic (input mem a n) = Spec.take (2 ^ ((mem.read8 a).toNat / 64) - 1) 6 (mem.read8 a).toNat
      (input mem (a + 1) (n - 1)) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ]; rfl

theorem leadingOnes_input (mem : Mem) (a n : Nat) (h : 0 < n) :
    Spec.leadingOnes (input mem a n) = Spec.take (Spec.ones (mem.read8 a).toNat) (7 - Spec.ones (mem.read8 a).toNat)
      (mem.read8 a).toNat (input mem (a + 1) (n - 1)) := by
  obtain ⟨n, rfl⟩ : ∃ m, n = m + 1 := ⟨n - 1, by omega⟩
  rw [input_succ]; rfl

/-! ### The reader -/

/-- Runs the loads and stores of one path, whose bounds follow from what is known. -/
macro "run" : tactic => `(tactic|
  simp -implicitDefEqProofs (disch := bounds) only [some_optK, Nat.add_zero, add_toNat,
    Mem.load8_eq_some, Mem.store32_eq_some, Mem.store64_eq_some, Mem.read8_write32_disjoint])

/-- Memory where the reader wrote what it found, in one of the three orders that LLVM chose. -/
inductive Wrote (mem : Mem) (out : Nat) (behind count : BitVec 32) (value : BitVec 64) : Mem → Prop
  | countFirst : Wrote mem out behind count value
      (((mem.write32 (out + 12) count).write32 (out + 8) behind).write64 out value)
  | behindFirst : Wrote mem out behind count value
      (((mem.write32 (out + 8) behind).write32 (out + 12) count).write64 out value)
  | valueFirst : Wrote mem out behind count value
      (((mem.write64 out value).write32 (out + 12) count).write32 (out + 8) behind)

theorem Finds.nothing {σ : Type} {mem : Mem} {world : World σ} {stack : BitVec 32} {out : Nat}
    (room : out + 16 ≤ mem.size) :
    Finds mem world stack out (.ok [] ⟨mem.write32 (out + 8) 0#32, [.i32 stack], world⟩) none := by
  refine ⟨_, rfl, Mem.EqOutside.write32 _ _ (by omega) (by omega), ?_⟩
  simp -implicitDefEqProofs only [Left, Mem.read32_write32_same (show out + 8 + 4 ≤ mem.size by omega), BitVec.toNat_ofNat, Nat.zero_mod]

theorem Finds.found {σ : Type} {mem after : Mem} {world : World σ} {stack : BitVec 32} {out number : Nat}
    {rest : List Nat} (behind count : BitVec 32) (value : BitVec 64) (wrote : Wrote mem out behind count value after)
    (room : out + 16 ≤ mem.size) (there : behind.toNat ≠ 0) (left : count.toNat = rest.length)
    (same : value.toNat = number) :
    Finds mem world stack out (.ok [] ⟨after, [.i32 stack], world⟩) (some (number, rest)) := by
  refine ⟨after, rfl, ?_, ?_⟩
  · have half (m : Mem) (a : Nat) (v : BitVec 32) (h : out ≤ a) (i : a + 4 ≤ out + 16) :=
      Mem.EqOutside.write32 m v h i
    have whole (m : Mem) := Mem.EqOutside.write64 m value (Nat.le_refl out) (show out + 8 ≤ out + 16 by omega)
    cases wrote
    · exact ((half _ _ _ (by omega) (by omega)).trans (half _ _ _ (by omega) (by omega))).trans (whole _)
    · exact ((half _ _ _ (by omega) (by omega)).trans (half _ _ _ (by omega) (by omega))).trans (whole _)
    · exact ((whole _).trans (half _ _ _ (by omega) (by omega))).trans (half _ _ _ (by omega) (by omega))
  · unfold Left
    cases wrote <;>
      simp -implicitDefEqProofs (disch := bounds) only [Mem.read32_write32_same,
        Mem.read32_write32_disjoint, Mem.read32_write64_disjoint, Mem.read64_write64_same,
        Mem.read64_write32_disjoint] <;> exact ⟨there, same, left⟩

/-- Shows that what a path wrote is what the definition says. -/
macro "found" : tactic => `(tactic| (
  with_reducible refine Finds.found _ _ _ (by with_reducible constructor) (by omega) ?_ ?_ ?_
  · simp -implicitDefEqProofs (disch := omega) only [add_toNat]; omega
  · simp -implicitDefEqProofs only [length_input, BitVec.toNat_add, BitVec.toNat_ofNat]; omega
  · first | refine Eq.trans (Sum.toNat (by sum)) ?_ | skip
    simp -implicitDefEqProofs only [Spec.number, List.foldl, input_behind, List.range, List.range.loop, List.map,
      Nat.reduceAdd,
      BitVec.toNat_setWidth, BitVec.toNat_add, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod]
    omega))

set_option hygiene false in
/-- Follows each path that the conditions allow, and checks what it wrote. -/
macro "paths" : tactic => `(tactic| (
  repeat' first
    | (exfalso; clear apart inside room bit; omega) | (refine Finds.branch ?_ ?_ <;> intro _) | (refine Finds.want ?_ ?_ <;> intro _)
  all_goals (run; first | with_reducible exact Finds.nothing ‹_ + 16 ≤ _› | found)))

set_option maxHeartbeats 2000000 in
theorem reader {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ)
    (stack out at_ count form : BitVec 32) (inside : at_.toNat + count.toNat ≤ mem.size)
    (ends : at_.toNat + count.toNat < 2 ^ 32) (room : out.toNat + 16 ≤ mem.size)
    (apart : at_.toNat + count.toNat ≤ out.toNat ∨ out.toNat + 16 ≤ at_.toNat) :
    Finds mem world stack out.toNat (Wasm.f1 host (fuel + 1) mem world stack out at_ count (form &&& 1#32))
      (if form.toNat % 2 = 0 then Spec.quic (input mem at_.toNat count.toNat)
        else Spec.leadingOnes (input mem at_.toNat count.toNat)) := by
  have bit : (form &&& 1#32).toNat = form.toNat % 2 := by
    rw [BitVec.toNat_and]; exact Nat.and_one_is_mod _
  rw [Wasm.f1.eq_succ, Wasm.f1.n0.eq]
  simp -implicitDefEqProofs only [BitVec.and_assoc, BitVec.and_self]
  simp -implicitDefEqProofs only [Wasm.f1.n1.eq, Wasm.f1.n2.eq, Wasm.f1.n4.eq, Wasm.f1.n5.eq, Wasm.f1.n6.eq, Wasm.f1.n7.eq, Wasm.f1.n8.eq,
    Wasm.f1.n9.eq, Wasm.f1.n10.eq, Wasm.f1.n11.eq, Wasm.f1.n12.eq, Wasm.f1.n13.eq, Wasm.f1.n14.eq, Wasm.f1.n15.eq,
    Wasm.f1.n16.eq, unless_zero]
  simp -implicitDefEqProofs only [eq_iff, ult_iff, ule_iff, positive, positive', differs, bit, BitVec.toNat_ofNat,
    BitVec.toNat_setWidth, Nat.reducePow, Nat.reduceMod]
  by_cases none : count.toNat = 0
  · simp -implicitDefEqProofs only [none, ite_true, ite_self, show input mem at_.toNat 0 = [] from rfl, Spec.quic, Spec.leadingOnes]
    run
    exact Finds.nothing room
  rw [quic_input _ _ _ (by omega), leadingOnes_input _ _ _ (by omega), Mem.load8_eq_some (by omega)]
  simp -implicitDefEqProofs only [some_optK, Nat.add_zero, take_input]
  have byte := (mem.read8 at_.toNat).isLt
  have pair := seven (mem.read8 at_.toNat)
  have extended : (BitVec.signExtend 32 (mem.read8 at_.toNat)).toNat
      = (mem.read8 at_.toNat).toNat + (mem.read8 at_.toNat).toNat / 128 * 4294967040 := by
    have := sign (mem.read8 at_.toNat); omega
  by_cases quic : form.toNat % 2 = 0
  · have cases : (mem.read8 at_.toNat).toNat / 64 = 0 ∨ (mem.read8 at_.toNat).toNat / 64 = 1
      ∨ (mem.read8 at_.toNat).toNat / 64 = 2 ∨ (mem.read8 at_.toNat).toNat / 64 = 3 := by omega
    simp only [ite_eq_left quic]
    rcases cases with it | it | it | it <;> simp -implicitDefEqProofs only [it, Nat.reducePow, Nat.reduceSub] <;> paths
  · simp only [ite_eq_right quic]
    rcases ones_cases (mem.read8 at_.toNat) with ⟨it, _⟩ | ⟨it, _⟩ | ⟨it, _⟩ | ⟨it, _⟩ | ⟨it, _⟩ | ⟨it, _⟩ | ⟨it, _⟩
        | ⟨it, _⟩ | ⟨it, _⟩ <;>
      simp -implicitDefEqProofs only [it, Nat.reducePow, Nat.reduceSub] <;> paths

/-! ### The exports -/

/-- The reader, on what an export passes it, against the definition of all of the export's input. -/
theorem reads {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack at_ count : BitVec 32)
    (allowed : Allowed mem stack at_ count) (some : count.toNat ≠ 0) :
    Finds mem world (stack - 16#32) (stack.toNat - 16)
      (Wasm.f1 host (fuel + 1) mem world (stack - 16#32) (stack - 16#32) (at_ + 1#32) (count + 4294967295#32)
        (BitVec.setWidth 32 (mem.read8 at_.toNat) &&& 1#32))
      (Spec.read (input mem at_.toNat count.toNat)) := by
  obtain ⟨inside, ends, room, stacked, apart⟩ := allowed
  have := stack.isLt
  have out : (stack - 16#32).toNat = stack.toNat - 16 := by
    rw [BitVec.toNat_sub, BitVec.toNat_ofNat]; omega
  have next : (at_ + 1#32).toNat = at_.toNat + 1 := add_toNat _ _ (by omega)
  have less : (count + 4294967295#32).toNat = count.toNat - 1 := by
    rw [BitVec.toNat_add, BitVec.toNat_ofNat]; omega
  have form : (BitVec.setWidth 32 (mem.read8 at_.toNat)).toNat = (mem.read8 at_.toNat).toNat := by
    rw [BitVec.toNat_setWidth]; have := (mem.read8 at_.toNat).isLt; omega
  have found := reader host fuel mem world (stack - 16#32) (stack - 16#32) (at_ + 1#32) (count + 4294967295#32)
    (BitVec.setWidth 32 (mem.read8 at_.toNat)) (by omega) (by omega) (by omega) (by omega)
  rw [out, next, less, form] at found
  rw [show count.toNat = count.toNat - 1 + 1 by omega, input_succ]
  exact found

theorem value_correct : Returns "value" Spec.value := by
  intro σ host fuel mem world stack at_ count allowed
  have exported : Wasm.module.exports.find? (fun it => it.kind == 0 && it.name == "value".toList.map Char.toNat)
      = some ⟨"value".toList.map Char.toNat, 0, 3⟩ := by decide
  have run : call host (fuel + 2) Wasm.bytes "value" [.i32 at_, .i32 count] ⟨mem, [.i32 stack], world⟩
      = some (Wasm.f3 host (fuel + 2) mem world stack at_ count) := by
    unfold call; rw [Wasm.decode_eq, Option.bind_eq_bind, Option.bind_some, exported]; rfl
  have back : stack - 16#32 + 16#32 = stack := BitVec.sub_add_cancel _ _
  rw [run, Wasm.f3.eq_succ, Wasm.f3.n0.eq, if_zero]
  by_cases empty : count.toNat = 0
  · rw [ite_eq_left empty, Wasm.f3.n2.eq, back, empty]
    exact ⟨0#64, mem, rfl, rfl, Mem.EqOn.refl _ _⟩
  obtain ⟨after, got, same, left⟩ := reads host fuel mem world stack at_ count allowed empty
  obtain ⟨inside, ends, room, stacked, apart⟩ := allowed
  have size := same.size
  have out : (stack - 16#32).toNat = stack.toNat - 16 := by
    have := stack.isLt; rw [BitVec.toNat_sub, BitVec.toNat_ofNat]; omega
  rw [ite_eq_right empty, Wasm.f3.n1.eq, unless_zero, ite_eq_right (by rw [eq_iff, BitVec.toNat_ofNat]; omega),
    Nat.add_zero, Mem.load8_eq_some (by omega), some_optK, got, returned, out, Nat.add_zero,
    Mem.load64_eq_some (by omega), some_optK, Mem.load32_eq_some (by omega), some_optK, Wasm.f3.n2.eq, back, if_zero]
  refine ⟨_, after, rfl, ?_, by rwa [show stack.toNat - 16 + 16 = stack.toNat by omega] at same⟩
  unfold Spec.value
  cases it : Spec.read (input mem at_.toNat count.toNat) with
  | none => rw [it] at left; rw [ite_eq_left (show (after.read32 (stack.toNat - 16 + 8)).toNat = 0 from left)]; rfl
  | some found => rw [it] at left; rw [ite_eq_right left.1]; exact left.2.1

theorem rest_correct : Returns "rest" Spec.rest := by
  intro σ host fuel mem world stack at_ count allowed
  have exported : Wasm.module.exports.find? (fun it => it.kind == 0 && it.name == "rest".toList.map Char.toNat)
      = some ⟨"rest".toList.map Char.toNat, 0, 0⟩ := by decide
  have run : call host (fuel + 2) Wasm.bytes "rest" [.i32 at_, .i32 count] ⟨mem, [.i32 stack], world⟩
      = some (Wasm.f0 host (fuel + 2) mem world stack at_ count) := by
    unfold call; rw [Wasm.decode_eq, Option.bind_eq_bind, Option.bind_some, exported]; rfl
  have back : stack - 16#32 + 16#32 = stack := BitVec.sub_add_cancel _ _
  rw [run, Wasm.f0.eq_succ, Wasm.f0.n0.eq, if_zero]
  by_cases empty : count.toNat = 0
  · rw [ite_eq_left empty, Wasm.f0.n2.eq, back, empty]
    exact ⟨0#64, mem, rfl, rfl, Mem.EqOn.refl _ _⟩
  obtain ⟨after, got, same, left⟩ := reads host fuel mem world stack at_ count allowed empty
  obtain ⟨inside, ends, room, stacked, apart⟩ := allowed
  have size := same.size
  have out : (stack - 16#32).toNat = stack.toNat - 16 := by
    have := stack.isLt; rw [BitVec.toNat_sub, BitVec.toNat_ofNat]; omega
  rw [ite_eq_right empty, Wasm.f0.n1.eq, unless_zero, ite_eq_right (by rw [eq_iff, BitVec.toNat_ofNat]; omega),
    Nat.add_zero, Mem.load8_eq_some (by omega), some_optK, got, returned, out,
    Mem.load32_eq_some (by omega), some_optK, Mem.load32_eq_some (by omega), some_optK, Wasm.f0.n2.eq, back, if_zero]
  refine ⟨_, after, rfl, ?_, by rwa [show stack.toNat - 16 + 16 = stack.toNat by omega] at same⟩
  unfold Spec.rest
  cases it : Spec.read (input mem at_.toNat count.toNat) with
  | none => rw [it] at left; rw [ite_eq_left (show (after.read32 (stack.toNat - 16 + 8)).toNat = 0 from left)]; rfl
  | some found =>
    rw [it] at left
    rw [ite_eq_right left.1, BitVec.toNat_add, BitVec.toNat_setWidth, left.2.2]
    have := left.2.2; have := (after.read32 (stack.toNat - 16 + 12)).isLt
    simp only [BitVec.toNat_ofNat]; omega

/-- The module exports no other function, so none of them traps. -/
theorem only : (Wasm.module.exports.filter (·.kind == 0)).map (·.name) = ["rest", "value"].map (·.toList.map Char.toNat) := by
  decide

/-- A new instance keeps the promises about the stack, for any input above it, in the memory that it starts with. -/
theorem fresh : Wasm.module.globals = [⟨.i32, true, .i32Const 1048576#32 ;; .nil⟩]
    ∧ Wasm.module.mems.map (·.min) = [17]
    ∧ ∀ (mem : Mem) (at_ count : BitVec 32), mem.size = 17 * Mem.pageSize → 1048576 ≤ at_.toNat →
      at_.toNat + count.toNat ≤ mem.size → Allowed mem 1048576#32 at_ count := by
  refine ⟨by decide, by decide, fun mem at_ count size above inside => ?_⟩
  have : (1048576#32).toNat = 1048576 := by decide
  constructor <;> simp only [size, Mem.pageSize, this] at * <;> omega

end Varint

#print axioms Varint.value_correct
#print axioms Varint.rest_correct
#print axioms Varint.only
#print axioms Varint.fresh
