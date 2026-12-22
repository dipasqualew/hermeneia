---
id: E1-04
title: "Hermeneutic model and hardcoded `orpheus` v1"
type: issue
epic: E1
priority: 4
requirements: [R1]
depends_on: [E1-01]
---

# E1-04 · Hermeneutic model and hardcoded `orpheus` v1

## Goal

Represent a hermeneutic as plain data: ID, version, the predicates it recognises and its rules. Hardcode `orpheus` v1 with `return_condition`. Make a variant without that rule easy to derive for the control experiment.

## Tasks

- [ ] `src/hermeneutic/model.rs`, with immutable value types:
  - `Hermeneutic { id, version, description, predicates, rules }`
  - `PredicateSig { name, arity, roles, gloss }`
  - `Pattern { predicate, args }`, where each arg is `PatternArg::Var(name)` or `PatternArg::Constant(name)`
  - `Rule { name, premise: Pattern, conclusion: Pattern, kind, gloss }`
  - `Hermeneutic::without_rule(&self, name) -> Hermeneutic`, which returns a new value and leaves the original unchanged.
- [ ] `src/hermeneutic/builtin/orpheus.rs`, which defines `orpheus_v1() -> Hermeneutic`:
  - Predicates: `looks_back_before_daylight(rescuer, rescued)`, `loses_again(rescuer, rescued)` and `universal_claim(text)`.
  - Rule `return_condition`: `looks_back_before_daylight(x, y) => loses_again(x, y)`, with kind `narrative_consequence` and the gloss "Looking back at the person being rescued before reaching daylight causes the rescuer to lose that person again."
- [ ] `src/hermeneutic/registry.rs`, where `get("orpheus") -> Result<Hermeneutic, UnknownHermeneutic>` returns the error for any other ID.
- [ ] A minimal load-time check: each rule's conclusion variables must appear in its premise.
- [ ] Unit tests: the registry lookup, `without_rule` leaves the original unchanged, and the check rejects a rule with an unbound conclusion variable.

## Acceptance criteria

- `registry::get("orpheus")` returns `id = "orpheus"`, `version = "1"` and exactly one rule, `return_condition`.
- `orpheus_v1().without_rule("return_condition").rules` is empty, and the original value still has its rule.

## Notes

- The rule belongs to the interpretive context, not to the passage (see the brief). Nothing in the program declares it.
- Vocabulary checks against atoms are left for E3. In E1, the predicate list is metadata only.
