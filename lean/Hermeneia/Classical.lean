/-
The classical fragment: its language, its meaning, its rules, and the proof that the rules preserve
truth. docs/decisions/002-lean-derivability.md explains the choices.

This file is trusted. It mentions no example, and it must never import a reference proof.
-/
namespace Hermeneia

/-- A qualified name, as written in `.hn`. -/
abbrev Ident := String

/-! ## Language -/

/-- An entity with an identity and a type: a declared subject, or a witness taken in a derivation. -/
structure Subject where
  name : Ident
  type : Ident
deriving DecidableEq, Repr

/-- `bound n` belongs to the `n`th binder around it, counted from the innermost, which is 0. -/
inductive Term where
  | bound (binder : Nat)
  | subject (subject : Subject)
deriving DecidableEq, Repr

inductive Formula where
  | holds (predicate : Ident) (arguments : List Term)
  | and (left right : Formula)
  | implies (condition result : Formula)
  | not (body : Formula)
  | every (type : Ident) (body : Formula)
  | some (type : Ident) (body : Formula)
deriving DecidableEq, Repr

def Term.put (depth : Nat) (s : Subject) : Term → Term
  | bound n => if n = depth then subject s else bound n
  | subject t => subject t

/-- Substitutes `s` for the variable of the binder that is `depth` binders out. A subject has no
bound variables, so nothing can be captured. -/
def Formula.put (depth : Nat) (s : Subject) : Formula → Formula
  | holds p args => holds p (args.map (Term.put depth s))
  | and a b => and (a.put depth s) (b.put depth s)
  | implies a b => implies (a.put depth s) (b.put depth s)
  | not a => not (a.put depth s)
  | every t a => every t (a.put (depth + 1) s)
  | some t a => some t (a.put (depth + 1) s)

/-- The body of a quantified formula, said of `s`. -/
abbrev Formula.at (body : Formula) (s : Subject) : Formula := body.put 0 s

/-- `s` does not occur in the formula. -/
def Formula.lacks (s : Subject) : Formula → Bool
  | holds _ args => args.all (· != .subject s)
  | and a b | implies a b => a.lacks s && b.lacks s
  | not a | every _ a | some _ a => a.lacks s

structure Signature where
  types : List Ident
  /-- Each predicate, with the types of its arguments. -/
  predicates : List (Ident × List Ident)
  subjects : List Subject
deriving Repr

/-- The type of a term. `binders` has the types of the binders around it, innermost first. -/
def Term.type? (binders : List Ident) : Term → Option Ident
  | bound n => binders[n]?
  | subject s => s.type

/-- Every name is declared, every argument has the declared type and every variable has a binder. -/
def Formula.typed (sig : Signature) (permitted : Subject → Bool) (binders : List Ident) :
    Formula → Bool
  | holds p args =>
    sig.predicates.lookup p == Option.some (args.filterMap (Term.type? binders))
      && args.all fun
        | .bound n => n < binders.length
        | .subject s => permitted s
  | and a b | implies a b => a.typed sig permitted binders && b.typed sig permitted binders
  | not a => a.typed sig permitted binders
  | every t a | some t a => sig.types.contains t && a.typed sig permitted (t :: binders)

/-! ## Rules

These are the inference rules an author can enable. They are the ones the corpus needs: a rule is
added here only when an argument in it calls for one. -/

inductive Rule where
  | andIntro
  | impliesElim
  | everyElim
  | someIntro
  | someElim
  | andElimLeft
  | andElimRight
  | notIntro
deriving DecidableEq, Repr

/-- `Derives enabled grounds conclusion`: the enabled rules lead from the grounds to the conclusion.

