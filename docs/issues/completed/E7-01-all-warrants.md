---
id: E7-01
title: "Keep every warrant for a move"
type: issue
epic: E7
priority: 1
requirements: [R1, R2, R4]
depends_on: [E2-03]
---

# E7-01 · Keep every warrant for a move

## Goal

Show all the relationships a reading licenses for one move. A reader should be able to remove one warrant and see what still holds.

## Tasks

- [x] Replace the early return in `src/compile/assess.rs` with independent matches against all enabled rules. Start each rule with fresh bindings.
- [x] Update `CompileResult`, the compiler and report tests to allow repeated endpoint pairs. Keep each match's kind, rule, bindings and `supporting_atoms` together.
- [x] Replace `the_first_matching_rule_wins` with tests for overlapping rules, reordering and selective disabling. Include two distinct rules of the same kind.
- [x] Check the original reference and control goldens and record the ordering convention in the compiler documentation.

## Acceptance criteria

- Two matching rules yield two traceable relationships for the same pair, even when their kinds coincide. A failed rule contributes nothing.
- Reversing the rules preserves the set of results. Repeated compilation with unchanged settings is byte-identical.
- Disabling either match leaves just the other. An assessable move with zero matches yields exactly one leap with a reason. A licensed move never also gets a leap.
- The number of moves selected by scope and the atoms and evidence are unchanged. The single-rule E1 reports still match byte for byte.

## Notes

- AS-17 supersedes E1-05's first-match implementation. Repeated directed edges give a multigraph without requiring a graph library. Emit moves in narrative order and matches in declaration order.
- E2-04 will handle the FL-1 exception before matching. Keep the choice of moves in the scope policy.
- Decided: `assess` returns a list that is never empty: one relationship per matching rule, or a single leap. The `Relationship` type and the report's shape are unchanged, so `relationships` can now repeat a `from`/`to` pair.
- Rules are told apart by name. Two rules with the same name would be reported as indistinguishable warrants, and `without_rule` would disable both. E3 already plans to reject duplicate names.
- The overlapping rules exist only in tests (`tests/overlapping_rules.rs`). `orpheus` v1 still has one rule, so its reports are unchanged.
