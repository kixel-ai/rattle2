import Wasm
import Spec

/-!
`lean --run Check.lean varint.wasm FOLDER`: compares what the kernel has no view of. The theorem's bytes have to be the
file's, and the definition has to give what Rattle's interpreter gave for each case of rattle/varint/mir.
-/

def digit (it : Char) : IO Nat :=
  if '0' ≤ it ∧ it ≤ '9' then return it.toNat - '0'.toNat
  else if 'a' ≤ it ∧ it ≤ 'f' then return it.toNat - 'a'.toNat + 10
  else throw <| .userError s!"{it} is no digit"

def bytes : List Char → IO (List Nat)
  | [] => return []
  | high :: low :: rest => return ((← digit high) * 16 + (← digit low)) :: (← bytes rest)
  | _ => throw <| .userError "half a byte"

def main : List String → IO Unit
  | [file, folder] => do
    unless (← IO.FS.readBinFile file).toList.map (·.toNat) = Wasm.bytes do
      throw <| .userError s!"{file} isn't what was lifted"
    let cases ← IO.FS.lines s!"{folder}/cases.txt"
    let values ← IO.FS.lines s!"{folder}/value.txt"
    let rests ← IO.FS.lines s!"{folder}/rest.txt"
    unless cases.size = 531 ∧ values.size = 531 ∧ rests.size = 531 do throw <| .userError "not 531 cases"
    for ((case, value), rest) in (cases.zip values).zip rests do
      let input ← bytes case.toList
      unless toString (Spec.value input) = value ∧ toString (Spec.rest input) = rest do
        throw <| .userError s!"{case}: {Spec.value input} and {Spec.rest input}, but Rattle's interpreter gave {value} and {rest}"
    IO.println "the bytes are the file's, and the definition gives Rattle's answers for all 531 cases"
  | _ => throw <| .userError "varint.wasm FOLDER"
