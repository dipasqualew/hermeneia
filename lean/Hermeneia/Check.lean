/-
Checks the evidence supplied for a move: a derivation, or a finite countermodel. Each check returns
the first thing that is wrong, and each has a proof that evidence it accepts establishes the
judgement. Nothing here searches for evidence.

This file is trusted. It mentions no example, and it must never import a reference proof.
-/
import Hermeneia.Classical

namespace Hermeneia

/-- A proposition available to a move, under the ID by which the move can cite it. -/
structure Ground where
  id : Ident
  formula : Formula
deriving DecidableEq, Repr

/-- What is to be judged. It is fixed before any evidence is considered. -/
structure Move where
  signature : Signature
  /-- The rules that the author has enabled. -/
  rules : List Rule
  /-- Everything established or assumed before the move. -/
  available : List Ground
  /-- The IDs of the grounds that the move rests on. Evidence can use no others. -/
  cites : List Ident
  target : Formula
deriving Repr

inductive Problem where
  -- The move itself
  | duplicateId (id : Ident)
  | unknownGround (id : Ident)
  | undeclaredType (subject : Subject)
  | illTyped (place : Ident) (formula : Formula)
  -- A derivation
  | noSteps
  | ruleNotEnabled (step : Ident) (rule : Rule)
  | groundNotCited (step ground : Ident)
  | stepNotAvailable (step cited : Ident)
  | wrongForm (step cited : Ident) (expected : String) (actual : Formula)
  | wrongType (step : Ident) (expected actual : Ident)
  | mismatch (step : Ident) (expected actual : Formula)
  | notAnAssumption (step cited : Ident)
  | witnessNotFresh (step : Ident) (witness : Subject) (occursIn : Formula)
  | assumptionNotDischarged (step : Ident)
  | wrongConclusion (step : Ident) (expected actual : Formula)
  -- A countermodel
  | emptyType (type : Ident)
  | noDenotation (subject : Subject)
  | badFact (predicate : Ident) (arguments : List Ident)
  | groundFalse (ground : Ident)
  | targetTrue
deriving DecidableEq, Repr

namespace Move

/-- The grounds that the move cites. -/
def grounds (m : Move) : List Ground := m.available.filter fun g => m.cites.contains g.id

def premises (m : Move) : List Formula := m.grounds.map (·.formula)

/-- Grounds and targets mention declared subjects only. -/
def states (m : Move) (a : Formula) : Bool :=
  a.typed m.signature m.signature.subjects.contains []

/-- The first ID that occurs twice. -/
def repeated? : List Ident → Option Ident
  | [] => none
  | id :: rest => if rest.contains id then some id else repeated? rest

/-- What is wrong with the statement of the move, whatever the evidence. -/
def fault? (m : Move) : Option Problem :=
  (repeated? (m.available.map (·.id))).map Problem.duplicateId
    <|> (repeated? (m.signature.predicates.map (·.1))).map Problem.duplicateId
    <|> (repeated? (m.signature.subjects.map (·.name))).map Problem.duplicateId
    <|> (m.signature.subjects.find? (!m.signature.types.contains ·.type)).map
      Problem.undeclaredType
    <|> (m.cites.find? fun id => m.available.all (·.id != id)).map Problem.unknownGround
    <|> (m.available.find? (!m.states ·.formula)).map (fun g => Problem.illTyped g.id g.formula)
    <|> if m.states m.target then none else some (Problem.illTyped "target" m.target)

/-- The enabled rules lead from the cited grounds to the target. -/
def Derivable (m : Move) : Prop := m.fault? = none ∧ Derives m.rules m.premises m.target

/-- No derivation from the cited grounds reaches the target, whichever of the rules are enabled. The
scope is those grounds alone: another ground might still supply the warrant. -/
def Unwarranted (m : Move) : Prop :=
  m.fault? = none ∧ ∀ rules : List Rule, ¬ Derives rules m.premises m.target

end Move

/-! ## Derivations -/

