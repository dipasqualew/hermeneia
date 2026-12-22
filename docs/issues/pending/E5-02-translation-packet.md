---
id: E5-02
title: "Generate a translation packet"
type: issue
epic: E5
priority: 2
requirements: [R3]
depends_on: [E5-01]
---

# E5-02 · Generate a translation packet

## Goal

Give a person one Markdown packet they can paste into a separate chat with a passage. The model should have everything it needs to write a narration for the selected reading without access to the repository.

## Tasks

- [ ] Add `packet --hermeneutic ID|READING.hn` to the CLI and help. Reuse the selection, `-I`, `--disable-rule` and [reading description](../../modules.md#the-reading-in-a-report) from `hermeneutics show --json`.
- [ ] Summarise the [grammar](../../language.md#grammar) and give explicit reply instructions. Request one clearly delimited `program.hn` in passage order, with evidence for each atom. Explain IDs, headers, escaping, annotation placement and optional character spans.
- [ ] Show how to preserve speaker, negation, modality, opposing claims and inference markers. Distinguish an uncertain interpretation from opaque words and an unfamiliar predicate. Use examples from [E5-01](../../demo/reference-passages.md) for attribution and ambiguity.
- [ ] Work through the [marked backward glance](../../../fixtures/inference-marker/README.md) and [opaque passage](../../../fixtures/opaque/README.md). Label each example with its own reading so its rules do not carry over to the selected one.
- [ ] Include a small, separately requested [reconstruction](../../modules.md#declarations). Show imports, a definition, a citation and a missing step. Keep any proposed premise outside the narration and in a separate opt-in module if formalised.
- [ ] Snapshot the packet and run the worked programs and modules through the built CLI offline.

## Acceptance criteria

- Repeated runs with the same selection give identical Markdown on stdout. The ID, version, vocabulary, ordered roles, rule patterns, kinds, glosses and active selections agree with `show --json` for `orpheus` and a local reading. Disabling a rule leaves it visible and inactive.
- A faulty reading exits with 1. An unreadable entry or unknown selector exits with 2. Each gives a diagnostic on stderr and no partial packet.
- Under `orpheus` v1, A1 → A2 uses `return_condition` and A2 → A3 remains a leap with “Therefore” preserved. Both moves touching the opaque image are `indeterminate`. The quotations survive in each report.
- A reviewer can save the narration verbatim from the indicated block and run `compile`. The example modules run separately with `check`. Removing the optional proposal leaves the default results unchanged.

## Notes

Follow AS-26 to AS-28 and [FL-1 to FL-3](../../assumptions.md#product-decisions). The reading description covers narrative rules. Supply any module declarations needed by the reconstruction example explicitly. Reserve fresh prose for the unseen trial.
