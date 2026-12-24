import Statement
import Cases

/-- What `leaf_cases` of rattle/moq_wire gives, of which the first byte picks the version. -/
def answer : List Nat → Nat
  | version :: rest =>
    let group := match Spec.group (version % 10) rest with
      | some it => mix 1 (Lite.groupNumbers rest.length it)
      | none => 1
    match Spec.datagram (version % 10) rest with
    | some it => mix group (Lite.datagramNumbers rest.length it)
    | none => group
  | [] => 0

def main : IO Unit := check "lite.wasm" Wasm.bytes [("leaf_cases", answer)]
