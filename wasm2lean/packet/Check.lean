import Statement
import Cases

/-- What `leaf_cases` of rattle/kuic_wire gives, which makes a packet of each case. -/
def answer : List Nat → Nat
  | grease :: first :: version :: dst :: src :: rest =>
    let packet := [first, 0, 0, 0, version % 3, dst % 22] ++ rest.take (dst % 22) ++ [src % 22] ++ rest.drop (dst % 22)
    match Spec.header (grease % 2 = 1) packet with
    | some header => mix 1 (Packet.numbers header)
    | none => 1
  | _ => 0

def main : IO Unit := check "packet.wasm" Wasm.bytes [("leaf_cases", answer)]
