import Reader

/-! How the header's proof reads what only version 1 has: `f2` of the module. -/

open Wasm2Lean Leaf
set_option linter.unusedSimpArgs false

namespace Packet

/-- What reading a header's kind leaves: a tag, which is 255 if there was one, the kind with its numbers, and the reader
behind them. -/
def Told (mem after : Mem) (out r a n : Nat) : Option (Spec.Kind × List Nat) → Prop
  | none => (after.read8 out).toNat ≠ 255
  | some (kind, rest) => (after.read8 out).toNat = 255
    ∧ (match kind with
      | .initial token length => (after.read8 (out + 8)).toNat = 0 ∧ (after.read32 (out + 24)).toNat = token.start
        ∧ (after.read32 (out + 28)).toNat = token.length ∧ (after.read64 (out + 16)).toNat = length
      | .zeroRtt => (after.read8 (out + 8)).toNat = 1
      | .handshake length => (after.read8 (out + 8)).toNat = 2 ∧ (after.read64 (out + 16)).toNat = length
      | .retry => (after.read8 (out + 8)).toNat = 3
      | _ => False)
    ∧ Behind mem after r a n rest

theorem Told.of {P : Nat → Prop} {mem stored after : Mem} {out r a n size first : Nat} (same : Mem.EqOn P mem stored)
    (there : ∀ i, i < n → P (a + i)) (h : Told stored after out r a n (Spec.ofType size first (input stored a n))) :
    Told mem after out r a n (Spec.ofType size first (input mem a n)) := by
  rw [input_kept same a n there] at h
  revert h; cases Spec.ofType size first (input mem a n) with
  | none => exact id
  | some => exact fun h => ⟨h.1, h.2.1, h.2.2.of same there⟩