/-- Why a step holds. Every name except a ground's is the ID of an earlier step. -/
inductive Reason where
  /-- Repeats a cited ground. -/
  | ground (id : Ident)
  /-- Supposes something, which a later `someElim` or `notIntro` has to discharge. -/
  | suppose
  | andIntro (left right : Ident)
  | impliesElim (conditional condition : Ident)
  | everyElim (universal : Ident) (subject : Subject)
  | someIntro (instance_ : Ident) (subject : Subject)
  /-- Concludes what `conclusion` concludes, no longer supposing `supposition`. -/
  | someElim (existential : Ident) (witness : Subject) (supposition conclusion : Ident)
  | andElimLeft (conjunction : Ident)
  | andElimRight (conjunction : Ident)
  /-- Denies `supposition`, because `denial` denies what `affirmation` concludes. -/
  | notIntro (supposition affirmation denial : Ident)
deriving Repr

structure Step where
  id : Ident
  concludes : Formula
  reason : Reason
deriving Repr

/-- A step that has checked. -/
structure Line where
  id : Ident
  formula : Formula
  /-- The grounds and undischarged suppositions behind it. -/
  rests : List Ground
  supposed : Bool := false

/-- What the line rests on, apart from this supposition. -/
def Line.without (l supposition : Line) : List Ground :=
  l.rests.filter (· ≠ ⟨supposition.id, supposition.formula⟩)

namespace Check

/-- Goes on only if `ok`. -/
def require (ok : Bool) (problem : Problem) : Except Problem Unit :=
  if ok then .ok () else .error problem

def find (lines : List Line) (step cited : Ident) : Except Problem Line :=
  match lines.find? (·.id == cited) with
  | some line => .ok line
  | none => .error (.stepNotAvailable step cited)

/-- What the reason yields, and what that rests on. `s.concludes` is compared with it later, except
that `someIntro` needs it to know which formula to generalise. -/
def yields (m : Move) (lines : List Line) (s : Step) : Except Problem (Formula × List Ground) := do
  let rule (r : Rule) := require (m.rules.contains r) (.ruleNotEnabled s.id r)
  match s.reason with
  | .ground id =>
    match m.grounds.find? (·.id == id) with
    | some g => return (g.formula, [g])
    | none => throw <|
      if m.available.any (·.id == id) then .groundNotCited s.id id else .unknownGround id
  | .suppose => return (s.concludes, [⟨s.id, s.concludes⟩])
  | .andIntro left right =>
    rule .andIntro
    let left ← find lines s.id left
    let right ← find lines s.id right
    return (.and left.formula right.formula, left.rests ++ right.rests)
  | .impliesElim conditional condition =>
    rule .impliesElim
    let conditional ← find lines s.id conditional
    let condition ← find lines s.id condition
    match conditional.formula with
    | .implies a b =>
      require (condition.formula = a) (.mismatch s.id a condition.formula)
      return (b, conditional.rests ++ condition.rests)
    | other => throw (.wrongForm s.id conditional.id "implies" other)
  | .everyElim universal subject =>
    rule .everyElim
    let universal ← find lines s.id universal
    match universal.formula with
    | .every type a =>
      require (subject.type = type) (.wrongType s.id type subject.type)
      return (a.at subject, universal.rests)
    | other => throw (.wrongForm s.id universal.id "every" other)
  | .someIntro inst subject =>
    rule .someIntro
    let inst ← find lines s.id inst
    match s.concludes with
    | .some type a =>
      require (subject.type = type) (.wrongType s.id type subject.type)
      require (inst.formula = a.at subject) (.mismatch s.id (a.at subject) inst.formula)
      return (.some type a, inst.rests)
    | other => throw (.wrongForm s.id s.id "some" other)
  | .someElim existential w supposition conclusion =>
    rule .someElim
    let existential ← find lines s.id existential
    let supposition ← find lines s.id supposition
    let conclusion ← find lines s.id conclusion
    match existential.formula with
    | .some type a =>
      require (w.type = type) (.wrongType s.id type w.type)
      require supposition.supposed (.notAnAssumption s.id supposition.id)
      require (supposition.formula = a.at w) (.mismatch s.id (a.at w) supposition.formula)
      let others := conclusion.rests.filter (· ≠ ⟨supposition.id, a.at w⟩)
      match (existential.formula :: conclusion.formula :: others.map (·.formula)).find?
        (!·.lacks w) with
      | some occursIn => throw (.witnessNotFresh s.id w occursIn)
      | none => return (conclusion.formula, existential.rests ++ others)
    | other => throw (.wrongForm s.id existential.id "some" other)
  | .andElimLeft conjunction =>
    rule .andElimLeft
    let conjunction ← find lines s.id conjunction
    match conjunction.formula with
    | .and a _ => return (a, conjunction.rests)
    | other => throw (.wrongForm s.id conjunction.id "and" other)
  | .andElimRight conjunction =>
    rule .andElimRight
    let conjunction ← find lines s.id conjunction
    match conjunction.formula with
    | .and _ b => return (b, conjunction.rests)
    | other => throw (.wrongForm s.id conjunction.id "and" other)
  | .notIntro supposition affirmation denial =>
    rule .notIntro
    let supposition ← find lines s.id supposition
    let affirmation ← find lines s.id affirmation
    let denial ← find lines s.id denial
    require supposition.supposed (.notAnAssumption s.id supposition.id)
    match denial.formula with
    | .not b =>
      require (affirmation.formula = b) (.mismatch s.id b affirmation.formula)
      let others := affirmation.without supposition ++ denial.without supposition
      return (.not supposition.formula, others)
    | other => throw (.wrongForm s.id denial.id "not" other)

