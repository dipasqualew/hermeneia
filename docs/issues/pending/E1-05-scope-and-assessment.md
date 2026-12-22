---
id: E1-05
title: Scope policy and rule assessment
type: issue
epic: E1
priority: 5
requirements: [R2]
depends_on: [E1-03, E1-04]
---

# E1-05 · Scope policy and rule assessment

## Goal

Given a parsed program and a hermeneutic, choose which moves to assess (the scope policy), then classify each one (rule assessment). Keep the two components separate, as the brief recommends.

## Tasks

- [ ] `src/hermeneia/compile/scope.py`:
  - A `ScopePolicy` protocol: `name` and `moves(atoms) -> list[Move]`, plus `unassessed(atoms) -> list[Move]`.
  - `AdjacentForward`: for atoms A1…An, assesses (Ai, Ai+1). Every other ordered pair i < j with j > i+1 is unassessed.
- [ ] `src/hermeneia/compile/match.py`, where `match(pattern, expression) -> Bindings | None` does one-way matching (AS-5). A variable binds to a constant or string, and repeated variables must bind consistently. Constants must be equal, and the predicate and arity must match.
- [ ] `src/hermeneia/compile/assess.py`, where `assess(move, hermeneutic) -> Relationship` works as follows:
  - For each rule in order, match the premise against `from` and the conclusion against `to`, using the bindings from the premise. The first rule that succeeds produces `Relationship(kind=rule.kind, rule=rule.name, bindings, supporting_atoms=[from.id])`.
  - When no rule succeeds, the result is `Relationship(kind="hermeneutical_leap", rule=None, reason=f"No matching rule in {h.id} v{h.version}")`.
- [ ] `src/hermeneia/compile/compiler.py`, where `compile(program, hermeneutic, scope=AdjacentForward()) -> CompileResult` returns the atoms, relationships, unassessed moves, scope name and diagnostics.
- [ ] Unit tests:
  - A1 → A2 in the reference is licensed, with bindings `{x: Orpheus, y: Eurydice}`.
  - A2 → A3 is a leap.
  - Under `without_rule("return_condition")`, both moves are leaps.
  - A participant mismatch (`loses_again(Orpheus, Persephone)`) is a leap.
  - A single atom gives no moves and no unassessed pairs.
  - An empty program gives no moves.

## Acceptance criteria

- The tests above pass.
- `compile` never raises on a valid `Program`. Unexpected exceptions go up to the CLI, which reports them as internal errors (E1-07) and never as leaps.
- With three atoms, A1 → A3 appears in `unassessed` and not in `relationships`.

## Notes

- Rule order is the declaration order. It is deterministic, and with one rule it does not matter yet.
- Do not use the textual order or an inference marker as a warrant (FL-3).
