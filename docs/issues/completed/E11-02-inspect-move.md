---
id: E11-02
title: "Inspect a move alongside the words"
type: issue
epic: E11
priority: 2
requirements: [R4]
depends_on: [E11-01]
---

# E11-02 · Inspect a move alongside the words

## Goal

Let a reader see what the passage says, how it became two atoms and what the selected reading licenses between them.

## Tasks

- [x] Show each endpoint's ID, quotation when present, expression including wrappers, markers, uncertainties and warnings. Distinguish the location in the program from any character offsets in the passage.
- [x] Group relationships by directed pair in narrative order. For every warrant show its kind, rule and gloss, bindings and supporting atoms. Preserve rule order and link back to the supporting words.
- [x] Show the reported reason for a leap or an indeterminate move. Identify opaque endpoints and explain which forward pairs fall outside the reported scope.
- [x] Test the two reviewed translations, the disabled return rule, the [opaque image](../../../fixtures/opaque/README.md) and the [ship under service](../../../fixtures/ship/expected.service.report.json).

## Acceptance criteria

- In the reviewed backward glance, A1 → A2 has `return_condition` without a marker. A2 → A3 has “Therefore” on A3 and a leap. A1 → A3 is unassessed. Disabling the rule leaves the words and marker intact and gives two leaps.
- In the [*Encheiridion*](../../../fixtures/translations/encheiridion/review.md), the reader finds four uncertainty notes, five vocabulary warnings and four leaps. A3 → A4 shows “for” on A4. The viewer neither assigns A3 as the author's premise nor suggests that A4 → A3 was assessed.
- In the opaque example, both moves touching A2 show “The dark closed like water.” and are indeterminate. A1 → A3 remains unassessed.
- In the ship example, A9 → A10 is one move with both warrants, each with its own rule and kind.

## Notes

Follow the [product decisions](../../assumptions.md#product-decisions). Use atom order and scope to explain unassessed pairs. [E4-01](../pending/E4-01-implicit-scope.md) will make their explicit list optional.

- Each move repeats both atoms in full, so the words, the translator's choices and the assessment are read together. The assessment has its own heading.
- Unassessed pairs are derived from atom order and `adjacent_forward`, and the report's `unassessed` list is not read. They have their own section, which also says that moves go forward only.
- Moves are sorted by atom order. The warrants of one move keep the report's order, which is that of the rules (AS-17).
- A warrant also shows the rule's condition, because bindings such as `x = Repaired` mean little without it.
- A warning is matched to its atom by span (AS-28), because a diagnostic does not name the atom. This is an example for E4.
- A marker is shown with a reminder that the report does not say which atom it refers to. This matters for “for” in the *Encheiridion*, which gives a ground after its conclusion.
