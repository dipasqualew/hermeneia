---
id: E16-01
title: "Freeze the rules and register the trial"
type: issue
epic: E16
priority: 1
requirements: [R1, R3, R5, R6]
depends_on: [E15-04]
---

# E16-01 · Freeze the rules and register the trial

## Goal

Decide what counts as transfer before seeing any trial reconstructions.

## Tasks

- [x] Record the revision, toolchain, calculus, enabled rules, shared definitions, packet and review procedure. Allow new subjects and predicate senses, logging each addition separately.
- [x] Choose at least three short arguments from at least two works absent from the fixtures and packet examples. Save editions, exact passages, selection reasons and exclusions before translation.
- [x] Define how to align moves by source and meaning, count disagreement and record first-attempt success, reviewer repairs, rule reuse, changed assumptions and limits of representation.
- [x] Commit the protocol and list of passages before either translator starts. Keep any anticipated results out of their materials.

## Acceptance criteria

- The record fixes the sample and reporting criteria in advance. No E5, E14 or E15 control is eligible. Each passage has an edition and locator.
- Another reader can reconstruct exactly what both translators received and identify later deviations.

## Notes

Blind means each translator works without the other's answers or an expected verdict. It cannot establish that a model has never encountered a published text.

- **The registration** is [`protocol.md`](../../../fixtures/blind-trial/protocol.md), which is not edited after its commit. Changes of plan go in [`deviations.md`](../../../fixtures/blind-trial/deviations.md) ([AS-65](../../assumptions.md)).
- **The sample** is four whole passages from four new works, by Marcus Aurelius, Berkeley, Mill and Chuang Tzŭ. Whether the logic can express an argument was not a condition. Claude chose them knowing the works, but tried no reconstruction first.
- **The translators** are `claude-opus-5-6` and `claude-sonnet-5-6`, in a new session for each passage. They are two models so that the attempts differ by more than chance. One maker means that their agreement is weak evidence.
- **What they receive** is `message.md` in the directory of each passage, whole. A heading in Gutenberg's text of Berkeley that summarises the argument is left out.
- **The rules** are frozen by the commit of E15-04 and by the Git object IDs of the relevant paths. The packet is the one used in E15, byte for byte.
- **A stricter review than in E15:** only faults are repaired. A preference for another faithful reading is written down and changes nothing.
- **For E16-02:** nothing has been translated yet. The commands in the protocol were tried with a message that has no passage.
