---
id: E10
title: "Grow the library across traditions"
type: epic
priority: 7
requirements: [R1, R2, R4]
depends_on: [E7, E9]
---

# E10 · Grow the library across traditions

## User outcome

A contributor can ship a second corpus and rival accounts using only `.hn` files. A reader can see which grounds each account accepts and which definitions the two works can share.

## Requirements covered

- **R1** — Define the work, readings and any shared declarations in ordinary modules.
- **R2** — Assess the same narration and replay the same explicit steps under different selections.
- **R4** — Trace competing warrants and their later uses back to the text and the principles each reading selects.

## Dependencies

- [E7](../completed/E7-three-readings.md) shows how several rules can license one move and where their conditions coincide.
- [E9](../completed/E9-ethics.md) supplies the *Ethics* reconstruction, proof comparison and [candidates for reuse](../../accounts.md#candidates-for-e10).

## Scope

Use a short original retelling of the Ship of Theseus. One ship stays in service through successive repairs. Another is assembled from the removed timber. Which has a claim to be the original? Try continuity of service and continuity of material as rival grounds.

Keep a single narration for `compile` and a single set of explicit claims for `check`. Compare the two readings of the ship with each other. Compare the ship and the *Ethics* side by side in a written review, since [`compare`](../../modules.md#comparing-two-readings) requires the same work on both sides.

## Acceptance tests

| Case | Observable result |
| - | - |
| Rival readings | The same evidence gives different warranted moves and different supported identity claims. One build runs both accounts offline. |
| Names and warrants | The ships remain separately addressable. A shared name grants no substitution. Removing one of two warrants leaves the other visible. |
| Inverse and transitivity | A reading can reverse the roles of part and whole in one direction and leave the converse unsupported. Chaining parts requires a separate assumption. Import alone licenses neither inference. |
| Reuse | A later step shows which relationship each account accepts as grounds. A narrative warrant alone proves no claim. |
| Shared library | Each shared definition or schema has the same meaning and a demonstrated use in both works. The original *Ethics* outcomes and grounds survive. |

## Exclusions

Automatic analogy, universal metaphysical defaults, new inference forms and changes to narration scope. E4 owns report versioning and the schema.

## Open questions

None. [E10-06](../completed/E10-06-shared-library.md) asked which recurrent structures justify inclusion in `Std`. The answer is [`Std.Identity` alone](../../accounts.md#what-the-two-works-share).

## Issues

| ID | Title |
| - | - |
| E10-01 | [Record the ship narrative and the rival predictions](../completed/E10-01-ship-narrative.md) |
| E10-02 | [Read one narration by service and by material](../completed/E10-02-rival-readings.md) |
| E10-03 | [Keep names, identity and substitution separate](../completed/E10-03-identity.md) |
| E10-04 | [Check inverse and transitive uses of parthood](../completed/E10-04-parthood.md) |
| E10-05 | [Trace which grounds each account can reuse](../completed/E10-05-reuse.md) |
| E10-06 | [Share only what both works use](../completed/E10-06-shared-library.md) |
| E10-07 | [Verify E10 through the CLI](E10-07-acceptance.md) |