def step (m : Move) (lines : List Line) (s : Step) : Except Problem Line := do
  require (lines.all (·.id != s.id) && m.available.all (·.id != s.id)) (.duplicateId s.id)
  -- A step may name a witness as well as the declared subjects.
  require (s.concludes.typed m.signature (m.signature.types.contains ·.type) [])
    (.illTyped s.id s.concludes)
  let (formula, rests) ← yields m lines s
  require (s.concludes = formula) (.mismatch s.id formula s.concludes)
  return { id := s.id, formula, rests, supposed := s.reason matches .suppose }

/-- Checks the steps in order. The result has the latest line first. -/
def steps (m : Move) : List Line → List Step → Except Problem (List Line)
  | lines, [] => .ok lines
  | lines, s :: rest => do steps m ((← step m lines s) :: lines) rest

end Check

/-- Checks a derivation, whose last step must conclude the target. Returns the IDs of the grounds
that it uses. -/
def Move.checkDerivation (m : Move) (evidence : List Step) : Except Problem (List Ident) := do
  match m.fault? with
  | some problem => throw problem
  | none =>
    match ← Check.steps m [] evidence with
    | [] => throw .noSteps
    | last :: _ =>
      match last.rests.find? (!m.grounds.contains ·) with
      | some supposition => throw (.assumptionNotDischarged supposition.id)
      | none =>
        Check.require (last.formula = m.target) (.wrongConclusion last.id m.target last.formula)
        return (last.rests.map (·.id)).eraseDups

namespace Check

/-- The line's formula can be derived from what the line rests on. -/
def Line.Sound (m : Move) (l : Line) : Prop :=
  Derives m.rules (l.rests.map (·.formula)) l.formula

theorem require_ok {ok : Bool} {p : Problem} {u : Unit} (h : require ok p = .ok u) : ok = true := by
  unfold require at h; split at h
  · assumption
  · cases h

theorem bind_ok {α β : Type} {x : Except Problem α} {f : α → Except Problem β} {b : β}
    (h : (x >>= f) = .ok b) : ∃ a, x = .ok a ∧ f a = .ok b := by
  cases x with
  | error => cases h
  | ok a => exact ⟨a, rfl, h⟩

theorem isOk_iff {α : Type} {x : Except Problem α} : x.isOk ↔ ∃ a, x = .ok a := by
  cases x <;> simp [Except.isOk, Except.toBool]

theorem find_sound {m : Move} {lines : List Line} (sound : ∀ l ∈ lines, Line.Sound m l)
    {step cited : Ident} {l : Line} (h : find lines step cited = .ok l) : Line.Sound m l := by
  unfold find at h; split at h
  · next found => cases h; exact sound _ (List.mem_of_find?_eq_some found)
  · cases h

/-- Setting a supposition apart loses nothing. -/
theorem without_sound {m : Move} {l supposition : Line} (sound : Line.Sound m l) :
    Derives m.rules (supposition.formula :: (l.without supposition).map (·.formula))
      l.formula := by
  refine .weaken sound fun a mem => ?_
  have ⟨g, inRests, eq⟩ := List.mem_map.mp mem
  rw [← eq]
  by_cases isIt : g = ⟨supposition.id, supposition.formula⟩
  · rw [isIt]; exact .head _
  · exact .tail _ (List.mem_map.mpr ⟨g, by simp [Line.without, inRests, isIt], rfl⟩)

