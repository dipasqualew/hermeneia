---
id: E10-02
title: "Read one narration by service and by material"
type: issue
epic: E10
priority: 2
requirements: [R1, R2, R4]
depends_on: [E10-01]
---

# E10-02 · Read one narration by service and by material

## Goal

Show where the two readings disagree about a move and where one reading offers more than one explanation.

## Tasks

- [x] Write two named, versioned reading modules over the common vocabulary. Explain the grounds of each rule in its note. Include two rules of different kinds for one move.
- [x] Compile the saved program under both entries and an entry importing the same vocabulary and rules with nothing enabled. Save expected reports and compare them with the predictions.
- [x] Disable each overlapping rule separately, then both together. Inspect the conditions with `hermeneutics show`.

## Acceptance criteria

- The atoms, participant names, source evidence and `adjacent_forward` scope agree across runs. At least one move is licensed under one account and a leap under the other.
- Both warrants appear in declaration order with their own kinds, rules, bindings and supporting atoms. Removing either leaves the other. Removing both gives one leap on that move.
- The import-only entry compiles successfully with one leap per assessable move. No relationship connects non-neighbours.
- The review distinguishes different matching conditions from different explanations of the same match and identifies any prediction that needs joint premises.

## Notes

See [E7 on matching conditions](../../demo/E7.md#real-differences-and-new-names) and AS-17. Use the formal claims in E10-05 for joint grounds.

- The readings are `Readings.Service.hn` and `Readings.Material.hn` in [`fixtures/ship/`](../../../fixtures/ship/README.md), and the control is `ImportsOnly.hn`. The review is in [`observed.md`](../../../fixtures/ship/observed.md), and the tests in `tests/ship_readings.rs`.
- Every move came out as predicted. The readings disagree about A9 → A10 and A13 → A14.
- Decided: declare each account's rules in its own reading module, as in E7. The control imports both, so it has every rule in view and enables none.
- Decided: write no rule for a move that an account wants and the language cannot express. The review lists these moves.
- `name_goes_with_work` and `entry_is_kept` are one condition under two kinds. The second really needs the entry in A8 as a joint premise, which E10-05 can state as a claim.
- A12 → A13 also needs a joint premise, since the original ship is named in A5 and not in A12.
- The control has 13 leaps. A14 → A15 stays `indeterminate`, because the question is opaque.
- No compiler code changed. The temporary reading in `tests/ship.rs` gave way to the control.
