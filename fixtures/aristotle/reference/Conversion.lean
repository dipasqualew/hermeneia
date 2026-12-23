/-
References for the conversions in Prior Analytics I.2: the universal affirmative (E13-01), then the
universal negative, the particular affirmative and the particular negative (E14-01).

Written by hand from the edition. It is a test of the compiler's results and never an input to
them: nothing generated or trusted by Hermeneia may import this file. It needs only the Lean
prelude. The modelling is explained in ../README.md.

    lean fixtures/aristotle/reference/Conversion.lean
-/
namespace Reference.Aristotle

/-- A classical first-order model for two terms. Something exists, but perhaps no `B` or no `A`. -/
structure Model where
  Thing : Type
  nonempty : Nonempty Thing
  A : Thing → Prop
  B : Thing → Prop

/-- A sentence is given by the models in which it is true. -/
abbrev Sentence := Model → Prop

/-- "every B is A" -/
def everyBIsA : Sentence := fun M => ∀ x, M.B x → M.A x

/-- "some A is B" -/
def someAIsB : Sentence := fun M => ∃ x, M.A x ∧ M.B x

/-- The existence commitment. It is editorial: the passage does not state it. -/
def someBExists : Sentence := fun M => ∃ x, M.B x

/-- The target is true in every model in which all the premises are true. -/
def Follows (premises : List Sentence) (target : Sentence) : Prop :=
  ∀ M, (∀ premise, premise ∈ premises → premise M) → target M

/-! ## With the existence commitment -/

/-- The witness `b` comes from `someBExists`. The universal premise then makes it an `A`. -/
theorem converts_with_existence : Follows [everyBIsA, someBExists] someAIsB := by
  intro M given
  have every : everyBIsA M := given _ (.head _)
  have ⟨b, isB⟩ : someBExists M := given _ (.tail _ (.head _))
  exact ⟨b, every b isB, isB⟩

/-! ## Without it -/

/-- One thing, which is `A`. Nothing is `B`. -/
def noB : Model where
  Thing := Unit
  nonempty := ⟨()⟩
  A := fun _ => True
  B := fun _ => False

theorem noB_satisfies_the_universal : everyBIsA noB := fun _ isB => isB.elim

theorem noB_falsifies_the_target : ¬ someAIsB noB := fun ⟨_, _, isB⟩ => isB

/-- So `noB` is no countermodel to the first run. -/
theorem noB_falsifies_existence : ¬ someBExists noB := fun ⟨_, isB⟩ => isB

theorem does_not_convert_without_existence : ¬ Follows [everyBIsA] someAIsB := by
  intro follows
  apply noB_falsifies_the_target
  apply follows
  intro premise listed
  cases listed with
  | head => exact noB_satisfies_the_universal
  | tail _ rest => cases rest

/-! ## The universal negative -/

/-- "some B is A" -/
def someBIsA : Sentence := fun M => ∃ x, M.B x ∧ M.A x

/-- "no B is A" -/
def noBIsA : Sentence := fun M => ¬ someBIsA M

/-- "neither can any A be B" -/
def noAIsB : Sentence := fun M => ¬ someAIsB M

/-- Aristotle's argument: an `A` that is `B`, say `c`, would be a `B` that is `A`. -/
theorem universal_negative_converts : Follows [noBIsA] noAIsB := by
  intro M given ⟨c, isA, isB⟩
  exact given _ (.head _) ⟨c, isB, isA⟩

/-- "Every B is not A" says the same as "no B is A", so that choice cannot change the result. -/
theorem universal_negative_as_every (M : Model) : noBIsA M ↔ ∀ x, M.B x → ¬ M.A x :=
  ⟨fun none x isB isA => none ⟨x, isB, isA⟩, fun every ⟨x, isB, isA⟩ => every x isB isA⟩

/-! ## The particular affirmative -/

theorem particular_affirmative_converts : Follows [someBIsA] someAIsB := by
  intro M given
  have ⟨b, isB, isA⟩ : someBIsA M := given _ (.head _)
  exact ⟨b, isA, isB⟩

/-! ## The particular negative -/

/-- "some B is not A" -/
def someBIsNotA : Sentence := fun M => ∃ x, M.B x ∧ ¬ M.A x

/-- "some of the As should not be B" -/
def someAIsNotB : Sentence := fun M => ∃ x, M.A x ∧ ¬ M.B x

/-- Aristotle's terms. `true` is a man, and `false` another animal. `B` is animal, `A` is man. -/
def animals : Model where
  Thing := Bool
  nonempty := ⟨true⟩
  A := fun x => x = true
  B := fun _ => True

theorem particular_negative_does_not_convert : ¬ Follows [someBIsNotA] someAIsNotB := by
  intro follows
  have ⟨_, _, notAnimal⟩ : someAIsNotB animals := by
    apply follows
    intro premise listed
    cases listed with
    | head => exact ⟨false, trivial, Bool.noConfusion⟩
    | tail _ rest => cases rest
  exact notAnimal trivial

/-! ## Audit

Each message must be exactly as written, or this file fails to check. An unfinished proof would add
`sorryAx`, and a fabricated axiom its own name. -/

/-- info: 'Reference.Aristotle.converts_with_existence' does not depend on any axioms -/
#guard_msgs in #print axioms converts_with_existence

/-- info: 'Reference.Aristotle.does_not_convert_without_existence' does not depend on any axioms -/
#guard_msgs in #print axioms does_not_convert_without_existence

/-- info: 'Reference.Aristotle.noB_falsifies_existence' does not depend on any axioms -/
#guard_msgs in #print axioms noB_falsifies_existence

/-- info: 'Reference.Aristotle.universal_negative_converts' does not depend on any axioms -/
#guard_msgs in #print axioms universal_negative_converts

/-- info: 'Reference.Aristotle.universal_negative_as_every' does not depend on any axioms -/
#guard_msgs in #print axioms universal_negative_as_every

/-- info: 'Reference.Aristotle.particular_affirmative_converts' does not depend on any axioms -/
#guard_msgs in #print axioms particular_affirmative_converts

/-- info: 'Reference.Aristotle.particular_negative_does_not_convert' does not depend on any axioms -/
#guard_msgs in #print axioms particular_negative_does_not_convert

end Reference.Aristotle
