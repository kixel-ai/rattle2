import Wasm2Lean
import Varints

/-!
What any proof about a compiled leaf function needs: conditions and shifts of bytes, as facts about numbers that `omega`
takes, and the bytes of a slice as a list. Nothing here knows of varints or of a module.
-/
open Wasm2Lean
set_option linter.unusedSimpArgs false

namespace Leaf

/-- What an export of a module gives, by its name in the file. -/
def call {σ : Type} (host : Host σ) (fuel : Nat) (file : List Nat) (name : String) (args : List Value)
    (store : Store σ) : Option (FRes σ) := do
  let module ← decode file
  let it ← module.exports.find? fun it => it.kind == 0 && it.name == name.toList.map Char.toNat
  return invoke host fuel module it.idx args store

/-- What a module's bytes and its exports, which the kernel checks, say of a call. -/
theorem call_eq {σ : Type} {host : Host σ} {fuel : Nat} {file : List Nat} {name : String} {args : List Value}
    {store : Store σ} {module : Module} {it : Export} (decoded : decode file = some module)
    (exported : module.exports.find? (fun it => it.kind == 0 && it.name == name.toList.map Char.toNat) = some it) :
    call host fuel file name args store = some (invoke host fuel module it.idx args store) := by
  unfold call; rw [decoded, Option.bind_eq_bind, Option.bind_some, exported]; rfl

/-- The bytes that a caller put in memory. -/
def input (mem : Mem) (at_ count : Nat) : List Nat := (List.range count).map fun i => (mem.read8 (at_ + i)).toNat

/-- Numbers of 64 bits, one after another. -/
def Holds (mem : Mem) (at_ : Nat) : List Nat → Prop
  | [] => True
  | number :: rest => (mem.read64 at_).toNat = number ∧ Holds mem (at_ + 8) rest

theorem some_optK {α β : Type} (x : β) (f : β → α) (d : α) : optK (some x) f d = f x := rfl

/-! ### Conditions, as facts about numbers -/

theorem unless_zero {α : Type} (c : Bool) (a b : α) :
    (bif I32.isZero (I32.ofBool c) then a else b) = if c = true then b else a := by
  cases c <;> simp [I32.isZero_eq, I32.ofBool]

theorem if_zero {α : Type} (x : BitVec 32) (a b : α) :
    (bif I32.isZero x then a else b) = if x.toNat = 0 then a else b := by
  rw [I32.isZero_eq]
  by_cases h : x = 0#32
  · simp [h]
  · have : x.toNat ≠ 0 := fun it => h (BitVec.eq_of_toNat_eq (by simpa using it))
    simp [h, this]

theorem eq_iff {n : Nat} (x y : BitVec n) : ((x == y) = true) = (x.toNat = y.toNat) := by
  simp [BitVec.toNat_eq]

theorem ult_iff {n : Nat} (x y : BitVec n) : (x.ult y = true) = (x.toNat < y.toNat) := by simp [BitVec.ult]

theorem ule_iff {n : Nat} (x y : BitVec n) : (x.ule y = true) = (x.toNat ≤ y.toNat) := by simp [BitVec.ule]

/-! LLVM compares the first byte with its sign, so these go through all 256 of them. -/

theorem sign (x : BitVec 8) : (x.toNat < 128 ∧ (BitVec.signExtend 32 x).toNat = x.toNat)
    ∨ (128 ≤ x.toNat ∧ (BitVec.signExtend 32 x).toNat = x.toNat + 4294967040) := by
  revert x; decide