/-- How LLVM keeps a length that may not fit in 32 bits: above a flag that says that it doesn't. -/
def held (x : BitVec 64) : BitVec 64 := bif I32.isZero (I32.ofBool (BitVec.ult x 4294967296#64)) then 513#64 else I64.shl x 32#64

theorem held_eq (x : BitVec 64) :
    (bif I32.isZero (I32.ofBool (BitVec.ult x 4294967296#64)) then 513#64 else I64.shl x 32#64) = held x := rfl

theorem held_big {x : BitVec 64} (h : ¬x.toNat < 2 ^ 32) : (BitVec.setWidth 32 (held x) &&& 1#32).toNat = 1 := by
  rw [held, unless_zero, ite_eq_right (by rw [ult_iff]; simpa using h)]; decide

theorem held_small {x : BitVec 64} (h : x.toNat < 2 ^ 32) : held x = I64.shl x 32#64 := by
  rw [held, unless_zero, ite_eq_left (by rw [ult_iff]; simpa using h)]

theorem held_flag {x : BitVec 64} (h : x.toNat < 2 ^ 32) : (BitVec.setWidth 32 (held x) &&& 1#32).toNat = 0 := by
  rw [held_small h, BitVec.toNat_and, BitVec.toNat_setWidth, ((Sum.all x).top 32#64 (by decide)).toNat,
    show (32#64).toNat = 32 by decide, show (1#32).toNat = 2 ^ 1 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]
  omega

theorem held_length {x : BitVec 64} (h : x.toNat < 2 ^ 32) : (I64.shrU (held x) 32#64).toNat = x.toNat := by
  rw [held_small h, (((Sum.all x).top 32#64 (by decide)).shr 32#64 (by decide)).toNat, show (32#64).toNat = 32 by decide]
  omega

/-- The two bits of the type. -/
theorem type_bits (x : BitVec 32) : (I32.shrU x 4#32 &&& 3#32).toNat = x.toNat / 16 % 4 := by
  rw [BitVec.toNat_and, show (3#32).toNat = 2 ^ 2 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod, I32.shrU,
    BitVec.ushiftRight_eq', BitVec.toNat_ushiftRight, show (4#32 &&& 31#32).toNat = 4 by decide, Nat.shiftRight_eq_div_pow]

set_option maxHeartbeats 2000000 in
theorem kind {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ) (g out r size first : BitVec 32)
    (a n : Nat) (at_ : At mem r.toNat a n) (some_ : 0 < a) (inside : a + n ≤ mem.size) (ends : a + n < 2 ^ 32)
    (whole : n ≤ size.toNat) (reader : r.toNat + 8 ≤ mem.size) (room : out.toNat + 32 ≤ mem.size)
    (small : r.toNat + 8 < 2 ^ 32) (deep : 16 ≤ g.toNat) (stack : g.toNat ≤ mem.size) (above : g.toNat ≤ r.toNat ∧ g.toNat ≤ out.toNat)
    (apart : out.toNat + 32 ≤ r.toNat ∨ r.toNat + 8 ≤ out.toNat)
    (apartR : a + n ≤ r.toNat ∨ r.toNat + 8 ≤ a) (apartO : a + n ≤ out.toNat ∨ out.toNat + 32 ≤ a)
    (apartG : a + n ≤ g.toNat - 16 ∨ g.toNat ≤ a) :
    Runs (Wasm.f2 host (fuel + 2) mem world g out r size first) g world fun values after => values = []
      ∧ Mem.EqOn (fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x) ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) mem after
      ∧ Told mem after out.toNat r.toNat a n (Spec.ofType size.toNat first.toNat (input mem a n)) := by
  have types : first.toNat / 16 % 4 = 0 ∨ first.toNat / 16 % 4 = 1 ∨ first.toNat / 16 % 4 = 2 ∨ first.toNat / 16 % 4 = 3 := by omega
  obtain ⟨f, is⟩ : ∃ f, f = g - 16#32 := ⟨_, rfl⟩
  have back : f + 16#32 = g := by rw [is, BitVec.sub_add_cancel]
  have frame : f.toNat + 16 = g.toNat := by rw [is]; place
  rw [Wasm.f2.eq_succ, Wasm.f2.n0.eq]
  simp -implicitDefEqProofs only [Wasm.f2.n1.eq, Wasm.f2.n2.eq, Wasm.f2.n3.eq, Wasm.f2.n4.eq, Wasm.f2.n5.eq,
    Wasm.f2.n6.eq, Wasm.f2.n7.eq, Wasm.f2.n8.eq, Wasm.f2.n9.eq, Wasm.f2.n10.eq, Wasm.f2.n11.eq, Wasm.f2.n12.eq, ← is, back, held_eq]
  numbers
  have up : (r + 4#32).toNat = r.toNat + 4 := by place
  simp -implicitDefEqProofs only [type_bits, up]
  have reads := varint host fuel mem world f f r a n at_ some_ inside ends reader (by omega) small (by omega) apartR (by omega)
  rcases types with type | type | type | type
  all_goals repeat' step
  -- An Initial, with a token and a length.
  · refine Runs.call reads (fun _ _ h => h.1) ?_
    rintro after ⟨-, same, got⟩
    have size_ := same.size
    replace same := same.mono (Q := fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)
      ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) (by intro x h; omega)
    rw [Spec.ofType, ite_eq_left type]
    cases told : Spec.quic (input mem a n) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      refine Runs.ok ⟨rfl, by kept, ?_⟩
      show _ ≠ _; looked; decide
    | some read =>
      obtain ⟨token, rest⟩ := read
      rw [told] at got
      obtain ⟨tag, value, k, le, rfl, start, left⟩ := got
      by_cases fits : token < 2 ^ 32
      · have flag := held_flag (x := after.read64 (f.toNat + 8)) (by omega)
        have long := held_length (x := after.read64 (f.toNat + 8)) (by omega)
        simp only [length_input, input_drop]
        repeat' step
        · rw [ite_eq_left (by omega)]
          refine Runs.ok ⟨rfl, by kept, ?_⟩
          show _ ≠ _; looked; decide
        rw [ite_eq_right (by omega)]
        refine Runs.call (varint host fuel _ world f f r (a + k + token) (n - k - token) ⟨?_, ?_⟩ (by omega) (by place) (by omega)
          (by place) (by place) small (by omega) (by omega) (by omega)) (fun _ _ h => h.1) ?_
        · looked; place
        · looked; place
        rintro last ⟨-, same2, got⟩
        have size2 := same2.size
        simp only [Mem.size_write32] at size2
        replace got := got.of (P := fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)
          ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) (mem := mem) (by kept) (by intro i less; omega)
        replace same2 := Mem.EqOn.trans (m₁ := mem) (P := fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)
          ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) (by kept) (same2.mono (by intro x h; omega))
        cases told2 : Spec.quic (input mem (a + k + token) (n - k - token)) with
        | none =>
          rw [told2] at got; simp only [Got] at got
          repeat' step
          refine Runs.ok ⟨rfl, by kept, ?_⟩
          show _ ≠ _; looked; decide
        | some read =>
          obtain ⟨length, rest⟩ := read
          rw [told2] at got
          obtain ⟨tag2, value2, k2, le2, rfl, start2, left2⟩ := got
          repeat' step
          refine Runs.ok ⟨rfl, by kept, ?_, ⟨?_, ?_, ?_, ?_⟩, k + token + k2, by omega, ?_, ?_, ?_⟩
          · looked; decide
          · looked; decide
          · looked; place
          · looked; place
          · looked; place
          · rw [show a + k + token + k2 = a + (k + token + k2) by omega, show n - k - token - k2 = n - (k + token + k2) by omega]
          · looked; place
          · looked; place
      · have flag := held_big (x := after.read64 (f.toNat + 8)) (by omega)
        simp only [length_input, input_drop]
        rw [ite_eq_left (by omega)]
        repeat' step
        refine Runs.ok ⟨rfl, by kept, ?_⟩
        show _ ≠ _; looked; decide
  -- A 0-RTT, with a length, which is read whole.
  · refine Runs.call reads (fun _ _ h => h.1) ?_
    rintro after ⟨-, same, got⟩
    have size_ := same.size
    replace same := same.mono (Q := fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)
      ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) (by intro x h; omega)
    rw [Spec.ofType, ite_eq_right (by omega), ite_eq_left type]
    cases told : Spec.quic (input mem a n) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      refine Runs.ok ⟨rfl, by kept, ?_⟩
      show _ ≠ _; looked; decide
    | some read =>
      obtain ⟨length, rest⟩ := read
      rw [told] at got
      obtain ⟨tag, value, k, le, rfl, start, left⟩ := got
      by_cases fits : length < 2 ^ 32
      · have flag := held_flag (x := after.read64 (f.toNat + 8)) (by omega)
        have long := held_length (x := after.read64 (f.toNat + 8)) (by omega)
        simp only [length_input, input_drop]
        repeat' step
        · rw [ite_eq_left (by omega)]
          refine Runs.ok ⟨rfl, by kept, ?_⟩
          show _ ≠ _; looked; decide
        · rw [ite_eq_right (by omega)]
          refine Runs.ok ⟨rfl, by kept, ?_, ?_, k + length, by omega, ?_, ?_, ?_⟩
          · looked; decide
          · show _ = _; looked; decide
          · rw [show a + k + length = a + (k + length) by omega, show n - k - length = n - (k + length) by omega]
          · looked; place
          · looked; place
      · have flag := held_big (x := after.read64 (f.toNat + 8)) (by omega)
        simp only [length_input, input_drop]
        rw [ite_eq_left (by omega)]
        repeat' step
        refine Runs.ok ⟨rfl, by kept, ?_⟩
        show _ ≠ _; looked; decide
  -- A Handshake, with a length.
  · refine Runs.call reads (fun _ _ h => h.1) ?_
    rintro after ⟨-, same, got⟩
    have size_ := same.size
    replace same := same.mono (Q := fun x => (x < out.toNat ∨ out.toNat + 32 ≤ x) ∧ (x < r.toNat ∨ r.toNat + 8 ≤ x)
      ∧ (x < g.toNat - 16 ∨ g.toNat ≤ x)) (by intro x h; omega)
    rw [Spec.ofType, ite_eq_right (by omega), ite_eq_right (by omega), ite_eq_left type]
    cases told : Spec.quic (input mem a n) with
    | none =>
      rw [told] at got; simp only [Got] at got
      repeat' step
      refine Runs.ok ⟨rfl, by kept, ?_⟩
      show _ ≠ _; looked; decide
    | some read =>
      obtain ⟨length, rest⟩ := read
      rw [told] at got
      obtain ⟨tag, value, k, le, rfl, start, left⟩ := got
      repeat' step
      refine Runs.ok ⟨rfl, by kept, ?_, ⟨?_, ?_⟩, k, le, rfl, ?_, ?_⟩
      · looked; decide
      · looked; decide
      · looked; place
      · looked; place
      · looked; place
  -- A Retry.
  · rw [Spec.ofType, ite_eq_right (by omega), ite_eq_right (by omega), ite_eq_right (by omega)]
    refine Runs.ok ⟨rfl, by kept, ?_, ?_, 0, by omega, rfl, ?_, ?_⟩
    · looked; decide
    · show _ = _; looked; decide
    · looked; exact at_.start
    · looked; exact at_.left

end Packet
