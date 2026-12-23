/-
The same conversion without the existence commitment. The move differs from the one in
WithExistence.lean only in its grounds, and the evidence is a model in which nothing is B.
-/
import Hermeneia.Check
open Hermeneia

def A (x : Term) : Formula := .holds "Aristotle.A" [x]
def B (x : Term) : Formula := .holds "Aristotle.B" [x]

def move : Move where
  signature := {
    types := ["Thing"]
    predicates := [("Aristotle.A", ["Thing"]), ("Aristotle.B", ["Thing"])]
    subjects := [] }
  rules := [.andIntro, .impliesElim, .everyElim, .someIntro, .someElim]
  available := [
    ⟨"every_B_is_A", .every "Thing" (.implies (B (.bound 0)) (A (.bound 0)))⟩]
  cites := ["every_B_is_A"]
  target := .some "Thing" (.and (A (.bound 0)) (B (.bound 0)))

def evidence : Countermodel where
  things := [("Thing", ["a"])]
  facts := [("Aristotle.A", ["a"])]

#eval move.checkCountermodel evidence

theorem verdict : move.Unwarranted :=
  Move.unwarranted evidence (by decide +kernel)
