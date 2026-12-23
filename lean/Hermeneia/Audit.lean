/-
Decides whether a compiled obligation establishes its verdict.

    LEAN_PATH=<library> lean --run lean/Hermeneia/Audit.lean <obligation.olean>

An obligation defines `move : Move` and proves a theorem `verdict`, whose type must be exactly
`move.Derivable` or `move.Unwarranted`. The audit prints `derivable` or `unwarranted` and exits with
0. It exits with 1, and prints the reason to stderr, if the obligation establishes neither, and with
2 if it cannot read the file or the library.

The obligation is read as data. None of it runs here, and the kernel checks each of its declarations
again, so nothing it prints, redefines or sets as an option can make up a verdict.

This file is trusted.
-/
import Lean.Replay
import Lean.Util.FoldConsts

open Lean

/-- The checker. An obligation may import this and nothing else, and so no reference proof. -/
def checker : Name := `Hermeneia.Check

/-- The axioms of Lean's own classical logic. `sorryAx` is not one of them, nor are the axioms that
trust compiled code (`native_decide`). -/
def foundation : List Name := [``propext, ``Classical.choice, ``Quot.sound]

/-- The axioms that a constant depends on, through everything it uses. A name that the kernel does not
know counts as one, although it should have refused it. -/
def axiomsBehind (env : Kernel.Environment) (constant : Name) : List Name := Id.run do
  let mut seen : NameSet := {}
  let mut next := [constant]
  let mut found := []
  repeat
    let name :: rest := next | break
    next := rest
    if seen.contains name then continue
    seen := seen.insert name
    match env.find? name with
    | some (.axiomInfo info) =>
      found := name :: found
      next := info.type.getUsedConstants.toList ++ next
    | some info => next := info.getUsedConstantsAsSet.toList ++ next
    | none => found := name :: found
  return found

/-- The verdict that the obligation establishes, or why it establishes none. -/
def audit (library : Environment) (obligation : ModuleData) : IO (Except String String) := do
  for i in obligation.imports do
    unless [`Init, checker].contains i.module do
      return .error s!"imports {i.module}"
  let new := (obligation.constNames.zip obligation.constants).foldl
    (fun all (name, info) => all.insert name info) ({} : Std.HashMap Name ConstantInfo)
  let some (.thmInfo verdict) := new[`verdict]?
    | return .error "there is no theorem `verdict`"
  unless (new[`move]?).any (· matches .defnInfo _) do
    return .error "there is no definition `move`"
  let some result := [("derivable", `Hermeneia.Move.Derivable),
      ("unwarranted", `Hermeneia.Move.Unwarranted)].find? fun (_, judgement) =>
        verdict.type == .app (.const judgement []) (.const `move [])
    | return .error "`verdict` is not a judgement about `move`"
  let checked ← try library.toKernelEnv.replay new
    catch problem => return .error s!"the kernel rejects it: {problem}"
  match (axiomsBehind checked `verdict).filter (!foundation.contains ·) with
  | [] => return .ok result.1
  | extra => return .error s!"depends on {", ".intercalate (extra.map toString)}"

def main (args : List String) : IO UInt32 := do
  let [file] := args
    | IO.eprintln "usage: Audit.lean <obligation.olean>"; return 2
  try
    initSearchPath (← findSysroot)
    let library ← importModules #[{ module := `Init }, { module := checker }] {}
    let (obligation, _) ← readModuleData file
    match ← audit library obligation with
    | .ok result => IO.println result; return 0
    | .error reason => IO.eprintln s!"rejected: {reason}"; return 1
  catch problem =>
    IO.eprintln s!"cannot audit {file}: {problem}"
    return 2
