---
id: E4-02
title: "Show asserted connections alongside warrants"
type: issue
epic: E4
priority: 2
requirements: [R2, R4]
depends_on: [E4-01]
---

# E4-02 · Show asserted connections alongside warrants

## Goal

Let readers compare the inference a narrator presents with the grounds a reading supplies.

## Tasks

- [ ] Document how to inspect a move's endpoints, any assertion in the source or markers and all rule results together.
- [ ] Preserve the wording and attribution of an explicit claim. Keep unspecified premises and relationship kinds unspecified.
- [ ] Compare the reference and inference-marker fixtures, including the disabled-rule control. Include an example where an asserted causal claim receives only a different kind of support.

## Acceptance criteria

- A reader can locate “Therefore” on A3 alongside the A2 → A3 leap and see that A1 → A2 is licensed even without a marker.
- Adding or removing a marker leaves scope and rule results unchanged. Disabling a rule leaves assertion evidence unchanged.
- The example displays the author's causal wording and the independently licensed kind. A marker alone never creates a causal edge or identifies the preceding atom as the author's premise.

## Notes

- FL-3 keeps assertion evidence on the source side of the comparison. Use atom IDs to join evidence and outcomes without duplicating markers for every warrant.
- From [E7-02](../../demo/E7.md#recommendations): two warrants for a move can be one condition under two names, and their notes tell them apart. Since E3-03 the report has each rule's note under `hermeneutic.rules`. Consider whether the relationship should repeat it, here or in E4-03.
