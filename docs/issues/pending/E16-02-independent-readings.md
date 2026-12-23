---
id: E16-02
title: "Collect two independent reconstructions per passage"
type: issue
epic: E16
priority: 2
requirements: [R3, R5, R6, R7]
depends_on: [E16-01]
---

# E16-02 · Collect two independent reconstructions per passage

## Goal

Observe how two translators interpret the same text under the same rules before any reconciliation.

## Tasks

- [ ] Give the same packet and passage separately to two people or isolated model sessions. Save the raw inputs, outputs and provenance for both before reviewing either.
- [ ] Run source checks, resolution and verification for each attempt as far as possible. Keep errors, omissions and open claims.
- [ ] Record reviewed versions and the reasons for every repair. Replay both sets under the frozen rules, including the original failed attempts.

## Acceptance criteria

- Each registered passage has two independent records. A later translation cannot replace a poor result. A missing attempt is reported and remains outstanding.
- No new inference rule, hidden assumption or feedback from the other reading enters a first attempt. One offline command reproduces saved results and diagnostics.

## Notes

Follow [the registered protocol](../../../fixtures/blind-trial/protocol.md) and E15's review record. Record when two sessions share a model. Independence of sessions does not imply independent training.
