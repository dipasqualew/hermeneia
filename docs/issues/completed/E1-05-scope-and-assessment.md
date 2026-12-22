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

- [x] `src/compile/scope.rs`:
  - A `ScopePolicy` trait: `name()`, `moves(atoms) -> Vec<Move>` and `unassessed(atoms) -> Vec<Move>`.
  - `AdjacentForward`: for atoms A1…An, assesses (Ai, Ai+1). Every other ordered pair i < j with j > i+1 is unassessed.
- [x] `src/compile/matching.rs`, where `match_pattern(pattern, expression) -> Option<Bindings>` does one-way matching (AS-5). A variable binds to a constant or string, and repeated variables must bind consistently. Constants must be equal, and the predicate and arity must match.
- [x] `src/compile/assess.rs`, where `assess(mv, hermeneutic) -> Relationship` works as follows:
  - For each rule in order, match the premise against `from` and the conclusion against `to`, using the bindings from the premise. The first rule that succeeds produces a `Relationship` with `kind = rule.kind`, `rule = Some(rule.name)`, the bindings and `supporting_atoms = [from.id]`.
  - When no rule succeeds, the result is a `Relationship` with `kind = hermeneutical_leap`, `rule = None` and `reason = "No matching rule in {id} v{version}"`.
- [x] `src/compile/compiler.rs`, where `compile(program, hermeneutic, scope: &dyn ScopePolicy) -> CompileResult` returns the atoms, relationships, unassessed moves, scope name and diagnostics.
- [x] Unit tests:
  - A1 → A2 in the reference is licensed, with bindings `{x: Orpheus, y: Eurydice}`.
  - A2 → A3 is a leap.
  - Under `without_rule("return_condition")`, both moves are leaps.
  - A participant mismatch (`loses_again(Orpheus, Persephone)`) is a leap.
  - A single atom gives no moves and no unassessed pairs.
  - An empty program gives no moves.

## Acceptance criteria

- The tests above pass.
- `compile` is infallible on a valid `Program` and does not panic. Any panic is caught at the CLI boundary, which reports them as internal errors (E1-07) and never as leaps.
- With three atoms, A1 → A3 appears in `unassessed` and not in `relationships`.

## Notes

- Rule order is the declaration order. It is deterministic, and with one rule it does not matter yet.
- Do not use the textual order or an inference marker as a warrant (FL-3).
- Decided: `Move` holds references to its two atoms, and `CompileResult` borrows the atoms from the `Program`. Compilation therefore cannot change them.
- Decided: a conclusion is matched starting from the premise's bindings, so a shared variable must stand for the same argument in both atoms.
- Decided: a pattern constant matches only a constant. The string `"Orpheus"` and the entity `Orpheus` are different arguments, for repeated variables too.
- Decided: bindings are ordered by variable name, which keeps the report deterministic (AS-7).
- Decided: `compile` does not run `Hermeneutic::validate`. The registry already does, and `without_rule` cannot break a valid hermeneutic.
- Decided: `Diagnostic` has the code, severity, message and span that the E1-06 report needs. Nothing produces one yet; E2 and E3 will.
- `unassessed` lists every non-adjacent pair, so it grows with the square of the number of atoms. This is fine for short passages.
