---
id: E3-03
title: "Describe the selected reading in JSON"
type: issue
epic: E3
priority: 3
requirements: [R1, R2]
depends_on: [E3-01]
---

# E3-03 · Describe the selected reading in JSON

## Goal

Let a reader follow a licensed relationship back to the exact rule, vocabulary and settings used for that run, even if someone later edits the module.

## Tasks

- [x] Retain the entry module, imports and declaring modules of the visible predicates and selected rules when converting a library to a reading. Keep the entry's selections available after `--disable-rule`.
- [x] Provide one deterministic JSON representation for successful narration reports, `show` and E5. Include ID, version, description, predicate names, arities, ordered roles, rule names, both patterns, kinds and glosses. Distinguish active and disabled selections.
- [x] Document the fields and ordering. Refresh affected golden reports and [the E1 demo](../../demo/E1.md) together. Test that only reading metadata changed for the reference and control.

## Acceptance criteria

- Compiling with `orpheus` or `library/Readings.Orpheus.hn` gives byte-identical output. The report traces `return_condition` to `Stories.BackwardGlance`, with both variables and their positions intact.
- Every licensed relationship names exactly one active rule in the report. In the control, the rule's definition remains inspectable, its name appears once in `disabled_rules`, and neither move is licensed. ID, version, vocabulary and atoms are unchanged.
- Importing a rule without enabling it never lists it as active or disabled. Formal assumptions supply no narrative warrants. Identical runs have stable order and contain no absolute paths.
- Failure reports retain their existing behaviour, including `H001` and the absence of a reading on internal failure.

## Notes

Today `HermeneuticRef` carries only the ID, version and optional disabled names. `without_rule` removes the rule itself. Preserve the original selection before that information is lost. AS-7, AS-11, AS-12, AS-17 and AS-26 apply. E4 owns the versioned report schema.

- Decided: the model keeps every selected rule in `rules`, and `disabled_rules` marks the ones that are off. Only active rules are assessed. In the JSON, each rule has `active`.
- Decided: the description has its own type, `report::Reading`. Reports that made no judgement keep the shorter `HermeneuticRef`, so failure reports are unchanged.
- Decided: `imports` lists direct imports only. A reading's predicates and selected rules can come from nowhere else. A missing note is `null`.
- The fields and their order are in [Modules](../../modules.md#the-reading-in-a-report).
- All ten golden reports were refreshed. A comparison with the previous versions showed that ID, version and disabled names are unchanged, and that everything after `hermeneutic` is byte-identical.
- The tests are in `tests/reading_description.rs`.