theorem yields_sound {m : Move} {lines : List Line} (sound : ∀ l ∈ lines, Line.Sound m l)
    {s : Step} {a : Formula} {rests : List Ground} (h : yields m lines s = .ok (a, rests)) :
    Derives m.rules (rests.map (·.formula)) a := by
  unfold yields at h
  split at h
  · split at h
    · cases h; exact .ground
    · cases h
  · cases h; exact .ground
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨l, hl, h⟩ := bind_ok h
    have ⟨r, hr, h⟩ := bind_ok h
    cases h
    rw [List.map_append]
    exact .andIntro (by simpa using require_ok enabled) (find_sound sound hl) (find_sound sound hr)
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨f, hf, h⟩ := bind_ok h
    have ⟨c, hc, h⟩ := bind_ok h
    split at h
    · next form =>
      have ⟨_, same, h⟩ := bind_ok h
      cases h
      have hf := find_sound sound hf
      have hc := find_sound sound hc
      have same := require_ok same
      simp only [decide_eq_true_eq] at same
      unfold Line.Sound at hf hc
      rw [form] at hf; rw [same] at hc
      rw [List.map_append]
      exact .impliesElim (by simpa using require_ok enabled) hf hc
    · cases h
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨u, hu, h⟩ := bind_ok h
    split at h
    · next form =>
      have ⟨_, same, h⟩ := bind_ok h
      cases h
      have hu := find_sound sound hu
      have same := require_ok same
      simp only [decide_eq_true_eq] at same
      unfold Line.Sound at hu
      rw [form, ← same] at hu
      exact .everyElim (by simpa using require_ok enabled) hu
    · cases h
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨i, hi, h⟩ := bind_ok h
    split at h
    · have ⟨_, same, h⟩ := bind_ok h
      have ⟨_, inst, h⟩ := bind_ok h
      cases h
      have hi := find_sound sound hi
      have same := require_ok same
      have inst := require_ok inst
      simp only [decide_eq_true_eq] at same inst
      unfold Line.Sound at hi
      rw [inst] at hi
      rw [← same]
      exact .someIntro (by simpa using require_ok enabled) hi
    · cases h
  · next w _ _ _ =>
    have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨e, he, h⟩ := bind_ok h
    have ⟨p, hp, h⟩ := bind_ok h
    have ⟨c, hc, h⟩ := bind_ok h
    split at h
    · next body form =>
      have ⟨_, same, h⟩ := bind_ok h
      have ⟨_, _, h⟩ := bind_ok h
      have ⟨_, _, h⟩ := bind_ok h
      have same := require_ok same
      simp only [decide_eq_true_eq] at same
      dsimp only at h
      split at h
      · cases h
      · next fresh =>
        cases h
        have he := find_sound sound he
        have hc := find_sound sound hc
        unfold Line.Sound at he hc
        rw [form, ← same] at he
        simp only [List.find?_eq_none, List.mem_cons, form] at fresh
        rw [List.map_append]
        refine .someElim (by simpa using require_ok enabled) he (.weaken hc ?_) ?_ ?_ ?_
        · intro x mem
          have ⟨g, inRests, eq⟩ := List.mem_map.mp mem
          rw [← eq]
          by_cases isIt : g = ⟨p.id, body.at w⟩
          · rw [isIt]; exact .head _
          · exact .tail _ (List.mem_map.mpr ⟨g, by simp [inRests, isIt], rfl⟩)
        · simpa [Formula.lacks] using fresh _ (.inl rfl)
        · simpa using fresh _ (.inr (.inl rfl))
        · intro d mem
          simpa using fresh d (.inr (.inr mem))
    · cases h
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨c, hc, h⟩ := bind_ok h
    split at h
    · next form =>
      cases h
      have hc := find_sound sound hc
      unfold Line.Sound at hc
      rw [form] at hc
      exact .andElimLeft (by simpa using require_ok enabled) hc
    · cases h
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨c, hc, h⟩ := bind_ok h
    split at h
    · next form =>
      cases h
      have hc := find_sound sound hc
      unfold Line.Sound at hc
      rw [form] at hc
      exact .andElimRight (by simpa using require_ok enabled) hc
    · cases h
  · have ⟨_, enabled, h⟩ := bind_ok h
    have ⟨p, _, h⟩ := bind_ok h
    have ⟨y, hy, h⟩ := bind_ok h
    have ⟨n, hn, h⟩ := bind_ok h
    have ⟨_, _, h⟩ := bind_ok h
    split at h
    · next form =>
      have ⟨_, same, h⟩ := bind_ok h
      cases h
      have hy := without_sound (supposition := p) (find_sound sound hy)
      have hn := without_sound (supposition := p) (find_sound sound hn)
      have same := require_ok same
      simp only [decide_eq_true_eq] at same
      rw [same] at hy
      rw [form] at hn
      rw [List.map_append]
      exact .notIntro (by simpa using require_ok enabled) hy hn
    · cases h

