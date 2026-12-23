---
id: E15-01
title: "Generate a packet for typed reconstructions"
type: issue
epic: E15
priority: 1
requirements: [R3, R5, R6]
depends_on: [E5-06, E14-05, E11-06]
---

# E15-01 · Generate a packet for typed reconstructions

## Goal

Give a model enough information to propose an editable [typed reconstruction](../../typed-modules.md) without writing Lean.

## Tasks

- [ ] Add an explicit typed option to the packet workflow. Include the selected calculus, enabled rules and side conditions, available senses and import instructions.
- [ ] Ask for source spans and locators, notes on ambiguous readings, cited grounds, separately selectable commitments and optional derivations or finite countermodels. Show how to leave a claim open.
- [ ] Include a small worked example and a reply format for named files. Test packet contents against the actual resolver and checker.

## Acceptance criteria

- The example resolves and its supplied evidence checks offline. The packet excludes disabled rules from the permitted list and explains that importing a name grants no premise.
- The packet contains no local paths or expected answers for trial passages. Existing narration packets and E5 replay still work.

## Notes

Use the existing copy-and-paste handoff. The writer chooses the hermeneutic before translation.
