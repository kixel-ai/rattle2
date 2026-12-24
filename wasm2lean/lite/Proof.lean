import Reader

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Lite

/-! ### The version, as the code numbers it from 0 -/

def index (v : BitVec 32) : BitVec 32 :=
  bif I32.isZero (I32.ofBool (((bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) &&& 255#32) == 8#32)) then
    (bif I32.isZero (I32.ofBool (BitVec.ult ((bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) &&& 255#32) 8#32))
      then 4294967295#32 else (bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) + 4294967295#32)
  else 7#32

theorem index_eq (v : BitVec 32) :
    (bif I32.isZero (I32.ofBool (((bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) &&& 255#32) == 8#32)) then
    (bif I32.isZero (I32.ofBool (BitVec.ult ((bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) &&& 255#32) 8#32))
      then 4294967295#32 else (bif I32.isZero (I32.ofBool (BitVec.ult 255#32 v)) then v else 0#32) + 4294967295#32)
  else 7#32) = index v := rfl

theorem index_toNat (v : BitVec 32) :
    (1 ≤ v.toNat ∧ v.toNat ≤ 8 ∧ (index v &&& 255#32).toNat = v.toNat - 1)
      ∨ ((v.toNat = 0 ∨ 8 < v.toNat) ∧ (index v &&& 255#32).toNat = 255) := by
  have low (x : BitVec 32) : (x &&& 255#32).toNat = x.toNat % 256 := by
    rw [BitVec.toNat_and, show (255#32).toNat = 2 ^ 8 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]
  rw [low]
  unfold index
  simp only [unless_zero, eq_iff, ult_iff, low]
  have := v.isLt
  by_cases large : (255#32).toNat < v.toNat
  · simp only [large, ite_true]
    right; exact ⟨by rw [show (255#32).toNat = 255 by decide] at large; omega, by decide⟩
  · simp only [large, ite_false]
    rw [show (255#32).toNat = 255 by decide] at large
    simp only [show (8#32).toNat = 8 by decide]
    by_cases last : v.toNat % 256 = 8
    · rw [ite_eq_left last]; left; exact ⟨by omega, by omega, by rw [show (7#32).toNat = 7 by decide]; omega⟩
    · rw [ite_eq_right last]
      by_cases less : v.toNat % 256 < 8
      · rw [ite_eq_left less]
        by_cases zero : v.toNat = 0
        · right; exact ⟨.inl zero, by place⟩
        · left; exact ⟨by omega, by omega, by place⟩
      · rw [ite_eq_right less]; right; exact ⟨by omega, by decide⟩

theorem flag_byte (x y : BitVec 32) : (BitVec.setWidth 8 (I32.ofBool (BitVec.ult x y))).toNat = if x.toNat < y.toNat then 1 else 0 := by
  have := ult_iff x y
  cases h : BitVec.ult x y <;> rw [h] at this <;> simp only [← this] <;> rfl

theorem flag_word (x y : BitVec 32) : (I32.ofBool (BitVec.ult x y)).toNat = if x.toNat < y.toNat then 1 else 0 := by
  have := ult_iff x y
  cases h : BitVec.ult x y <;> rw [h] at this <;> simp only [← this] <;> rfl

theorem form_eq (version flag : Nat) (is : flag = if version ≤ 6 then 0 else 1) (bytes : List Nat) :
    Spec.varint version bytes = form flag bytes := by
  subst is; unfold Spec.varint form; by_cases h : version ≤ 6 <;> simp [h]

/-- `Spec.group`, one varint after another. -/
theorem group_eq (version flag count : Nat) (is : flag = if version ≤ 6 then 0 else 1) (known : 1 ≤ version ∧ version ≤ 8) (bytes : List Nat) :
    (Spec.group version bytes).map (groupNumbers count) = match form flag bytes with
      | none => none
      | some (subscribe, rest) => match form flag rest with
        | none => none
        | some (key, rest) =>
          if version < 6 then some [subscribe, key, 0, count - rest.length]
          else match form flag rest with
            | none => none
            | some (frameStart, rest) => some [subscribe, key, frameStart, count - rest.length] := by
  unfold Spec.group
  rw [ite_eq_right (by omega)]
  simp only [Spec.varints, form_eq _ _ is]
  cases form flag bytes with
  | none => simp
  | some read =>
    dsimp only
    cases form flag read.2 with
    | none => simp
    | some read2 =>
      dsimp only
      by_cases early : version < 6
      · simp [early, groupNumbers]
      · simp only [early, ite_false]
        cases form flag read2.2 with
        | none => simp
        | some read3 => simp [groupNumbers]

/-- `Spec.datagram`, one varint after another. -/
theorem datagram_eq (version flag count : Nat) (is : flag = if version ≤ 6 then 0 else 1) (known : 5 ≤ version ∧ version ≤ 8) (bytes : List Nat) :
    (Spec.datagram version bytes).map (datagramNumbers count) =
      if version < 7 then
        match form flag bytes with
        | none => none
        | some (subscribe, rest) => match form flag rest with
          | none => none
          | some (sequence, rest) => match form flag rest with
            | none => none
            | some (timestamp, rest) => some [subscribe, 1, sequence, timestamp, count - rest.length]
      else
        match form flag bytes with
        | none => none
        | some (type, rest) =>
          if type ≠ 0 then none else
          match form flag rest with
          | none => none
          | some (subscribe, rest) => match form flag rest with
            | none => none
            | some (timestamp, rest) => some [subscribe, 0, 0, timestamp, count - rest.length] := by
  unfold Spec.datagram
  rw [ite_eq_right (by omega)]
  simp only [Spec.varints, form_eq _ _ is]
  by_cases early : version < 7 <;> simp only [early, ite_true, ite_false]
  all_goals
    cases form flag bytes with
    | none => simp
    | some read =>
      dsimp only
      cases form flag read.2 with
      | none => simp
      | some read2 =>
        dsimp only
        cases form flag read2.2 with
        | none => simp
        | some read3 => by_cases type : read.1 = 0 <;> simp [datagramNumbers, type]

/-! ### The next varint of a header -/

/-- Everything but the frame on the stack. -/
abbrev Else (f : Nat) : Nat → Prop := fun x => x < f ∨ f + 48 ≤ x

theorem more {σ : Type} (host : Host σ) (fuel : Nat) (mem stored : Mem) (world : World σ) (f : BitVec 32) (count flag a n : Nat)
    (same : Mem.EqOn (Else f.toNat) mem stored) (at_ : At stored (f.toNat + 12) count flag a n) (flags : flag < 2) (some_ : 0 < a)
    (inside : a + n ≤ mem.size) (ends : a + n < 2 ^ 32) (whole : n ≤ count) (frame : f.toNat + 48 ≤ mem.size)
    (small : f.toNat + 48 < 2 ^ 32) (apart : a + n ≤ f.toNat ∨ f.toNat + 48 ≤ a) :
    Runs (Wasm.f1 host (fuel + 1) stored world f (f + 32#32) (f + 12#32)) f world fun values after => values = []
      ∧ Mem.EqOn (Else f.toNat) mem after
      ∧ Got mem after (f.toNat + 32) (f.toNat + 12) count flag a n (form flag (input mem a n)) := by
  have at12 : (f + 12#32).toNat = f.toNat + 12 := by place
  have at32 : (f + 32#32).toNat = f.toNat + 32 := by place
  have size := same.size
  have ran := varint host fuel stored world f (f + 32#32) (f + 12#32) count flag a n (by rw [at12]; exact at_) flags some_ (by omega) ends
    whole (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
  rw [at12, at32] at ran
  refine ran.weaken fun values after h => ⟨h.1, same.trans (h.2.1.mono ?_), h.2.2.of same ?_⟩
  · intro x h; omega
  · intro i less; omega

/-- What an export returns and leaves. -/
def Said (after : Mem) (out : Nat) (values : List Value) : Option (List Nat) → Prop
  | some numbers => values = [.i32 1#32] ∧ Holds after out numbers
  | none => values = [.i32 0#32]

/-- Reads the next varint as `more` says, which gives the memory, and what is known of it, these names. -/
macro "reads" next:term " with " last:ident ", " same:ident ", " got:ident : tactic => `(tactic| (
  refine Runs.call ($next (by first | assumption | kept) (by first | assumption | (constructor <;> ((try simp -implicitDefEqProofs only [Nat.add_assoc, Nat.reduceAdd]); (try looked); first | done | place)))
    (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)) (fun _ _ h => h.1) ?_
  rintro $last:ident ⟨-, $same:ident, $got:ident⟩
  have size_ := Mem.EqOn.size $same:ident))

set_option maxHeartbeats 4000000 in
theorem group {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack version at_ count out : BitVec 32)
    (allowed : Allowed 4 mem stack at_ count out) :
    Runs (Wasm.f2 host (fuel + 2) mem world stack version at_ count out) stack world fun values after =>
      Said after out.toNat values ((Spec.group version.toNat (input mem at_.toNat count.toNat)).map (groupNumbers (input mem at_.toNat count.toNat).length))
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 4 ≤ a)) mem after := by
  obtain ⟨some_, inside, ends, room, small, deep, stacked, apart, apartOut⟩ := allowed
  obtain ⟨f, is⟩ : ∃ f, f = stack - 48#32 := ⟨_, rfl⟩
  have back : f + 48#32 = stack := by rw [is, BitVec.sub_add_cancel]
  have frame : f.toNat + 48 = stack.toNat := by rw [is]; place
  have bound := stack.isLt
  rw [Wasm.f2.eq_succ, Wasm.f2.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f2.n1.eq, Wasm.f2.n2.eq, Wasm.f2.n3.eq, Wasm.f2.n4.eq, index_eq, ← is, back]
  numbers
  have flagged := flag_byte 5#32 (index version &&& 255#32)
  have versions := index_toNat version
  repeat' step
  · refine Runs.ok ⟨?_, by kept⟩
    rw [Spec.group, ite_eq_left (by omega)]; rfl
  obtain ⟨flag, is_flag⟩ : ∃ flag, flag = if version.toNat ≤ 6 then 0 else 1 := ⟨_, rfl⟩
  have flags : flag < 2 ∧ (BitVec.setWidth 8 (I32.ofBool (BitVec.ult 5#32 (index version &&& 255#32)))).toNat = flag := by
    rw [flagged, is_flag, show (5#32).toNat = 5 by decide]
    by_cases h : version.toNat ≤ 6
    · rw [ite_eq_left h, ite_eq_right (by omega)]; decide
    · rw [ite_eq_right h, ite_eq_left (by omega)]; decide
  rw [group_eq _ _ _ is_flag (by omega), length_input]
  reads more host fuel mem _ world f count.toNat flag at_.toNat count.toNat with first, same1, got
  cases told : form flag (input mem at_.toNat count.toNat) with
  | none =>
    rw [told] at got; simp only [Got] at got
    repeat' step
    exact Runs.ok ⟨rfl, same1.mono (by intro x h; omega)⟩
  | some read =>
  obtain ⟨subscribe, rest⟩ := read
  rw [told] at got; obtain ⟨tag1, value1, k1, le1, rfl, left1⟩ := got
  dsimp only
  repeat' step
  reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1) (count.toNat - k1) with second, same2, got
  cases told : form flag (input mem (at_.toNat + k1) (count.toNat - k1)) with
  | none =>
    rw [told] at got; simp only [Got] at got
    repeat' step
    exact Runs.ok ⟨rfl, same2.mono (by intro x h; omega)⟩
  | some read =>
  obtain ⟨key, rest⟩ := read
  rw [told] at got; obtain ⟨tag2, value2, k2, le2, rfl, left2⟩ := got
  dsimp only
  have rest2 := left2.left; have whole2 := left2.whole
  simp only [Nat.add_assoc, Nat.reduceAdd] at rest2 whole2 value1 value2
  repeat' step
  · rw [ite_eq_right (by omega)]
    reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1 + k2) (count.toNat - k1 - k2) with third, same3, got
    cases told : form flag (input mem (at_.toNat + k1 + k2) (count.toNat - k1 - k2)) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      exact Runs.ok ⟨rfl, same3.mono (by intro x h; omega)⟩
    | some read =>
      obtain ⟨start, rest⟩ := read
      rw [told] at got; obtain ⟨tag3, value3, k3, le3, rfl, left3⟩ := got
      have rest3 := left3.left; have whole3 := left3.whole
      simp only [Nat.add_assoc, Nat.reduceAdd] at rest3 whole3 value3
      dsimp only
      repeat' step
      replace same3 := same3.mono (Q := fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 4 ≤ a)) (by intro x h; omega)
      refine Runs.ok ⟨⟨rfl, ?_⟩, by kept⟩
      rw [length_input]
      holds
  · rw [ite_eq_left (by omega)]
    replace same2 := same2.mono (Q := fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 4 ≤ a)) (by intro x h; omega)
    refine Runs.ok ⟨⟨rfl, ?_⟩, by kept⟩
    rw [length_input]
    holds

set_option maxHeartbeats 4000000 in
theorem datagram {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (stack version at_ count out : BitVec 32)
    (allowed : Allowed 5 mem stack at_ count out) :
    Runs (Wasm.f0 host (fuel + 2) mem world stack version at_ count out) stack world fun values after =>
      Said after out.toNat values ((Spec.datagram version.toNat (input mem at_.toNat count.toNat)).map (datagramNumbers (input mem at_.toNat count.toNat).length))
      ∧ Mem.EqOn (fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 5 ≤ a)) mem after := by
  obtain ⟨some_, inside, ends, room, small, deep, stacked, apart, apartOut⟩ := allowed
  obtain ⟨f, is⟩ : ∃ f, f = stack - 48#32 := ⟨_, rfl⟩
  have back : f + 48#32 = stack := by rw [is, BitVec.sub_add_cancel]
  have frame : f.toNat + 48 = stack.toNat := by rw [is]; place
  have bound := stack.isLt
  rw [Wasm.f0.eq_succ, Wasm.f0.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f0.n1.eq, Wasm.f0.n2.eq, Wasm.f0.n3.eq, index_eq, ← is, back]
  numbers
  have flagged := flag_byte 5#32 (index version &&& 255#32)
  have versions := index_toNat version
  by_cases early : version.toNat < 5 ∨ 8 < version.toNat
  · rw [Spec.datagram, ite_eq_left early]
    repeat' step
    all_goals exact Runs.ok ⟨rfl, by kept⟩
  obtain ⟨flag, is_flag⟩ : ∃ flag, flag = if version.toNat ≤ 6 then 0 else 1 := ⟨_, rfl⟩
  have flags : flag < 2 ∧ (BitVec.setWidth 8 (I32.ofBool (BitVec.ult 5#32 (index version &&& 255#32)))).toNat = flag := by
    rw [flagged, is_flag, show (5#32).toNat = 5 by decide]
    by_cases h : version.toNat ≤ 6
    · rw [ite_eq_left h, ite_eq_right (by omega)]; decide
    · rw [ite_eq_right h, ite_eq_left (by omega)]; decide
  rw [datagram_eq _ _ _ is_flag (by omega), length_input]
  by_cases typed : version.toNat < 7
  · rw [ite_eq_left typed]
    repeat' step
    reads more host fuel mem _ world f count.toNat flag (at_.toNat) (count.toNat) with first, same1, got
    cases told : form flag (input mem (at_.toNat) (count.toNat)) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      exact Runs.ok ⟨rfl, same1.mono (by intro x h; omega)⟩
    | some read =>
    obtain ⟨subscribe, rest⟩ := read
    rw [told] at got; obtain ⟨tag1, value1, k1, le1, rfl, left1⟩ := got
    simp only [Nat.add_assoc, Nat.reduceAdd] at value1
    dsimp only
    repeat' step
    reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1) (count.toNat - k1) with second, same2, got
    cases told : form flag (input mem (at_.toNat + k1) (count.toNat - k1)) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      exact Runs.ok ⟨rfl, same2.mono (by intro x h; omega)⟩
    | some read =>
    obtain ⟨sequence, rest⟩ := read
    rw [told] at got; obtain ⟨tag2, value2, k2, le2, rfl, left2⟩ := got
    simp only [Nat.add_assoc, Nat.reduceAdd] at value2
    dsimp only
    repeat' step
    reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1 + k2) (count.toNat - k1 - k2) with third, same3, got
    cases told : form flag (input mem (at_.toNat + k1 + k2) (count.toNat - k1 - k2)) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      exact Runs.ok ⟨rfl, same3.mono (by intro x h; omega)⟩
    | some read =>
    obtain ⟨timestamp, rest⟩ := read
    rw [told] at got; obtain ⟨tag3, value3, k3, le3, rfl, left3⟩ := got
    simp only [Nat.add_assoc, Nat.reduceAdd] at value3
    dsimp only
    have rest3 := left3.left
    simp only [Nat.add_assoc, Nat.reduceAdd] at rest3
    repeat' step
    replace same3 := same3.mono (Q := fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 5 ≤ a)) (by intro x h; omega)
    refine Runs.ok ⟨⟨rfl, ?_⟩, by kept⟩
    rw [length_input, ite_eq_right (show ¬count.toNat < (count - third.read32 (f.toNat + 16)).toNat by place)]
    have has := flag_word (index version &&& 255#32) 6#32
    rw [show (6#32).toNat = 6 by decide, ite_eq_left (by omega)] at has
    holds
  · rw [ite_eq_right typed]
    repeat' step
    reads more host fuel mem _ world f count.toNat flag (at_.toNat) (count.toNat) with first, same1, got
    cases told : form flag (input mem (at_.toNat) (count.toNat)) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      exact Runs.ok ⟨rfl, same1.mono (by intro x h; omega)⟩
    | some read =>
    obtain ⟨type, rest⟩ := read
    rw [told] at got; obtain ⟨tag1, value1, k1, le1, rfl, left1⟩ := got
    simp only [Nat.add_assoc, Nat.reduceAdd] at value1
    dsimp only
    by_cases zero : type = 0
    · rw [ite_eq_right (by omega)]
      repeat' step
      reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1) (count.toNat - k1) with second, same2, got
      cases told : form flag (input mem (at_.toNat + k1) (count.toNat - k1)) with
      | none =>
        rw [told] at got; simp only [Got] at got
        repeat' step
        exact Runs.ok ⟨rfl, same2.mono (by intro x h; omega)⟩
      | some read =>
      obtain ⟨subscribe, rest⟩ := read
      rw [told] at got; obtain ⟨tag2, value2, k2, le2, rfl, left2⟩ := got
      simp only [Nat.add_assoc, Nat.reduceAdd] at value2
      dsimp only
      repeat' step
      reads more host fuel mem _ world f count.toNat flag (at_.toNat + k1 + k2) (count.toNat - k1 - k2) with third, same3, got
      cases told : form flag (input mem (at_.toNat + k1 + k2) (count.toNat - k1 - k2)) with
      | none =>
        rw [told] at got; simp only [Got] at got
        repeat' step
        exact Runs.ok ⟨rfl, same3.mono (by intro x h; omega)⟩
      | some read =>
      obtain ⟨timestamp, rest⟩ := read
      rw [told] at got; obtain ⟨tag3, value3, k3, le3, rfl, left3⟩ := got
      simp only [Nat.add_assoc, Nat.reduceAdd] at value3
      dsimp only
      have rest3 := left3.left
      simp only [Nat.add_assoc, Nat.reduceAdd] at rest3
      repeat' step
      replace same3 := same3.mono (Q := fun a => (a < stack.toNat - 48 ∨ stack.toNat ≤ a) ∧ (a < out.toNat ∨ out.toNat + 8 * 5 ≤ a)) (by intro x h; omega)
      refine Runs.ok ⟨⟨rfl, ?_⟩, by kept⟩
      rw [length_input, ite_eq_right (show ¬count.toNat < (count - third.read32 (f.toNat + 16)).toNat by place)]
      have has := flag_word (index version &&& 255#32) 6#32
      rw [show (6#32).toNat = 6 by decide, ite_eq_right (by omega)] at has
      holds
    · rw [ite_eq_left zero]
      repeat' step
      exact Runs.ok ⟨rfl, same1.mono (by intro x h; omega)⟩

theorem group_reads : GroupReads := by
  intro σ host fuel mem world stack version at_ count out allowed
  obtain ⟨values, after, same, said, kept_⟩ := group host fuel mem world stack version at_ count out allowed
  have called : call host (fuel + 2) Wasm.bytes "group" [.i32 version, .i32 at_, .i32 count, .i32 out] ⟨mem, [.i32 stack], world⟩
      = some (.ok values ⟨after, [.i32 stack], world⟩) := by
    rw [call_eq Wasm.decode_eq (show _ = some ⟨"group".toList.map Char.toNat, 0, 2⟩ by decide)]
    exact congrArg some same
  dsimp only
  cases is : (Spec.group version.toNat (input mem at_.toNat count.toNat)).map (groupNumbers (input mem at_.toNat count.toNat).length) with
  | none =>
    rw [is] at said; obtain rfl : values = _ := said
    exact ⟨0#32, after, called, rfl, kept_⟩
  | some them =>
    rw [is] at said; obtain ⟨rfl, holds_⟩ := said
    exact ⟨1#32, after, called, ⟨rfl, holds_⟩, kept_⟩

theorem datagram_reads : DatagramReads := by
  intro σ host fuel mem world stack version at_ count out allowed
  obtain ⟨values, after, same, said, kept_⟩ := datagram host fuel mem world stack version at_ count out allowed
  have called : call host (fuel + 2) Wasm.bytes "datagram" [.i32 version, .i32 at_, .i32 count, .i32 out] ⟨mem, [.i32 stack], world⟩
      = some (.ok values ⟨after, [.i32 stack], world⟩) := by
    rw [call_eq Wasm.decode_eq (show _ = some ⟨"datagram".toList.map Char.toNat, 0, 0⟩ by decide)]
    exact congrArg some same
  dsimp only
  cases is : (Spec.datagram version.toNat (input mem at_.toNat count.toNat)).map (datagramNumbers (input mem at_.toNat count.toNat).length) with
  | none =>
    rw [is] at said; obtain rfl : values = _ := said
    exact ⟨0#32, after, called, rfl, kept_⟩
  | some them =>
    rw [is] at said; obtain ⟨rfl, holds_⟩ := said
    exact ⟨1#32, after, called, ⟨rfl, holds_⟩, kept_⟩

/-- The module exports no other function, so none of them traps. -/
theorem only : (Wasm.module.exports.filter (·.kind == 0)).map (·.name) = ["datagram", "group"].map (·.toList.map Char.toNat) := by decide

/-- A new instance keeps the promises about the stack, for any input and numbers above it, in the memory that it starts with. -/
theorem fresh : Wasm.module.globals = [⟨.i32, true, .i32Const 1048576#32 ;; .nil⟩]
    ∧ Wasm.module.mems.map (·.min) = [17]
    ∧ ∀ (numbers : Nat) (mem : Mem) (at_ count out : BitVec 32), mem.size = 17 * Mem.pageSize → 1048576 ≤ at_.toNat →
      at_.toNat + count.toNat ≤ mem.size → 1048576 ≤ out.toNat → out.toNat + 8 * numbers ≤ mem.size →
      Allowed numbers mem 1048576#32 at_ count out := by
  refine ⟨by decide, by decide, fun numbers mem at_ count out size above inside aboveOut room => ?_⟩
  have : (1048576#32).toNat = 1048576 := by decide
  constructor <;> simp only [size, Mem.pageSize, this] at * <;> omega

end Lite

#print axioms Lite.group_reads
#print axioms Lite.datagram_reads
#print axioms Lite.only
#print axioms Lite.fresh
