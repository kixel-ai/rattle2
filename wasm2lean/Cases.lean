/-!
Compares what the kernel has no view of. The theorems' bytes have to be the file's, and the definitions have to give what
Rattle's interpreter gave for each case.
-/

def digit (it : Char) : IO Nat :=
  if '0' ≤ it ∧ it ≤ '9' then return it.toNat - '0'.toNat
  else if 'a' ≤ it ∧ it ≤ 'f' then return it.toNat - 'a'.toNat + 10
  else throw <| .userError s!"{it} is no digit"

def bytes : List Char → IO (List Nat)
  | [] => return []
  | high :: low :: rest => return ((← digit high) * 16 + (← digit low)) :: (← bytes rest)
  | _ => throw <| .userError "half a byte"

/-- Folds numbers as each `leaf_cases` of rattle does. -/
def mix (hash : Nat) (numbers : List Nat) : Nat := numbers.foldl (fun hash number => (hash * 31 + number) % 2 ^ 64) hash

/-- `file` has to be `lifted`, and each definition has to give the answers in the file of its name for `cases.txt`. -/
def check (file : String) (lifted : List Nat) (definitions : List (String × (List Nat → Nat))) : IO Unit := do
  unless (← IO.FS.readBinFile file).toList.map (·.toNat) = lifted do
    throw <| .userError s!"{file} isn't what was lifted"
  let cases ← IO.FS.lines "cases.txt"
  if cases.isEmpty then throw <| .userError "there are no cases"
  for (name, definition) in definitions do
    let answers ← IO.FS.lines s!"{name}.txt"
    unless answers.size = cases.size do throw <| .userError s!"{name} has {answers.size} answers to {cases.size} cases"
    for (case, answer) in cases.zip answers do
      let got := definition (← bytes case.toList)
      unless toString got = answer do
        throw <| .userError s!"{case}: {name} is {got}, but Rattle's interpreter gave {answer}"
  IO.println s!"{file}: the bytes are the file's, and the definitions give Rattle's answers for all {cases.size} cases"