theorem positive (x : BitVec 8) : (BitVec.slt 4294967295#32 (BitVec.signExtend 32 x) = true) = (x.toNat < 128) := by
  revert x; decide

theorem positive' (x : BitVec 8) :
    (BitVec.slt 4294967295#32 (I32.ext8s (BitVec.setWidth 32 x)) = true) = (x.toNat < 128) := by
  revert x; decide

theorem seven (x : BitVec 8) :
    (BitVec.signExtend 32 x &&& 4294967294#32).toNat = 4294967292 ↔ 252 ≤ x.toNat ∧ x.toNat < 254 := by
  revert x; decide

theorem differs {n : Nat} (x y : BitVec n) : ((x != y) = true) = (x.toNat ≠ y.toNat) := by simp [BitVec.toNat_eq]

/-! ### Shifted bytes, as sums -/

/-- A word is this number, and only bits of the mask are set. -/
structure Sum (x mask : BitVec 64) (number : Nat) : Prop where
  bits : ∀ i : Nat, x.getLsbD i = true → mask.getLsbD i = true
  toNat : x.toNat = number

theorem Sum.le {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) : n ≤ mask.toNat := by
  have : x &&& mask = x := BitVec.eq_of_getLsbD_eq fun i _ => by
    have := h.bits i
    simp only [BitVec.getLsbD_and]
    revert this
    cases x.getLsbD i <;> cases mask.getLsbD i <;> simp
  rw [← h.toNat, ← this, BitVec.toNat_and]
  exact Nat.and_le_right

theorem Sum.byte (x : BitVec 8) : Sum (BitVec.setWidth 64 x) 255#64 x.toNat := by
  refine ⟨fun i h => ?_, by have := x.isLt; rw [BitVec.toNat_setWidth]; omega⟩
  have : i < 8 := by
    by_cases it : i < 8
    · exact it
    · simp [BitVec.getLsbD_of_ge x i (by omega)] at h
  clear h; revert i; decide

/-- The lowest `k` bits. -/
theorem Sum.low (x : BitVec 64) (k : Nat) (h : k < 64) :
    Sum (x &&& BitVec.ofNat 64 (2 ^ k - 1)) (BitVec.ofNat 64 (2 ^ k - 1)) (x.toNat % 2 ^ k) := by
  refine ⟨fun i it => by simp only [BitVec.getLsbD_and, Bool.and_eq_true] at it; exact it.2, ?_⟩
  have : 2 ^ k < 2 ^ 64 := Nat.pow_lt_pow_right (by decide) h
  rw [BitVec.toNat_and, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega), Nat.and_two_pow_sub_one_eq_mod]

theorem Sum.shl {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) (k : BitVec 64) (small : k.toNat < 64)
    (fits : mask.toNat * 2 ^ k.toNat < 2 ^ 64) : Sum (I64.shl x k) (I64.shl mask k) (n * 2 ^ k.toNat) := by
  have amount : (k &&& 63#64).toNat = k.toNat := by
    rw [BitVec.toNat_and, BitVec.toNat_ofNat, show 63 % 2 ^ 64 = 2 ^ 6 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod,
      Nat.mod_eq_of_lt small]
  refine ⟨fun i => ?_, ?_⟩
  · have := h.bits (i - k.toNat)
    simp only [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.getLsbD_shiftLeft, Bool.and_eq_true]
    exact fun it => ⟨it.1, this it.2⟩
  · rw [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.toNat_shiftLeft, Nat.shiftLeft_eq, h.toNat]
    exact Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt (Nat.mul_le_mul_right _ h.le) fits)

theorem Sum.or {x y m n : BitVec 64} {a b : Nat} (h : Sum x m a) (i : Sum y n b) (apart : m &&& n = 0#64)
    (fits : m.toNat + n.toNat < 2 ^ 64) : Sum (x ||| y) (m ||| n) (a + b) := by
  refine ⟨fun k => ?_, ?_⟩
  · simp only [BitVec.getLsbD_or, Bool.or_eq_true]
    exact fun it => it.imp (h.bits k) (i.bits k)
  · have : x ||| y = x + y := by
      refine (BitVec.add_eq_or_of_and_eq_zero x y (BitVec.eq_of_getLsbD_eq fun k _ => ?_)).symm
      have both := congrArg (·.getLsbD k) apart
      have a := h.bits k; have b := i.bits k
      simp only [BitVec.getLsbD_and, BitVec.getLsbD_zero] at both ⊢
      revert a b both
      cases x.getLsbD k <;> cases y.getLsbD k <;> cases m.getLsbD k <;> cases n.getLsbD k <;> simp
    have := h.le; have := i.le
    rw [‹x ||| y = _›, BitVec.toNat_add, h.toNat, i.toNat]
    omega

/-- Any number below 2^k. -/
theorem Sum.small (x : BitVec 64) (k : Nat) (h : k < 64) (less : x.toNat < 2 ^ k) :
    Sum x (BitVec.ofNat 64 (2 ^ k - 1)) x.toNat := by
  have := Sum.low x k h
  have same : x &&& BitVec.ofNat 64 (2 ^ k - 1) = x := by
    apply BitVec.eq_of_toNat_eq; rw [this.toNat, Nat.mod_eq_of_lt less]
  rw [same, Nat.mod_eq_of_lt less] at this
  exact this

theorem Sum.half (x : BitVec 16) : Sum (BitVec.setWidth 64 x) 65535#64 x.toNat := by
  have := x.isLt
  have same : (BitVec.setWidth 64 x).toNat = x.toNat := by rw [BitVec.toNat_setWidth]; omega
  have := Sum.small (BitVec.setWidth 64 x) 16 (by decide) (by omega)
  rwa [same] at this

theorem Sum.word (x : BitVec 32) : Sum (BitVec.setWidth 64 x) 4294967295#64 x.toNat := by
  have := x.isLt
  have same : (BitVec.setWidth 64 x).toNat = x.toNat := by rw [BitVec.toNat_setWidth]; omega
  have := Sum.small (BitVec.setWidth 64 x) 32 (by decide) (by omega)
  rwa [same] at this

theorem Sum.all (x : BitVec 64) : Sum x 18446744073709551615#64 x.toNat :=
  ⟨fun i h => by rw [show 18446744073709551615#64 = BitVec.allOnes 64 by decide, BitVec.getLsbD_allOnes]; simp [BitVec.lt_of_getLsbD h], rfl⟩

theorem Sum.shr {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) (k : BitVec 64) (small : k.toNat < 64) :
    Sum (I64.shrU x k) (I64.shrU mask k) (n / 2 ^ k.toNat) := by
  have amount : (k &&& 63#64).toNat = k.toNat := by
    rw [BitVec.toNat_and, BitVec.toNat_ofNat, show 63 % 2 ^ 64 = 2 ^ 6 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod,
      Nat.mod_eq_of_lt small]
  refine ⟨fun i => ?_, ?_⟩
  · simp only [I64.shrU, BitVec.ushiftRight_eq', amount, BitVec.getLsbD_ushiftRight]
    exact h.bits _
  · rw [I64.shrU, BitVec.ushiftRight_eq', amount, BitVec.toNat_ushiftRight, Nat.shiftRight_eq_div_pow, h.toNat]

/-- Bits that are shifted out at the top are lost. -/
theorem Sum.top {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) (k : BitVec 64) (small : k.toNat < 64) :
    Sum (I64.shl x k) (I64.shl mask k) (n % 2 ^ (64 - k.toNat) * 2 ^ k.toNat) := by
  have amount : (k &&& 63#64).toNat = k.toNat := by
    rw [BitVec.toNat_and, BitVec.toNat_ofNat, show 63 % 2 ^ 64 = 2 ^ 6 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod,
      Nat.mod_eq_of_lt small]
  refine ⟨fun i => ?_, ?_⟩
  · have := h.bits (i - k.toNat)
    simp only [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.getLsbD_shiftLeft, Bool.and_eq_true]
    exact fun it => ⟨it.1, this it.2⟩
  · rw [I64.shl, BitVec.shiftLeft_eq', amount, BitVec.toNat_shiftLeft, Nat.shiftLeft_eq, h.toNat]
    rw [show 2 ^ 64 = 2 ^ (64 - k.toNat) * 2 ^ k.toNat by rw [← Nat.pow_add]; congr 1; omega, Nat.mul_mod_mul_right]

/-- The `w` bits from the `k`th. -/
theorem Sum.slice {x mask : BitVec 64} {n : Nat} (h : Sum x mask n) (k w : Nat) (fits : k + w ≤ 64) :
    Sum (x &&& BitVec.ofNat 64 ((2 ^ w - 1) * 2 ^ k)) (BitVec.ofNat 64 ((2 ^ w - 1) * 2 ^ k)) (n / 2 ^ k % 2 ^ w * 2 ^ k) := by
  refine ⟨fun i it => by simp only [BitVec.getLsbD_and, Bool.and_eq_true] at it; exact it.2, ?_⟩
  have room : 2 ^ w * 2 ^ k ≤ 2 ^ 64 := by rw [← Nat.pow_add]; exact Nat.pow_le_pow_right (by decide) (by omega)
  have less : (2 ^ w - 1) * 2 ^ k < 2 ^ 64 := by
    have := Nat.two_pow_pos k
    rw [Nat.sub_mul]; omega
  rw [BitVec.toNat_and, BitVec.toNat_ofNat, Nat.mod_eq_of_lt less, h.toNat]
  apply Nat.eq_of_testBit_eq
  intro i
  simp only [Nat.testBit_and, Nat.testBit_mul_two_pow, Nat.testBit_two_pow_sub_one, Nat.testBit_mod_two_pow, Nat.testBit_div_two_pow]
  by_cases low : k ≤ i
  · simp [low, show i - k + k = i by omega, Bool.and_comm]
  · simp [low]

theorem Sum.low32 (x : BitVec 32) (k : Nat) (h : k < 32) :
    Sum (BitVec.setWidth 64 (x &&& BitVec.ofNat 32 (2 ^ k - 1))) (BitVec.ofNat 64 (2 ^ k - 1)) (x.toNat % 2 ^ k) := by
  have less : 2 ^ k < 2 ^ 32 := Nat.pow_lt_pow_right (by decide) h
  have same : (BitVec.setWidth 64 (x &&& BitVec.ofNat 32 (2 ^ k - 1))).toNat = x.toNat % 2 ^ k := by
    rw [BitVec.toNat_setWidth, BitVec.toNat_and, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (show 2 ^ k - 1 < 2 ^ 32 by omega),
      Nat.and_two_pow_sub_one_eq_mod]
    have := x.isLt; have := Nat.mod_le x.toNat (2 ^ k); omega
  have := Sum.small (BitVec.setWidth 64 (x &&& BitVec.ofNat 32 (2 ^ k - 1))) k (by omega)
    (by rw [same]; exact Nat.mod_lt _ (Nat.two_pow_pos k))
  rwa [same] at this

/-- The first of two bytes, as the higher one. -/
theorem Sum.first (x : BitVec 16) :
    Sum (BitVec.setWidth 64 (I32.shl (BitVec.setWidth 32 x) 8#32 &&& 65280#32)) 65280#64 (x.toNat % 256 * 256) := by
  have := (Sum.word (I32.shl (BitVec.setWidth 32 x) 8#32)).slice 8 8 (by decide)
  rw [show BitVec.setWidth 64 (I32.shl (BitVec.setWidth 32 x) 8#32 &&& 65280#32)
    = BitVec.setWidth 64 (I32.shl (BitVec.setWidth 32 x) 8#32) &&& BitVec.ofNat 64 ((2 ^ 8 - 1) * 2 ^ 8) by
      rw [BitVec.setWidth_and]; rfl]
  have value : (I32.shl (BitVec.setWidth 32 x) 8#32).toNat = x.toNat * 256 := by
    have := x.isLt
    simp only [I32.shl, BitVec.shiftLeft_eq', show (8#32 &&& 31#32).toNat = 8 by decide, BitVec.toNat_shiftLeft,
      BitVec.toNat_setWidth, Nat.shiftLeft_eq]
    omega
  rw [value] at this
  refine ⟨this.bits, this.toNat.trans ?_⟩
  omega

/-- The second of two bytes. -/
theorem Sum.second (x : BitVec 16) :
    Sum (BitVec.setWidth 64 (I32.shrU (BitVec.setWidth 32 x) 8#32)) 255#64 (x.toNat / 256) := by
  have := x.isLt
  have value : (BitVec.setWidth 64 (I32.shrU (BitVec.setWidth 32 x) 8#32)).toNat = x.toNat / 256 := by
    simp only [I32.shrU, BitVec.ushiftRight_eq', show (8#32 &&& 31#32).toNat = 8 by decide, BitVec.toNat_ushiftRight,
      BitVec.toNat_setWidth, Nat.shiftRight_eq_div_pow]
    omega
  have := Sum.small (BitVec.setWidth 64 (I32.shrU (BitVec.setWidth 32 x) 8#32)) 8 (by decide) (by omega)
  rwa [value] at this

/-- Finds the number that bytes make, when they are shifted next to each other. -/
macro "sum" : tactic => `(tactic| repeat first
  | with_reducible exact Sum.byte _
  | with_reducible exact Sum.low _ 8 (by decide)
  | with_reducible exact Sum.low _ 7 (by decide)
  | with_reducible exact Sum.low _ 6 (by decide)
  | with_reducible apply Sum.or
  | with_reducible apply Sum.shl
  | decide)

/-! ### The definition, on memory -/

theorem length_input (mem : Mem) (a n : Nat) : (input mem a n).length = n := by simp [input]

theorem input_succ (mem : Mem) (a n : Nat) :
    input mem a (n + 1) = (mem.read8 a).toNat :: input mem (a + 1) n := by
  simp only [input, List.range_succ_eq_map, List.map_cons, List.map_map, Nat.add_zero]
  congr 1
  apply List.map_congr_left
  intro i _
  simp only [Function.comp, Nat.succ_eq_add_one, show a + (i + 1) = a + 1 + i by omega]

/-- The bytes behind the first, by their places from it. -/
theorem input_behind (mem : Mem) (a n : Nat) :
    input mem (a + 1) n = (List.range n).map fun i => (mem.read8 (a + (i + 1))).toNat := by
  simp only [input, show ∀ i, a + 1 + i = a + (i + 1) by omega]

theorem input_drop (mem : Mem) (a n k : Nat) : (input mem a n).drop k = input mem (a + k) (n - k) := by
  induction k generalizing a n with
  | zero => rfl
  | succ k ih =>
    cases n with
    | zero => simp [input]
    | succ n => rw [input_succ, List.drop_succ_cons, ih, show a + 1 + k = a + (k + 1) by omega,
        show n + 1 - (k + 1) = n - k by omega]

theorem input_take (mem : Mem) (a n k : Nat) (h : k ≤ n) : (input mem a n).take k = input mem a k := by
  simp [input, ← List.map_take, List.take_range, Nat.min_eq_left h]

theorem add_toNat (x : BitVec 32) (k : Nat) (h : x.toNat + k < 2 ^ 32) :
    (x + BitVec.ofNat 32 k).toNat = x.toNat + k := by
  rw [BitVec.toNat_add, BitVec.toNat_ofNat]; omega

/-! ### Calls -/

theorem returned {σ α : Type} (mem : Mem) (g : BitVec 32) (world : World σ)
    (ok : Unit → Mem → BitVec 32 × Unit → World σ → α) (trap : Store σ → α) (exit : BitVec 32 → Store σ → α)
    (fuel invalid unsupported : α) :
    callRetK [] [.i32] (.ok [] ⟨mem, [.i32 g], world⟩) ok trap exit fuel invalid unsupported = ok () mem (g, ()) world :=
  rfl

/-- A function returns, calls nothing outside, puts the stack pointer back, and leaves these values and this memory. -/
def Runs {σ : Type} (ran : FRes σ) (stack : BitVec 32) (world : World σ) (post : List Value → Mem → Prop) : Prop :=
  ∃ values after, ran = .ok values ⟨after, [.i32 stack], world⟩ ∧ post values after

namespace Runs
variable {σ : Type} {stack : BitVec 32} {world : World σ} {post : List Value → Mem → Prop}

theorem ok {values : List Value} {after : Mem} (h : post values after) :
    Runs (.ok values ⟨after, [.i32 stack], world⟩) stack world post := ⟨values, after, rfl, h⟩

theorem ite {c : Prop} [Decidable c] {a b : FRes σ} (yes : c → Runs a stack world post)
    (no : ¬c → Runs b stack world post) : Runs (if c then a else b) stack world post := by
  by_cases h : c
  · rw [ite_eq_left h]; exact yes h
  · rw [ite_eq_right h]; exact no h

variable {mem : Mem} {a : Nat} {d : FRes σ}

theorem load8 {f : BitVec 8 → FRes σ} {v : BitVec 8} (h : a + 1 ≤ mem.size) (same : mem.read8 a = v)
    (next : Runs (f v) stack world post) :
    Runs (optK (mem.load8 a) f d) stack world post := by rw [Mem.load8_eq_some h, same]; exact next
theorem load16 {f : BitVec 16 → FRes σ} {v : BitVec 16} (h : a + 2 ≤ mem.size) (same : mem.read16 a = v)
    (next : Runs (f v) stack world post) :
    Runs (optK (mem.load16 a) f d) stack world post := by rw [Mem.load16_eq_some h, same]; exact next
theorem load32 {f : BitVec 32 → FRes σ} {v : BitVec 32} (h : a + 4 ≤ mem.size) (same : mem.read32 a = v)
    (next : Runs (f v) stack world post) :
    Runs (optK (mem.load32 a) f d) stack world post := by rw [Mem.load32_eq_some h, same]; exact next
theorem load64 {f : BitVec 64 → FRes σ} {v : BitVec 64} (h : a + 8 ≤ mem.size) (same : mem.read64 a = v)
    (next : Runs (f v) stack world post) :
    Runs (optK (mem.load64 a) f d) stack world post := by rw [Mem.load64_eq_some h, same]; exact next
theorem store8 {f : Mem → FRes σ} {v : BitVec 8} (h : a + 1 ≤ mem.size)
    (next : Runs (f (mem.write8 a v)) stack world post) :
    Runs (optK (mem.store8 a v) f d) stack world post := by rw [Mem.store8_eq_some h]; exact next
theorem store32 {f : Mem → FRes σ} {v : BitVec 32} (h : a + 4 ≤ mem.size)
    (next : Runs (f (mem.write32 a v)) stack world post) :
    Runs (optK (mem.store32 a v) f d) stack world post := by rw [Mem.store32_eq_some h]; exact next
theorem store64 {f : Mem → FRes σ} {v : BitVec 64} (h : a + 8 ≤ mem.size)
    (next : Runs (f (mem.write64 a v)) stack world post) :
    Runs (optK (mem.store64 a v) f d) stack world post := by rw [Mem.store64_eq_some h]; exact next

/-- A call of a function that returns nothing. -/
theorem call {ran : FRes σ} {inner : BitVec 32} {between : List Value → Mem → Prop}
    {ok : Unit → Mem → BitVec 32 × Unit → World σ → FRes σ} {trap : Store σ → FRes σ}
    {exit : BitVec 32 → Store σ → FRes σ} {spent bad other : FRes σ} (called : Runs ran inner world between)
    (nothing : ∀ values after, between values after → values = [])
    (next : ∀ after, between [] after → Runs (ok () after (inner, ()) world) stack world post) :
    Runs (callRetK [] [.i32] ran ok trap exit spent bad other) stack world post := by
  obtain ⟨values, after, rfl, left⟩ := called
  obtain rfl := nothing _ _ left
  exact next after left

theorem weaken {ran : FRes σ} {less : List Value → Mem → Prop} (h : Runs ran stack world less)
    (weaker : ∀ values after, less values after → post values after) : Runs ran stack world post := by
  obtain ⟨values, after, same, left⟩ := h
  exact ⟨values, after, same, weaker _ _ left⟩

end Runs

/-! ### Loads of several bytes, as sums of them -/

theorem read8_toNat (m : Mem) (a : Nat) : (m.read8 a).toNat = m.readN a 1 := by
  have := m.readN_lt a 1
  rw [Mem.read8, BitVec.toNat_ofNat]; omega

theorem readN_succ (m : Mem) (a n : Nat) : m.readN a (n + 1) = (m.read8 a).toNat + 256 * m.readN (a + 1) n := by
  simp [read8_toNat, Mem.readN, Mem.readLE]

theorem readN_zero (m : Mem) (a : Nat) : m.readN a 0 = 0 := rfl

theorem read16_toNat (m : Mem) (a : Nat) : (m.read16 a).toNat = (m.read8 a).toNat + 256 * (m.read8 (a + 1)).toNat := by
  have := m.readN_lt a 2
  rw [Mem.read16, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
  simp only [readN_succ, readN_zero]; omega

theorem read32_toNat (m : Mem) (a : Nat) : (m.read32 a).toNat = (m.read8 a).toNat + 256 * (m.read8 (a + 1)).toNat
    + 65536 * (m.read8 (a + 2)).toNat + 16777216 * (m.read8 (a + 3)).toNat := by
  have := m.readN_lt a 4
  rw [Mem.read32, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
  simp only [readN_succ, readN_zero, Nat.add_assoc, Nat.reduceAdd]; omega

theorem read64_toNat (m : Mem) (a : Nat) : (m.read64 a).toNat = (m.read32 a).toNat + 4294967296 * (m.read32 (a + 4)).toNat := by
  have := m.readN_lt a 8
  rw [Mem.read64, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
  simp only [readN_succ, readN_zero, read32_toNat, Nat.add_assoc, Nat.reduceAdd]; omega

/-- The lower half of 8 bytes. -/
theorem read32_write64 {m : Mem} {a : Nat} {v : BitVec 64} (h : a + 8 ≤ m.size) :
    (m.write64 a v).read32 a = BitVec.setWidth 32 v := by
  apply BitVec.eq_of_toNat_eq
  have whole := read64_toNat (m.write64 a v) a
  have := ((m.write64 a v).read32 a).isLt
  rw [Mem.read64_write64_same h] at whole
  rw [BitVec.toNat_setWidth]; omega

/-! ### Words, as bytes

LLVM puts a number together from loads of 1 to 8 bytes, whose bytes it shifts, picks with a mask, and joins. -/

/-- The eight bytes of a word, with the least significant first. -/
structure Word (x : BitVec 64) (b0 b1 b2 b3 b4 b5 b6 b7 : Nat) : Prop where
  toNat : x.toNat = b0 + 256 * (b1 + 256 * (b2 + 256 * (b3 + 256 * (b4 + 256 * (b5 + 256 * (b6 + 256 * b7))))))
  small : b0 < 256 ∧ b1 < 256 ∧ b2 < 256 ∧ b3 < 256 ∧ b4 < 256 ∧ b5 < 256 ∧ b6 < 256 ∧ b7 < 256

namespace Word
variable {x y : BitVec 64} {b0 b1 b2 b3 b4 b5 b6 b7 c0 c1 c2 c3 c4 c5 c6 c7 : Nat}

theorem byte (x : BitVec 8) : Word (BitVec.setWidth 64 x) x.toNat 0 0 0 0 0 0 0 := by
  have := x.isLt; exact ⟨by rw [BitVec.toNat_setWidth]; omega, by omega⟩

theorem wide (x : BitVec 8) : Word (BitVec.setWidth 64 (BitVec.setWidth 32 x)) x.toNat 0 0 0 0 0 0 0 := by
  have := x.isLt; exact ⟨by rw [BitVec.toNat_setWidth, BitVec.toNat_setWidth]; omega, by omega⟩

/-- The lowest `k` bits of a byte. -/
theorem low (x : BitVec 8) (mask : BitVec 32) (k : Nat) (is : mask.toNat = 2 ^ k - 1) (less : k ≤ 8) :
    Word (BitVec.setWidth 64 (BitVec.setWidth 32 x &&& mask)) (x.toNat % 2 ^ k) 0 0 0 0 0 0 0 := by
  have := x.isLt; have := Nat.mod_le x.toNat (2 ^ k)
  exact ⟨by rw [BitVec.toNat_setWidth, BitVec.toNat_and, is, Nat.and_two_pow_sub_one_eq_mod, BitVec.toNat_setWidth,
    Nat.mod_eq_of_lt (show x.toNat < 2 ^ 32 by omega)]; omega, by omega⟩

/-- The lowest `k` bits of a word that isn't larger than a byte's place. -/
theorem part (x : BitVec 32) (mask : BitVec 64) (k : Nat) (is : mask.toNat = 2 ^ k - 1) (less : 2 ^ k ≤ 256) :
    Word (BitVec.setWidth 64 x &&& mask) (x.toNat % 2 ^ k) 0 0 0 0 0 0 0 := by
  have := x.isLt; have := Nat.mod_lt x.toNat (Nat.two_pow_pos k)
  exact ⟨by rw [BitVec.toNat_and, is, Nat.and_two_pow_sub_one_eq_mod, BitVec.toNat_setWidth,
    Nat.mod_eq_of_lt (show x.toNat < 2 ^ 64 by omega)]; omega, by omega⟩

/-- A load of two bytes, and either of them on its own. -/
theorem half (m : Mem) (a : Nat) :
    Word (BitVec.setWidth 64 (m.read16 a)) (m.read8 a).toNat (m.read8 (a + 1)).toNat 0 0 0 0 0 0 := by
  have := (m.read8 a).isLt; have := (m.read8 (a + 1)).isLt
  exact ⟨by rw [BitVec.toNat_setWidth, read16_toNat]; omega, by omega⟩
theorem first (m : Mem) (a : Nat) :
    Word (BitVec.setWidth 64 (I32.shl (BitVec.setWidth 32 (m.read16 a)) 8#32 &&& 65280#32)) 0 (m.read8 a).toNat 0 0 0 0 0 0 := by
  have := (m.read8 a).isLt; have := (m.read8 (a + 1)).isLt
  exact ⟨by rw [(Sum.first _).toNat, read16_toNat]; omega, by omega⟩
theorem second (m : Mem) (a : Nat) :
    Word (BitVec.setWidth 64 (I32.shrU (BitVec.setWidth 32 (m.read16 a)) 8#32)) (m.read8 (a + 1)).toNat 0 0 0 0 0 0 0 := by
  have := (m.read8 a).isLt; have := (m.read8 (a + 1)).isLt
  exact ⟨by rw [(Sum.second _).toNat, read16_toNat]; omega, by omega⟩

theorem word (m : Mem) (a : Nat) : Word (BitVec.setWidth 64 (m.read32 a)) (m.read8 a).toNat (m.read8 (a + 1)).toNat
    (m.read8 (a + 2)).toNat (m.read8 (a + 3)).toNat 0 0 0 0 := by
  have := (m.read8 a).isLt; have := (m.read8 (a + 1)).isLt; have := (m.read8 (a + 2)).isLt; have := (m.read8 (a + 3)).isLt
  exact ⟨by rw [BitVec.toNat_setWidth, read32_toNat]; omega, by omega⟩

theorem whole (m : Mem) (a : Nat) : Word (m.read64 a) (m.read8 a).toNat (m.read8 (a + 1)).toNat (m.read8 (a + 2)).toNat
    (m.read8 (a + 3)).toNat (m.read8 (a + 4)).toNat (m.read8 (a + 5)).toNat (m.read8 (a + 6)).toNat (m.read8 (a + 7)).toNat := by
  have low := word m a; have high := word m (a + 4)
  have := (m.read32 a).isLt; have := (m.read32 (a + 4)).isLt
  have l := low.toNat; have h := high.toNat
  rw [BitVec.toNat_setWidth] at l h
  simp only [Nat.add_assoc, Nat.reduceAdd] at h
  have a := low.small; have b := high.small
  simp only [Nat.add_assoc, Nat.reduceAdd] at b
  exact ⟨by rw [read64_toNat]; omega, by omega⟩

theorem or_step (a b u v : Nat) (h : a < 256) (k : b < 256) : (a + 256 * u) ||| (b + 256 * v) = (a ||| b) + 256 * (u ||| v) := by
  have both : a ||| b < 2 ^ 8 := Nat.or_lt_two_pow h k
  apply Nat.eq_of_testBit_eq
  intro i
  rw [Nat.add_comm a, Nat.add_comm b, Nat.add_comm (a ||| b), show 256 = 2 ^ 8 by decide]
  simp only [Nat.testBit_or, Nat.testBit_two_pow_mul_add _ (show a < 2 ^ 8 from h), Nat.testBit_two_pow_mul_add _ (show b < 2 ^ 8 from k), Nat.testBit_two_pow_mul_add _ both]
  split <;> rfl

theorem or (h : Word x b0 b1 b2 b3 b4 b5 b6 b7) (k : Word y c0 c1 c2 c3 c4 c5 c6 c7) : Word (x ||| y) (b0 ||| c0) (b1 ||| c1)
    (b2 ||| c2) (b3 ||| c3) (b4 ||| c4) (b5 ||| c5) (b6 ||| c6) (b7 ||| c7) := by
  obtain ⟨h, _, _, _, _, _, _, _, _⟩ := h; obtain ⟨k, _, _, _, _, _, _, _, _⟩ := k
  refine ⟨?_, ?_⟩
  · rw [BitVec.toNat_or, h, k]
    repeat rw [or_step _ _ _ _ (by assumption) (by assumption)]
  · refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩ <;> exact Nat.or_lt_two_pow (n := 8) (by assumption) (by assumption)

section
variable (h : Word x b0 b1 b2 b3 b4 b5 b6 b7)
include h
theorem shl8 : Word (I64.shl x 8#64) 0 b0 b1 b2 b3 b4 b5 b6 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 8#64 (by decide)).toNat), h.toNat, show (8#64).toNat = 8 by decide]; omega, by omega⟩
theorem shl16 : Word (I64.shl x 16#64) 0 0 b0 b1 b2 b3 b4 b5 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 16#64 (by decide)).toNat), h.toNat, show (16#64).toNat = 16 by decide]; omega, by omega⟩
theorem shl24 : Word (I64.shl x 24#64) 0 0 0 b0 b1 b2 b3 b4 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 24#64 (by decide)).toNat), h.toNat, show (24#64).toNat = 24 by decide]; omega, by omega⟩
theorem shl32 : Word (I64.shl x 32#64) 0 0 0 0 b0 b1 b2 b3 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 32#64 (by decide)).toNat), h.toNat, show (32#64).toNat = 32 by decide]; omega, by omega⟩
theorem shl40 : Word (I64.shl x 40#64) 0 0 0 0 0 b0 b1 b2 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 40#64 (by decide)).toNat), h.toNat, show (40#64).toNat = 40 by decide]; omega, by omega⟩
theorem shl48 : Word (I64.shl x 48#64) 0 0 0 0 0 0 b0 b1 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 48#64 (by decide)).toNat), h.toNat, show (48#64).toNat = 48 by decide]; omega, by omega⟩
theorem shl56 : Word (I64.shl x 56#64) 0 0 0 0 0 0 0 b0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).top 56#64 (by decide)).toNat), h.toNat, show (56#64).toNat = 56 by decide]; omega, by omega⟩
theorem shr8 : Word (I64.shrU x 8#64) b1 b2 b3 b4 b5 b6 b7 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 8#64 (by decide)).toNat), h.toNat, show (8#64).toNat = 8 by decide]; omega, by omega⟩
theorem shr16 : Word (I64.shrU x 16#64) b2 b3 b4 b5 b6 b7 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 16#64 (by decide)).toNat), h.toNat, show (16#64).toNat = 16 by decide]; omega, by omega⟩
theorem shr24 : Word (I64.shrU x 24#64) b3 b4 b5 b6 b7 0 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 24#64 (by decide)).toNat), h.toNat, show (24#64).toNat = 24 by decide]; omega, by omega⟩
theorem shr32 : Word (I64.shrU x 32#64) b4 b5 b6 b7 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 32#64 (by decide)).toNat), h.toNat, show (32#64).toNat = 32 by decide]; omega, by omega⟩
theorem shr40 : Word (I64.shrU x 40#64) b5 b6 b7 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 40#64 (by decide)).toNat), h.toNat, show (40#64).toNat = 40 by decide]; omega, by omega⟩
theorem shr48 : Word (I64.shrU x 48#64) b6 b7 0 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 48#64 (by decide)).toNat), h.toNat, show (48#64).toNat = 48 by decide]; omega, by omega⟩
theorem shr56 : Word (I64.shrU x 56#64) b7 0 0 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [(((Sum.all x).shr 56#64 (by decide)).toNat), h.toNat, show (56#64).toNat = 56 by decide]; omega, by omega⟩
theorem at0 : Word (x &&& 255#64) b0 0 0 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 0 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at1 : Word (x &&& 65280#64) 0 b1 0 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 8 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at2 : Word (x &&& 16711680#64) 0 0 b2 0 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 16 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at3 : Word (x &&& 4278190080#64) 0 0 0 b3 0 0 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 24 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at4 : Word (x &&& 1095216660480#64) 0 0 0 0 b4 0 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 32 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at5 : Word (x &&& 280375465082880#64) 0 0 0 0 0 b5 0 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 40 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at6 : Word (x &&& 71776119061217280#64) 0 0 0 0 0 0 b6 0 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 48 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
theorem at7 : Word (x &&& 18374686479671623680#64) 0 0 0 0 0 0 0 b7 := by
  have small := h.small
  exact ⟨by rw [((Sum.all x).slice 56 8 (by decide)).toNat, h.toNat]; omega, by omega⟩
end

/-- The number that the bytes are, with the first of the bytes in memory as the most significant. -/
theorem number {n : Nat} (h : Word x b0 b1 b2 b3 b4 b5 b6 b7)
    (same : b0 + 256 * (b1 + 256 * (b2 + 256 * (b3 + 256 * (b4 + 256 * (b5 + 256 * (b6 + 256 * b7)))))) = n) : x.toNat = n :=
  h.toNat.trans same

end Word

/-- Finds the bytes of a word that loads were put together to. -/
syntax "bytes" : tactic
macro_rules
  | `(tactic| bytes) => `(tactic| first
    | with_reducible exact Word.byte _
    | with_reducible exact Word.wide _
    | with_reducible exact Word.low _ 63#32 6 (by decide) (by decide)
    | with_reducible exact Word.part _ 255#64 8 (by decide) (by decide)
    | with_reducible exact Word.part _ 127#64 7 (by decide) (by decide)
    | with_reducible exact Word.part _ 63#64 6 (by decide) (by decide)
    | with_reducible exact Word.half _ _
    | with_reducible exact Word.word _ _
    | with_reducible exact Word.whole _ _
    | with_reducible exact Word.first _ _
    | with_reducible exact Word.second _ _
    | (with_reducible apply Word.or; bytes; bytes)
    | (with_reducible apply Word.at0; bytes)
    | (with_reducible apply Word.at1; bytes)
    | (with_reducible apply Word.at2; bytes)
    | (with_reducible apply Word.at3; bytes)
    | (with_reducible apply Word.at4; bytes)
    | (with_reducible apply Word.at5; bytes)
    | (with_reducible apply Word.at6; bytes)
    | (with_reducible apply Word.at7; bytes)
    | (with_reducible apply Word.shl8; bytes)
    | (with_reducible apply Word.shl16; bytes)
    | (with_reducible apply Word.shl24; bytes)
    | (with_reducible apply Word.shl32; bytes)
    | (with_reducible apply Word.shl40; bytes)
    | (with_reducible apply Word.shl48; bytes)
    | (with_reducible apply Word.shl56; bytes)
    | (with_reducible apply Word.shr8; bytes)
    | (with_reducible apply Word.shr16; bytes)
    | (with_reducible apply Word.shr24; bytes)
    | (with_reducible apply Word.shr32; bytes)
    | (with_reducible apply Word.shr40; bytes)
    | (with_reducible apply Word.shr48; bytes)
    | (with_reducible apply Word.shr56; bytes))

/-! ### What a store leaves -/

theorem kept8 {P : Nat → Prop} {m n : Mem} {a : Nat} {v : BitVec 8} (h : Mem.EqOn P m n)
    (out : ∀ j, a ≤ j → j < a + 1 → ¬ P j) : Mem.EqOn P m (n.write8 a v) := h.trans (.writeN _ _ _ _ out)
theorem kept32 {P : Nat → Prop} {m n : Mem} {a : Nat} {v : BitVec 32} (h : Mem.EqOn P m n)
    (out : ∀ j, a ≤ j → j < a + 4 → ¬ P j) : Mem.EqOn P m (n.write32 a v) := h.trans (.writeN _ _ _ _ out)
theorem kept64 {P : Nat → Prop} {m n : Mem} {a : Nat} {v : BitVec 64} (h : Mem.EqOn P m n)
    (out : ∀ j, a ≤ j → j < a + 8 → ¬ P j) : Mem.EqOn P m (n.write64 a v) := h.trans (.writeN _ _ _ _ out)

/-- Input that a store didn't change. -/
theorem input_kept {P : Nat → Prop} {m n : Mem} (h : Mem.EqOn P m n) (a k : Nat) (there : ∀ i, i < k → P (a + i)) :
    input n a k = input m a k := by
  apply List.map_congr_left
  intro i it
  rw [h.read8 (a + i) (fun j _ => by rw [show j = 0 by omega]; exact there i (List.mem_range.mp it))]

/-! ### Following a path -/

theorem lowest (x : BitVec 32) : (x &&& 255#32).toNat = x.toNat % 256 := by
  rw [BitVec.toNat_and, show (255#32).toNat = 2 ^ 8 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]
theorem lowest64 (x : BitVec 64) : (x &&& 255#64).toNat = x.toNat % 256 := by
  rw [BitVec.toNat_and, show (255#64).toNat = 2 ^ 8 - 1 by decide, Nat.and_two_pow_sub_one_eq_mod]

theorem if_idx {α : Type} (x : BitVec 32) (n : Nat) (a b : α) :
    (bif I32.isIdx x n then a else b) = if x.toNat = n then a else b := by
  rw [I32.isIdx_eq]; by_cases h : x.toNat = n <;> simp [h]

theorem not_toNat (x : BitVec 32) : (x ^^^ 4294967295#32).toNat = 4294967295 - x.toNat := by
  have : x ^^^ 4294967295#32 = ~~~x := by
    rw [show 4294967295#32 = BitVec.allOnes 32 by decide, BitVec.xor_allOnes]
  rw [this, BitVec.toNat_not]

/-- An address or a size, where what was stored before doesn't matter. -/
macro "place" : tactic => `(tactic| first
  | omega
  | (simp -implicitDefEqProofs only [Mem.size_write8, Mem.size_write32, Mem.size_write64, BitVec.toNat_add, BitVec.toNat_sub,
      BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod]; omega))

/-- Says what stores left where a load looks. -/
macro "looked" : tactic => `(tactic| simp -implicitDefEqProofs (disch := place) only [Mem.read32_write32_same,
  Mem.read64_write64_same, Mem.read8_write8_same, read32_write64, Mem.read8_write8_disjoint, Mem.read8_write32_disjoint,
  Mem.read8_write64_disjoint, Mem.read32_write8_disjoint, Mem.read32_write32_disjoint, Mem.read32_write64_disjoint,
  Mem.read64_write8_disjoint, Mem.read64_write32_disjoint, Mem.read64_write64_disjoint, Mem.read16_write8_disjoint,
  Mem.read16_write32_disjoint, Mem.read16_write64_disjoint])

/-- Turns the conditions into facts about numbers. -/
macro "numbers" : tactic => `(tactic| (simp -implicitDefEqProofs only [unless_zero]; simp -implicitDefEqProofs only [if_zero, if_idx, eq_iff, ult_iff,
  ule_iff, differs, positive, positive', not_toNat, Nat.add_zero, BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod]))
macro "numbers_at" h:ident : tactic => `(tactic| simp -implicitDefEqProofs only [BitVec.toNat_add, BitVec.toNat_sub, not_toNat,
  BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod] at $h:ident)

/-- What a load gets, which the next step then has. -/
macro "there" : tactic => `(tactic| ((try looked); with_reducible exact rfl))

/-- The next load, store or condition. A branch that what is known rules out is done. -/
macro "step" : tactic => `(tactic| first
  | (with_reducible refine Runs.ite ?_ ?_ <;> intro it <;> (try numbers_at it) <;> first | (exfalso; omega) | skip)
  | (with_reducible apply Runs.load8; place; there)
  | (with_reducible apply Runs.load16; place; there)
  | (with_reducible apply Runs.load32; place; there)
  | (with_reducible apply Runs.load64; place; there)
  | (with_reducible refine Runs.store8 ?_ ?_; · place)
  | (with_reducible refine Runs.store32 ?_ ?_; · place)
  | (with_reducible refine Runs.store64 ?_ ?_; · place))

/-- The number that a path loaded, as the definition has it, on the bytes behind the first. -/
macro "summed" : tactic => `(tactic| (
  refine Word.number (by bytes) ?_
  simp -implicitDefEqProofs (disch := omega) only [Spec.number, List.foldl, input_behind, List.range, List.range.loop,
    List.map, Nat.reduceAdd, Nat.reducePow, Nat.or_zero, Nat.zero_or, add_toNat, Nat.add_assoc]
  first
    | omega
    | (simp -implicitDefEqProofs only [BitVec.toNat_add, BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod]
       omega)))

/-- That stores changed nothing else. -/
macro "kept" : tactic => `(tactic| repeat first
  | with_reducible exact Mem.EqOn.refl _ _
  | with_reducible assumption
  | (with_reducible refine kept64 ?_ ?_
     rotate_left
     (intro j _ _ h; (try dsimp only at h); place))
  | (with_reducible refine kept32 ?_ ?_
     rotate_left
     (intro j _ _ h; (try dsimp only at h); place))
  | (with_reducible refine kept8 ?_ ?_
     rotate_left
     (intro j _ _ h; (try dsimp only at h); place)))

/-- That the numbers in memory are these. -/
macro "holds" : tactic => `(tactic| (
  simp -implicitDefEqProofs only [Holds, Nat.add_assoc, Nat.reduceAdd]
  (try looked)
  simp -implicitDefEqProofs only [lowest64, BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.reducePow, Nat.reduceMod, true_and, and_true]
  repeat' with_reducible apply And.intro
  all_goals place))

end Leaf
