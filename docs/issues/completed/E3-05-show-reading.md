---
id: E3-05
title: "Show a reading and its shared rule conditions"
type: issue
epic: E3
priority: 5
requirements: [R1]
depends_on: [E3-03, E3-04]
---

# E3-05 · Show a reading and its shared rule conditions

## Goal

Inspect a reading before compiling, including where two explanations would license exactly the same moves.

## Tasks

- [x] Add `hermeneia hermeneutics show ID|READING.hn` with `--json`, `-I DIR` and repeatable `--disable-rule NAME`. Share lookup, validation and control handling with `compile`.
- [x] Render the E3-03 description as readable text by default. Include imports, vocabulary with ordered roles, selections, disabled rules, patterns, kinds and notes. Document both formats and examples in the CLI help and [Modules](../../modules.md).
- [x] Identify active rules with identical premise and conclusion patterns up to consistent variable renaming. Expose the groups in the shared JSON description and text. Keep each rule's original names, argument order and explanation. Refresh affected goldens.

## Acceptance criteria

- `hermeneutics show orpheus` shows all three predicates and the return rule. With `--json`, the output equals the compiled report's `hermeneutic` object for the same settings, including the disabled control.
- Showing [Motive](../../../fixtures/three-readings/Readings.Motive.hn) groups `fear_of_loss` with `need_to_see` and leaves `grief` separate. Disabling one removes the group and leaves one warrant at A3 → A4. Disabling both gives exactly one leap there.
- `p(x,y) => q(x)` and `p(a,b) => q(a)` share a condition even with different kinds. Neither `p(x,y) => q(y)` nor `p(x,x) => q(x)` belongs in that group.
- A faulty reading gives a located error and exit `1`. Unknown IDs or rule names and unreadable entry files give exit `2`. No error prints a usable reading.

## Notes

[E7's comparison](../../demo/E7.md#real-differences-and-new-names) distinguishes explaining one condition twice from having different evidence. Grouping is for inspection only. Never merge, reorder or prioritise warrants (AS-17).

- Decided: the groups are lists of rule names in `shared_conditions`, left out when there are none (AS-26). Only the `motive` golden report changed, and only by this field.
- Decided: only active rules are grouped, because a disabled rule licenses nothing. A disabled rule is still shown and marked.
- Decided: a faulty reading prints its diagnostic on stderr and nothing on stdout, even with `--json`.
- `-I` with a built-in ID is a usage error, as in `compile`. The message no longer mentions `--hermeneutic`, which `show` does not have.
- The text is written from the JSON description, so the two cannot disagree.
- The tests are in `tests/show.rs`, with the comparison of patterns in `src/hermeneutic/model.rs`.
