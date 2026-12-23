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

- [x] Give the same packet and passage separately to two people or isolated model sessions. Save the raw inputs, outputs and provenance for both before reviewing either.
- [x] Run source checks, resolution and verification for each attempt as far as possible. Keep errors, omissions and open claims.
- [x] Record reviewed versions and the reasons for every repair. Replay both sets under the frozen rules, including the original failed attempts.

## Acceptance criteria

- Each registered passage has two independent records. A later translation cannot replace a poor result. A missing attempt is reported and remains outstanding.
- No new inference rule, hidden assumption or feedback from the other reading enters a first attempt. One offline command reproduces saved results and diagnostics.

## Notes

Follow [the registered protocol](../../../fixtures/blind-trial/protocol.md) and E15's review record. Record when two sessions share a model. Independence of sessions does not imply independent training.

- **The records** are `PASSAGE-a` and `PASSAGE-b` in `fixtures/typed-translations/`. `cargo test --offline --test e15_acceptance` replays them.
- **First attempts:** all eight arrived at the first run and were committed in `df6b969`, before any review. All 30 entries resolved and all 75 items of evidence were accepted. One wrong span in `chuang-tzu-b` is the only source defect.
- **Repairs:** that span, and a conditional missing from `thoughts-a`, which changed two verdicts from `unwarranted_in_scope` to `unresolved`. A person should look at the second first.
- **The reviewers** were eight separate Claude sessions, each given one attempt. They ran on `claude-opus-5-6`, the same model as translator A, and took one to three minutes each. **No person has confirmed any review.**
- **One [deviation](../../../fixtures/blind-trial/deviations.md)** is logged.