theorem step_sound {m : Move} {lines : List Line} (sound : ∀ l ∈ lines, Line.Sound m l)
    {s : Step} {l : Line} (h : step m lines s = .ok l) : Line.Sound m l := by
  unfold step at h
  have ⟨_, _, h⟩ := bind_ok h
  have ⟨_, _, h⟩ := bind_ok h
  have ⟨(a, rests), yielded, h⟩ := bind_ok h
  have ⟨_, _, h⟩ := bind_ok h
  cases h
  exact yields_sound sound yielded

theorem steps_sound {m : Move} (rest : List Step) :
    ∀ {lines result : List Line}, (∀ l ∈ lines, Line.Sound m l) →
      steps m lines rest = .ok result → ∀ l ∈ result, Line.Sound m l := by
  induction rest with
  | nil => intro _ _ sound h; cases h; exact sound
  | cons s rest ih =>
    intro lines result sound h
    have ⟨line, checked, h⟩ := bind_ok h
    refine ih ?_ h
    intro l mem
    cases mem with
    | head => exact step_sound sound checked
    | tail _ mem => exact sound l mem

end Check

/-- A derivation that checks establishes the judgement, for exactly this move. -/
theorem Move.derivable {m : Move} (evidence : List Step)
    (checks : (m.checkDerivation evidence).isOk) : m.Derivable := by
  have ⟨_, checks⟩ := Check.isOk_iff.mp checks
  unfold checkDerivation at checks
  split at checks
  · cases checks
  · next noFault =>
    refine ⟨noFault, ?_⟩
    have ⟨lines, checked, h⟩ := Check.bind_ok checks
    split at h
    · cases h
    · next last _ =>
      split at h
      · cases h
      · next cited =>
        have ⟨_, same, _⟩ := Check.bind_ok h
        have same : last.formula = m.target := by simpa using Check.require_ok same
        have sound := Check.steps_sound evidence (by simp) checked last (.head _)
        unfold Check.Line.Sound at sound
        rw [same] at sound
        refine .weaken sound fun a mem => ?_
        have ⟨g, inRests, eq⟩ := List.mem_map.mp mem
        have := List.find?_eq_none.mp cited g inRests
        exact List.mem_map.mpr ⟨g, by simpa using this, eq⟩

/-! ## Countermodels -/

/-- A finite model, given as data. An atomic proposition that is not listed is false. -/
structure Countermodel where
  /-- The things of each type. -/
  things : List (Ident × List Ident)
  /-- The thing that each declared subject is. -/
  subjects : List (Ident × Ident) := []
  /-- The atomic propositions that are true: a predicate, and the things it is true of. -/
  facts : List (Ident × List Ident)
deriving Repr

namespace Countermodel

/-- `checkCountermodel` rejects a type without things, so `"?"` is never seen in an accepted
countermodel. It only makes the definition total. -/
def domain (c : Countermodel) (type : Ident) : List Ident :=
  match c.things.lookup type with
  | some (x :: rest) => x :: rest
  | _ => ["?"]

theorem domain_nonempty (c : Countermodel) (type : Ident) : c.domain type ≠ [] := by
  unfold domain; split <;> simp

