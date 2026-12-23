/-
An unrelated argument, to show that the checker knows nothing about Aristotle. It has two types, a
declared subject, a relation and nested quantifiers.

Whoever reads any book is learned. There is a book that Diotima reads. So someone is learned.
-/
import Hermeneia.Check
open Hermeneia

def Reads (x y : Term) : Formula := .holds "Study.Reads" [x, y]
def Learned (x : Term) : Formula := .holds "Study.Learned" [x]
def diotima : Subject := ⟨"diotima", "Person"⟩
def book : Subject := ⟨"book", "Book"⟩

def move : Move where
  signature := {
    types := ["Person", "Book"]
    predicates := [("Study.Reads", ["Person", "Book"]), ("Study.Learned", ["Person"])]
    subjects := [diotima] }
  rules := [.impliesElim, .everyElim, .someIntro, .someElim]
  available := [
    ⟨"readers", .every "Person" (.every "Book"
      (.implies (Reads (.bound 1) (.bound 0)) (Learned (.bound 1))))⟩,
    ⟨"diotima_reads", .some "Book" (Reads (.subject diotima) (.bound 0))⟩]
  cites := ["readers", "diotima_reads"]
  target := .some "Person" (Learned (.bound 0))

def evidence : List Step := [
  ⟨"reads", .some "Book" (Reads (.subject diotima) (.bound 0)), .ground "diotima_reads"⟩,
  ⟨"this_book", Reads (.subject diotima) (.subject book), .suppose⟩,
  ⟨"all", .every "Person" (.every "Book"
    (.implies (Reads (.bound 1) (.bound 0)) (Learned (.bound 1)))), .ground "readers"⟩,
  ⟨"she", .every "Book" (.implies (Reads (.subject diotima) (.bound 0))
    (Learned (.subject diotima))), .everyElim "all" diotima⟩,
  ⟨"she_and_it", .implies (Reads (.subject diotima) (.subject book))
    (Learned (.subject diotima)), .everyElim "she" book⟩,
  ⟨"learned", Learned (.subject diotima), .impliesElim "she_and_it" "this_book"⟩,
  ⟨"she_is", Learned (.subject diotima), .someElim "reads" book "this_book" "learned"⟩,
  ⟨"someone", .some "Person" (Learned (.bound 0)), .someIntro "she_is" diotima⟩]

#eval move.checkDerivation evidence

theorem verdict : move.Derivable := Move.derivable evidence (by decide +kernel)
