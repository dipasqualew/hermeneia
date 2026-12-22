---
id: E8-03
title: "Load narrative readings from modules"
type: issue
epic: E8
priority: 3
requirements: [R1, R2, R4]
depends_on: [E8-02]
---

# E8-03 · Load narrative readings from modules

## Goal

Let a new story ship entirely in Hermeneia.

## Tasks

- [ ] Move the story vocabulary and rule into an importable module.
- [ ] Load a reading by path and preserve the existing alias, controls and golden reports.
- [ ] Document grammar, reproduction commands, limits and actual results.

## Acceptance criteria

An external reading changes a narrative relationship without Rust edits. Narrative rules cannot establish formal claims. Both original reports match byte for byte. All checks pass.

## Notes

See [decision 001](../../decisions/001-reconstructions.md).