def anything (c : Countermodel) (type : Ident) : { x // x ∈ c.domain type } :=
  ⟨(c.domain type).head (c.domain_nonempty type), List.head_mem _⟩

def denotes (c : Countermodel) (s : Subject) : { x // x ∈ c.domain s.type } :=
  match c.subjects.lookup s.name with
  | some x => if h : x ∈ c.domain s.type then ⟨x, h⟩ else c.anything s.type
  | none => c.anything s.type

/-- The model that the data describes. -/
def model (c : Countermodel) : Model where
  Thing type := { x // x ∈ c.domain type }
  anything := c.anything
  holds p args := (p, args.map (·.2.val)) ∈ c.facts

def value (c : Countermodel) (binders : List Ident) : Term → Ident
  | .bound n => binders[n]?.getD (c.anything "")
  | .subject s => c.denotes s

/-- Whether a formula is true in the model, by trying everything in it. -/
def truth (c : Countermodel) (binders : List Ident) : Formula → Bool
  | .holds p args => c.facts.contains (p, args.map (c.value binders))
  | .and a b => c.truth binders a && c.truth binders b
  | .implies a b => !c.truth binders a || c.truth binders b
  | .not a => !c.truth binders a
  | .every t a => (c.domain t).all fun x => c.truth (x :: binders) a
  | .some t a => (c.domain t).any fun x => c.truth (x :: binders) a

theorem value_eq (c : Countermodel) (binders : List c.model.Value) (t : Term) :
    c.value (binders.map (·.2.val)) t = (c.model.value c.denotes binders t).2.val := by
  cases t with
  | subject => rfl
  | bound n =>
    simp only [value, Model.value, List.getElem?_map]
    cases binders[n]? <;> rfl

/-- The computation agrees with the meaning of the formula. -/
theorem truth_iff (c : Countermodel) (a : Formula) : ∀ binders : List c.model.Value,
    c.truth (binders.map (·.2.val)) a = true ↔ c.model.satisfies c.denotes binders a := by
  induction a with
  | holds p args =>
    intro binders
    have : args.map (c.value (binders.map (·.2.val)))
        = (args.map (c.model.value c.denotes binders)).map (·.2.val) := by
      simp [value_eq]
    simp only [truth, this, List.contains_iff_mem]
    rfl
  | and _ _ iha ihb => intro binders; simp [truth, Model.satisfies, iha, ihb]
  | implies a _ iha ihb =>
    intro binders
    simp only [truth, Model.satisfies, ← iha, ← ihb, Bool.or_eq_true, Bool.not_eq_true']
    cases c.truth (binders.map (·.2.val)) a <;> simp
  | not a ih => intro binders; simp [truth, Model.satisfies, ← ih]
  | every t _ ih =>
    intro binders
    simp only [truth, List.all_eq_true]
    exact ⟨fun h x => (ih (⟨t, x⟩ :: binders)).mp (h x.1 x.2),
      fun h x mem => (ih (⟨t, ⟨x, mem⟩⟩ :: binders)).mpr (h ⟨x, mem⟩)⟩
  | some t _ ih =>
    intro binders
    simp only [truth, List.any_eq_true]
    exact ⟨fun ⟨x, mem, h⟩ => ⟨⟨x, mem⟩, (ih (⟨t, ⟨x, mem⟩⟩ :: binders)).mp h⟩,
      fun ⟨x, h⟩ => ⟨x.1, x.2, (ih (⟨t, x⟩ :: binders)).mpr h⟩⟩

/-- What is wrong with the data, apart from what is true in it. -/
def fault? (c : Countermodel) (sig : Signature) : Option Problem :=
  let isOf (type x : Ident) := ((c.things.lookup type).getD []).contains x
  (Move.repeated? (c.things.map (·.1))).map .duplicateId
    <|> (Move.repeated? (c.subjects.map (·.1))).map .duplicateId
    <|> (sig.types.find? fun t => ((c.things.lookup t).getD []).isEmpty).map .emptyType
    <|> (sig.subjects.find? fun s => !(c.subjects.lookup s.name).any (isOf s.type)).map
      .noDenotation
    <|> (c.facts.find? fun (p, args) =>
      match sig.predicates.lookup p with
      | some types => types.length != args.length || !(types.zip args).all fun (t, x) => isOf t x
      | none => true).map fun (p, args) => .badFact p args

end Countermodel

/-- Checks that every cited ground is true in the model and the target false. -/
def Move.checkCountermodel (m : Move) (c : Countermodel) : Except Problem Unit := do
  match m.fault?, c.fault? m.signature with
  | some problem, _ | none, some problem => throw problem
  | none, none =>
    match m.grounds.find? (!c.truth [] ·.formula) with
    | some g => throw (.groundFalse g.id)
    | none => Check.require (!c.truth [] m.target) .targetTrue

/-- A countermodel that checks excludes every derivation, because the rules preserve truth. -/
theorem Move.unwarranted {m : Move} (c : Countermodel)
    (checks : (m.checkCountermodel c).isOk) : m.Unwarranted := by
  have ⟨_, checks⟩ := Check.isOk_iff.mp checks
  unfold checkCountermodel at checks
  split at checks
  · cases checks
  · cases checks
  · next noFault _ =>
    refine ⟨noFault, fun rules derivation => ?_⟩
    split at checks
    · cases checks
    · next allTrue =>
      have targetFalse := Check.require_ok checks
      have := (c.truth_iff m.target []).mpr <| derivation.sound c.model c.denotes fun a mem => by
        have ⟨g, inGrounds, eq⟩ := List.mem_map.mp mem
        have := List.find?_eq_none.mp allTrue g inGrounds
        exact (c.truth_iff a []).mp (by simpa [eq] using this)
      simp_all

/-! ## Findings

What a check found, as one line of JSON for the compiler to explain. A finding is a diagnostic. Only
the audit gives a verdict. -/

def Term.text (depth : Nat) : Term → String
  | .bound n => if n < depth then s!"_{depth - n}" else "?"
  | .subject s => s.name

/-- The formula as in `.hn`. Variables are numbered from the outermost, because their names are not
kept. `_1` cannot be the name of anything else. -/
def Formula.text (depth : Nat := 0) : Formula → String
  | .holds p args => s!"{p}({", ".intercalate (args.map (Term.text depth))})"
  | .and a b => s!"{part a (a.text depth)} and {part b (b.text depth)}"
  | .implies a b => s!"{part a (a.text depth)} implies {part b (b.text depth)}"
  | .not a => s!"not {part a (a.text depth)}"
  | .every t a => s!"every _{depth + 1}: {t}, {a.text (depth + 1)}"
  | .some t a => s!"some _{depth + 1}: {t}, {a.text (depth + 1)}"
where
  part : Formula → String → String
    | .holds .., text | .not _, text => text
    | _, text => s!"({text})"

def Rule.name : Rule → String
  | .andIntro => "andIntro"
  | .impliesElim => "impliesElim"
  | .everyElim => "everyElim"
  | .someIntro => "someIntro"
  | .someElim => "someElim"
  | .andElimLeft => "andElimLeft"
  | .andElimRight => "andElimRight"
  | .notIntro => "notIntro"

/-- What went wrong, then the particulars in the order of the constructor. -/
def Problem.words : Problem → List String
  | .duplicateId id => ["duplicate_id", id]
  | .unknownGround id => ["unknown_ground", id]
  | .undeclaredType s => ["undeclared_type", s.name, s.type]
  | .illTyped place a => ["ill_typed", place, a.text]
  | .noSteps => ["no_steps"]
  | .ruleNotEnabled step rule => ["rule_not_enabled", step, rule.name]
  | .groundNotCited step ground => ["ground_not_cited", step, ground]
  | .stepNotAvailable step cited => ["step_not_available", step, cited]
  | .wrongForm step cited expected actual => ["wrong_form", step, cited, expected, actual.text]
  | .wrongType step expected actual => ["wrong_type", step, expected, actual]
  | .mismatch step expected actual => ["mismatch", step, expected.text, actual.text]
  | .notAnAssumption step cited => ["not_a_supposition", step, cited]
  | .witnessNotFresh step w a => ["witness_not_fresh", step, w.name, a.text]
  | .assumptionNotDischarged step => ["supposition_not_discharged", step]
  | .wrongConclusion step expected actual =>
    ["wrong_conclusion", step, expected.text, actual.text]
  | .emptyType type => ["empty_type", type]
  | .noDenotation s => ["no_denotation", s.name]
  | .badFact p args => "bad_fact" :: p :: args
  | .groundFalse id => ["ground_false", id]
  | .targetTrue => ["target_true"]

/-- Names have no characters that Lean and JSON quote differently. -/
def finding (words : List String) : String := s!"[{", ".intercalate (words.map (·.quote))}]"

/-- `accepted` with the grounds that the derivation uses, or the problem. -/
def Move.derivationFinding (m : Move) (evidence : List Step) : String :=
  finding <| match m.checkDerivation evidence with
    | .ok used => "accepted" :: used
    | .error problem => problem.words

def Move.countermodelFinding (m : Move) (c : Countermodel) : String :=
  finding <| match m.checkCountermodel c with
    | .ok () => ["accepted"]
    | .error problem => problem.words

end Hermeneia
