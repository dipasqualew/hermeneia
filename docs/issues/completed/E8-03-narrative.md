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

- [x] Move the story vocabulary and rule into an importable module.
- [x] Load a reading by path and preserve the existing alias, controls and golden reports.
- [x] Document grammar, reproduction commands, limits and actual results.

## Acceptance criteria

An external reading changes a narrative relationship without Rust edits. Narrative rules cannot establish formal claims. Both original reports match byte for byte. All checks pass.

## Notes

See [decision 001](../../decisions/001-reconstructions.md).

- The story vocabulary and rule are in `library/Stories.BackwardGlance.hn`, and the reading that selects them is `library/Readings.Orpheus.hn`. The binary embeds both so that `--hermeneutic orpheus` works in any directory. The Rust definition is gone.
- `--hermeneutic` takes a path when the value ends in `.hn`. `-I` now works with `compile` too.
- `Library::reading` converts an entry module into the existing `Hermeneutic`, so matching and reporting did not change. Naming, vocabulary and rule limits are in AS-19, and error reporting in AS-20.
- A `reading` line can have a `note`, which keeps the description that the Rust definition had.
- The relationship kinds `hermeneutical_leap`, `indeterminate` and `unassessed` are reserved, so a rule cannot pass itself off as another outcome.
- Found while writing the Icarus fixture: every variable of a rule must occur in its premise, and patterns have no constants. A rule therefore cannot introduce a participant (A3 → A4 there), nor license a universal claim from a single loss (A2 → A3 in the backward glance). E7-02 should weigh this limit.

The grammar is in [`docs/modules.md`](../../modules.md), and the commands and results are in [`docs/demo/E8.md`](../../demo/E8.md). `tests/readings.rs` covers the acceptance criteria.
