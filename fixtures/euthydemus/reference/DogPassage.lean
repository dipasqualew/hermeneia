/-
References for the two moves about the dog in Euthydemus 298d-e (E14-02).

Written by hand from the edition. It is a test of the compiler's results and never an input to
them: nothing generated or trusted by Hermeneia may import this file. It needs only the Lean
prelude. The modelling is explained in ../README.md.

    lean fixtures/euthydemus/reference/DogPassage.lean
-/
namespace Reference.Euthydemus

/-- A classical first-order model for the exchange. Owning and being the father of are two
relations, and nothing connects them. -/
structure Model where
  Animal : Type
  ctesippus : Animal
  dog : Animal
  Puppy : Animal → Prop
  Owns : Animal → Animal → Prop
  FatherOf : Animal → Animal → Prop

/-- A sentence is given by the models in which it is true. -/
abbrev Sentence := Model → Prop

/-- "he has puppies", and "the dog is the father of them" -/
def fatherOfPuppies : Sentence := fun M => ∃ p, M.Puppy p ∧ M.FatherOf M.dog p

/-- "he is yours", as Ctesippus grants it of the dog he has -/
def isYours : Sentence := fun M => M.Owns M.ctesippus M.dog

/-- "he is a father" -/
def isAFather : Sentence := fun M => ∃ child, M.FatherOf M.dog child

/-- "he is a father, and he is yours" -/
def aFatherAndYours : Sentence := fun M => isAFather M ∧ isYours M

/-- "he is your father" -/
def yourFather : Sentence := fun M => M.FatherOf M.dog M.ctesippus

/-- The target is true in every model in which all the premises are true. -/
def Follows (premises : List Sentence) (target : Sentence) : Prop :=
  ∀ M, (∀ premise, premise ∈ premises → premise M) → target M

/-! ## The intermediate step -/

theorem a_father_and_yours_follows : Follows [fatherOfPuppies, isYours] aFatherAndYours := by
  intro M given
  have ⟨p, _, father⟩ : fatherOfPuppies M := given _ (.head _)
  exact ⟨⟨p, father⟩, given _ (.tail _ (.head _))⟩

/-! ## The disputed step -/

inductive Household
  | ctesippus | dog | puppy

/-- Ctesippus owns the dog, and the dog is the father of the puppy and of nobody else. -/
def household : Model where
  Animal := Household
  ctesippus := .ctesippus
  dog := .dog
  Puppy := fun x => x = .puppy
  Owns := fun x y => x = .ctesippus ∧ y = .dog
  FatherOf := fun x y => x = .dog ∧ y = .puppy

theorem household_satisfies_the_premises : fatherOfPuppies household ∧ isYours household :=
  ⟨⟨.puppy, rfl, rfl, rfl⟩, rfl, rfl⟩

theorem household_satisfies_the_intermediate_step : aFatherAndYours household :=
  ⟨⟨.puppy, rfl, rfl⟩, rfl, rfl⟩

theorem household_falsifies_the_target : ¬ yourFather household :=
  fun ⟨_, same⟩ => Household.noConfusion same

theorem your_father_does_not_follow :
    ¬ Follows [aFatherAndYours, fatherOfPuppies, isYours] yourFather := by
  intro follows
  apply household_falsifies_the_target
  apply follows
  intro premise listed
  cases listed with
  | head => exact household_satisfies_the_intermediate_step
  | tail _ rest =>
    cases rest with
    | head => exact household_satisfies_the_premises.1
    | tail _ rest =>
      cases rest with
      | head => exact household_satisfies_the_premises.2
      | tail _ rest => cases rest

/-! ## Audit

Each message must be exactly as written, or this file fails to check. An unfinished proof would add
`sorryAx`, and a fabricated axiom its own name. -/

/-- info: 'Reference.Euthydemus.a_father_and_yours_follows' does not depend on any axioms -/
#guard_msgs in #print axioms a_father_and_yours_follows

/-- info: 'Reference.Euthydemus.your_father_does_not_follow' does not depend on any axioms -/
#guard_msgs in #print axioms your_father_does_not_follow

end Reference.Euthydemus
