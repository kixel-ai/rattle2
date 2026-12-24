import Wasm
import Spec
import Leaf

/-!
What is claimed of `auth.wasm`, whose bytes are `Wasm.bytes`. `Proof.lean` proves it, and `Planted.lean` proves that it is
wrong for the bytes that a broken `mir2rs` gives. A caller promises nothing: the exports take numbers, and use neither memory
nor a stack.

`ends` is one step of comparing a prefix with a path. The walk along their bytes before it is a loop, of which only Rattle's
proof speaks, on MIR.
-/
open Wasm2Lean Leaf

namespace Auth

/-- An export returns this, without a trap, and changes nothing. One unit of fuel is enough, so it always ends. -/
def Returns (name : String) (args : List Value) (result : Value) : Prop :=
  ∀ {σ : Type} (host : Host σ) (fuel : Nat) (mem : Mem) (world : World σ),
    call host (fuel + 1) Wasm.bytes name args ⟨mem, [], world⟩ = some (.ok [result] ⟨mem, [], world⟩)

/-- Any number but 0 is true. -/
def truth (x : BitVec 32) : Bool := x.toNat != 0

/-- The grant that a role asks for. -/
def Asked : Prop := ∀ (subscribes : BitVec 32) (publish subscribe : BitVec 64),
  ∃ result : BitVec 64, Returns "asked" [.i32 subscribes, .i64 publish, .i64 subscribe] (.i64 result)
    ∧ result.toNat = Spec.asked (truth subscribes) publish.toNat subscribe.toNat

/-- Whether a segment ends there. The lowest 8 bits of `next` are the next byte, if there is `more`. -/
def Ends : Prop := ∀ more next escaped : BitVec 32,
  Returns "ends" [.i32 more, .i32 next, .i32 escaped]
    (.i32 (if Spec.Ends (if truth more then some (next.toNat % 256) else none) (truth escaped) then 1#32 else 0#32))

def deadline (kind : BitVec 32) (time : BitVec 64) : Spec.Deadline :=
  if kind = 0#32 then .never else if kind = 1#32 then .at_ time.toNat else .outOfRange

def number : Spec.Due → BitVec 32
  | .nothing => 0#32
  | .askAgain => 1#32
  | .expired => 2#32

/-- What a lease has to do. It asks again at `next` if it `asks`. -/
def Due : Prop := ∀ (asks : BitVec 32) (next : BitVec 64) (ends : BitVec 32) (expires now : BitVec 64) (requested : BitVec 32),
  Returns "due" [.i32 asks, .i64 next, .i32 ends, .i64 expires, .i64 now, .i32 requested]
    (.i32 (number (Spec.due (if truth asks then some next.toNat else none) (deadline ends expires) now.toNat (truth requested))))

end Auth
