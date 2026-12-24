import Wasm
import Spec
import Cases

/-- What `leaf_cases` of rattle/moq_auth gives. -/
def answer : List Nat → Nat
  | a :: b :: c :: d :: e :: f :: _ =>
    let asked := Spec.asked (a % 2 = 1) b c
    let ends := if Spec.Ends (if b % 4 ≠ 0 then some (if d % 3 = 0 then '/'.toNat else d) else none) (c % 2 = 1) then 1 else 0
    let deadline := if e % 3 = 0 then .never else if e % 3 = 1 then .at_ (b % 5) else .outOfRange
    let due := match Spec.due (if d % 2 = 1 then some (a % 5) else none) deadline (c % 5) (f % 2 = 1) with
      | .nothing => 0
      | .askAgain => 1
      | .expired => 2
    mix 1 [asked, ends, due]
  | _ => 0

def main : IO Unit := check "auth.wasm" Wasm.bytes [("leaf_cases", answer)]
