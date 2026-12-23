/-
Aristotle's conversion with the existence commitment, given directly to the checker. The compiler
will generate files of this form from `.hn` (E13-04). The reading is in fixtures/aristotle/README.md.
-/
import Hermeneia.Check
open Hermeneia

def A (x : Term) : Formula := .holds "Aristotle.A" [x]
def B (x : Term) : Formula := .holds "Aristotle.B" [x]
def b : Subject := ⟨"b", "Thing"⟩

def move : Move where
  signature := {
    types := ["Thing"]
    predicates := [("Aristotle.A", ["Thing"]), ("Aristotle.B", ["Thing"])]
    subjects := [] }
  rules := [.andIntro, .impliesElim, .everyElim, .someIntro, .someElim]
  available := [
    ⟨"every_B_is_A", .every "Thing" (.implies (B (.bound 0)) (A (.bound 0)))⟩,
    ⟨"some_B_exists", .some "Thing" (B (.bound 0))⟩]
  cites := ["every_B_is_A", "some_B_exists"]
  target := .some "Thing" (.and (A (.bound 0)) (B (.bound 0)))

def evidence : List Step := [
  ⟨"exists", .some "Thing" (B (.bound 0)), .ground "some_B_exists"⟩,
  ⟨"b_is_B", B (.subject b), .suppose⟩,
  ⟨"every", .every "Thing" (.implies (B (.bound 0)) (A (.bound 0))), .ground "every_B_is_A"⟩,
  ⟨"if_b", .implies (B (.subject b)) (A (.subject b)), .everyElim "every" b⟩,
  ⟨"b_is_A", A (.subject b), .impliesElim "if_b" "b_is_B"⟩,
  ⟨"both", .and (A (.subject b)) (B (.subject b)), .andIntro "b_is_A" "b_is_B"⟩,
  ⟨"some_A_is_B", .some "Thing" (.and (A (.bound 0)) (B (.bound 0))), .someIntro "both" b⟩,
  ⟨"converts", .some "Thing" (.and (A (.bound 0)) (B (.bound 0))),
    .someElim "exists" b "b_is_B" "some_A_is_B"⟩]

#eval move.checkDerivation evidence

theorem verdict : move.Derivable :=
  Move.derivable evidence (by decide +kernel)
