---
id: E8
title: "Check the first move in the Ethics"
type: epic
priority: 2
requirements: [R1, R2, R4]
depends_on: [E1, E7-01]
---

# E8 · Check the first move in the Ethics

## User outcome

A reader can follow a formal argument across files, change its reading and see what has to be accepted. See [decision 001](../../decisions/001-reconstructions.md).

## Requirements covered

R1, R2, R4

## Dependencies

E1, E7-01

## Acceptance tests

- Definitions alone expose the gap. Enabling Priority supplies the exact binding. Removing it restores the gap. Reversing the target fails.
- Replace the principle in source without rebuilding. Preserve alternative warrants, citations and unresolved dependencies.
- An ordinary standard definition participates in an expansion. The Orpheus library and disabled control retain both goldens.

## Exclusions

General proof search, arbitrary substitution and automatic judgements about fidelity.

## Open questions

Should natural priority be primitive or defined in a rival reading?

## Issues

- [E8-01 · Resolve declarations across files](../completed/E8-01-modules.md)
- [E8-02 · Check explicit steps and report the Ethics example](../completed/E8-02-steps.md)
- [E8-03 · Load narrative readings from modules](E8-03-narrative.md)
