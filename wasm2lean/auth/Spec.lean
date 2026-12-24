/-!
Three decisions of moq-auth, from its rules alone. Nothing here knows of WebAssembly, `wasm2lean`, Rattle or the code.
-/
namespace Spec

/-- A token grants publishing and subscribing apart. Each role asks for its own grant. -/
def asked (subscribes : Bool) (publish subscribe : Nat) : Nat := if subscribes then subscribe else publish

/-- A path starts with the bytes of a prefix, and this is its byte after them, if it goes on. The prefix covers the path only
if a segment ends there: the path ends, or goes on with a `/` that the prefix didn't escape. So `foo` doesn't cover `foobar`. -/
def Ends (next : Option Nat) (escaped : Bool) : Prop := next = none ∨ next = some '/'.toNat ∧ escaped = false

instance (next : Option Nat) (escaped : Bool) : Decidable (Ends next escaped) := by unfold Ends; infer_instance

/-- When a grant ends. -/
inductive Deadline where
  | never
  | at_ (time : Nat)
  /-- Later than the clock can say, so not yet at any time that it reads. -/
  | outOfRange

inductive Due where
  | nothing
  | askAgain
  | expired
  deriving DecidableEq

/-- What a lease has to do at `now`. It is over in the instant that it ends, whatever else is due. Before that, it asks the
auth server again at the time for it, or if a session wants it to. -/
def due (next : Option Nat) (ends : Deadline) (now : Nat) (requested : Bool) : Due :=
  let over := match ends with
    | .at_ time => decide (time ≤ now)
    | .never | .outOfRange => false
  let again := match next with
    | some time => decide (time ≤ now)
    | none => false
  if over then .expired else if again ∨ requested then .askAgain else .nothing

example : ¬ Ends (some 'b'.toNat) false := by decide
example : Ends (some '/'.toNat) false := by decide
example : ¬ Ends (some '/'.toNat) true := by decide
example : due (some 5) (.at_ 5) 5 true = .expired := by decide
example : due (some 5) (.at_ 6) 5 false = .askAgain := by decide

end Spec