`ground` and `weaken` are structural, and need no permission. They say only that a ground supports
itself, and that further grounds do no harm. -/
inductive Derives (enabled : List Rule) : List Formula → Formula → Prop where
  | ground : Derives enabled [a] a
  | weaken : Derives enabled Γ a → Γ ⊆ Δ → Derives enabled Δ a
  | andIntro : .andIntro ∈ enabled →
      Derives enabled Γ a → Derives enabled Δ b → Derives enabled (Γ ++ Δ) (.and a b)
  | impliesElim : .impliesElim ∈ enabled →
      Derives enabled Γ (.implies a b) → Derives enabled Δ a → Derives enabled (Γ ++ Δ) b
  | everyElim : .everyElim ∈ enabled →
      Derives enabled Γ (.every s.type a) → Derives enabled Γ (a.at s)
  | someIntro : .someIntro ∈ enabled →
      Derives enabled Γ (a.at s) → Derives enabled Γ (.some s.type a)
  /-- The witness `w` stands for an unknown thing, so nothing else may mention it. -/
  | someElim : .someElim ∈ enabled →
      Derives enabled Γ (.some w.type a) → Derives enabled (a.at w :: Δ) c →
      a.lacks w → c.lacks w → (∀ d ∈ Δ, d.lacks w) →
      Derives enabled (Γ ++ Δ) c
  | andElimLeft : .andElimLeft ∈ enabled →
      Derives enabled Γ (.and a b) → Derives enabled Γ a
  | andElimRight : .andElimRight ∈ enabled →
      Derives enabled Γ (.and a b) → Derives enabled Γ b
  /-- What leads to a contradiction is false. Nothing here concludes `a` from `not (not a)`. -/
  | notIntro : .notIntro ∈ enabled →
      Derives enabled (a :: Γ) b → Derives enabled (a :: Δ) (.not b) →
      Derives enabled (Γ ++ Δ) (.not a)

/-! ## Meaning -/

/-- A classical model. Every type has at least one thing, `anything`. A predicate may be true of
nothing, so "some B exists" is never true just because `B` is declared. -/
structure Model where
  Thing : Ident → Type
  anything : (type : Ident) → Thing type
  holds : Ident → List ((type : Ident) × Thing type) → Prop

namespace Model

abbrev Value (M : Model) := (type : Ident) × M.Thing type

/-- What each subject denotes. -/
abbrev Naming (M : Model) := (s : Subject) → M.Thing s.type

/-- A variable with no binder has an arbitrary value. Typed formulas contain none. -/
def value (M : Model) (names : M.Naming) (binders : List M.Value) : Term → M.Value
  | .bound n => binders[n]?.getD ⟨"", M.anything ""⟩
  | .subject s => ⟨s.type, names s⟩

def satisfies (M : Model) (names : M.Naming) (binders : List M.Value) : Formula → Prop
  | .holds p args => M.holds p (args.map (M.value names binders))
  | .and a b => M.satisfies names binders a ∧ M.satisfies names binders b
  | .implies a b => M.satisfies names binders a → M.satisfies names binders b
  | .not a => ¬ M.satisfies names binders a
  | .every t a => ∀ x : M.Thing t, M.satisfies names (⟨t, x⟩ :: binders) a
  | .some t a => ∃ x : M.Thing t, M.satisfies names (⟨t, x⟩ :: binders) a

end Model

/-- The conclusion is true in every model in which all the grounds are true. -/
def Follows (grounds : List Formula) (conclusion : Formula) : Prop :=
  ∀ (M : Model) (names : M.Naming),
    (∀ g ∈ grounds, M.satisfies names [] g) → M.satisfies names [] conclusion

/-! ## The rules preserve truth -/

namespace Model

theorem value_put (M : Model) (names : M.Naming) (s : Subject) (binders : List M.Value)
    (t : Term) :
    M.value names binders (t.put binders.length s)
      = M.value names (binders ++ [⟨s.type, names s⟩]) t := by
  cases t with
  | subject => rfl
  | bound n =>
    by_cases h : n = binders.length
    · simp [Term.put, value, h]
    · by_cases small : n < binders.length
      · simp [Term.put, value, h, List.getElem?_append_left small]
      · have : binders.length + 1 ≤ n := by omega
        simp [Term.put, value, h, this, Nat.le_of_succ_le this]

/-- Substituting a subject amounts to giving the variable what the subject denotes. -/
theorem satisfies_put (M : Model) (names : M.Naming) (s : Subject) (a : Formula) :
    ∀ binders : List M.Value,
      M.satisfies names binders (a.put binders.length s)
        ↔ M.satisfies names (binders ++ [⟨s.type, names s⟩]) a := by
  induction a with
  | holds p args =>
    intro binders
    have : (args.map (Term.put binders.length s)).map (M.value names binders)
        = args.map (M.value names (binders ++ [⟨s.type, names s⟩])) := by
      simp [value_put]
    simp only [Formula.put, satisfies, this]
  | and _ _ iha ihb => intro binders; simp only [Formula.put, satisfies, iha, ihb]
  | implies _ _ iha ihb => intro binders; simp only [Formula.put, satisfies, iha, ihb]
  | not _ ih => intro binders; simp only [Formula.put, satisfies, ih]
  | every t _ ih =>
    intro binders
    exact forall_congr' fun x => ih (⟨t, x⟩ :: binders)
  | some t _ ih =>
    intro binders
    exact exists_congr fun x => ih (⟨t, x⟩ :: binders)

