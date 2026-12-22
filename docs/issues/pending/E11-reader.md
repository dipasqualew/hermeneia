---
id: E11
title: "Explore a reading offline"
type: epic
priority: 9
requirements: [R4]
depends_on: [E5, E9]
---

# E11 · Explore a reading offline

## User outcome

A reader can pick a move or claim, follow its grounds and see what changes under a second reading without searching raw JSON.

## Requirements covered

R4. Present the existing evidence in a small local viewer.

## Dependencies

E5 supplies reviewed translations and E9 supplies alternative proof paths.

## Acceptance tests

- Open a saved narration, inspect the words and see an asserted inference alongside its independent assessment. Show uncertainties and opaque text.
- Follow a P15 result back through P14 to an unresolved claim and an alternative at P11. Keep alternative paths distinct.
- Switch between saved readings and find a changed justification with the same verdict. Link each difference to its evidence.
- Reproduce the walkthrough offline. Record what was difficult to recover from the current reports for E4.

## Exclusions

Hosting, a visual editor, a second inference engine and changes to the report contract.

## Open questions

Which interactions are simpler in a terminal and which benefit from a local HTML view?