/-- `names`, except that `s` denotes `x`. -/
def rename (M : Model) (names : M.Naming) (s : Subject) (x : M.Thing s.type) : M.Naming :=
  fun t => if h : t = s then h ▸ x else names t

/-- What `s` denotes makes no difference to a formula that lacks it. -/
theorem satisfies_rename (M : Model) (names : M.Naming) (s : Subject) (x : M.Thing s.type)
    (a : Formula) (fresh : a.lacks s) :
    ∀ binders, M.satisfies (M.rename names s x) binders a ↔ M.satisfies names binders a := by
  induction a with
  | holds p args =>
    intro binders
    have : args.map (M.value (M.rename names s x) binders)
        = args.map (M.value names binders) := by
      apply List.map_congr_left
      intro t mem
      cases t with
      | bound => rfl
      | subject t =>
        have : t ≠ s := by
          have := List.all_eq_true.mp fresh _ mem
          simpa using this
        simp [value, rename, this]
    simp only [satisfies, this]
  | and _ _ iha ihb =>
    simp only [Formula.lacks, Bool.and_eq_true] at fresh
    intro binders; simp only [satisfies, iha fresh.1, ihb fresh.2]
  | implies _ _ iha ihb =>
    simp only [Formula.lacks, Bool.and_eq_true] at fresh
    intro binders; simp only [satisfies, iha fresh.1, ihb fresh.2]
  | not _ ih => intro binders; simp only [satisfies, ih fresh]
  | every _ _ ih => intro binders; simp only [satisfies, ih fresh]
  | some _ _ ih => intro binders; simp only [satisfies, ih fresh]

end Model

/-- Whatever the rules derive is true wherever the grounds are. -/
theorem Derives.sound {enabled : List Rule} {grounds : List Formula} {conclusion : Formula}
    (derivation : Derives enabled grounds conclusion) : Follows grounds conclusion := by
  induction derivation with
  | ground => intro M names given; exact given _ (.head _)
  | weaken _ sub ih => intro M names given; exact ih M names fun g mem => given g (sub mem)
  | andIntro _ _ _ iha ihb =>
    intro M names given
    exact ⟨iha M names fun g mem => given g (List.mem_append_left _ mem),
      ihb M names fun g mem => given g (List.mem_append_right _ mem)⟩
  | impliesElim _ _ _ ihf iha =>
    intro M names given
    exact ihf M names (fun g mem => given g (List.mem_append_left _ mem))
      (iha M names fun g mem => given g (List.mem_append_right _ mem))
  | everyElim _ _ ih =>
    intro M names given
    exact (M.satisfies_put names _ _ []).mpr (ih M names given _)
  | someIntro _ _ ih =>
    intro M names given
    exact ⟨_, (M.satisfies_put names _ _ []).mp (ih M names given)⟩
  | @someElim _ a w _ c _ _ _ freshBody freshConclusion freshGrounds ihs ihc =>
    intro M names given
    have ⟨x, holds⟩ := ihs M names fun g mem => given g (List.mem_append_left _ mem)
    apply (M.satisfies_rename names w x c freshConclusion []).mp
    apply ihc M (M.rename names w x)
    intro g mem
    cases mem with
    | head =>
      apply (M.satisfies_put _ w a []).mpr
      have : M.rename names w x w = x := by simp [Model.rename]
      rw [this]
      exact (M.satisfies_rename names w x a freshBody _).mpr holds
    | tail _ mem =>
      exact (M.satisfies_rename names w x g (freshGrounds g mem) []).mpr
        (given g (List.mem_append_right _ mem))
  | andElimLeft _ _ ih => intro M names given; exact (ih M names given).1
  | andElimRight _ _ ih => intro M names given; exact (ih M names given).2
  | @notIntro a Γ b Δ _ _ _ affirmed denied =>
    intro M names given supposed
    apply denied M names
    · intro g mem
      cases mem with
      | head => exact supposed
      | tail _ mem => exact given g (List.mem_append_right _ mem)
    · apply affirmed M names
      intro g mem
      cases mem with
      | head => exact supposed
      | tail _ mem => exact given g (List.mem_append_left _ mem)

end Hermeneia
