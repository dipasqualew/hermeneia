---
id: E7-02
title: "Compare three readings of one passage"
type: issue
epic: E7
priority: 2
requirements: [R1, R2, R4]
depends_on: [E7-01, E8]
---

# E7-02 · Compare three readings of one passage

## Goal

Find out whether different interpretive principles can change what counts as grounds for a move while the words, segmentation and formal expressions stay fixed.

## Tasks

- [x] Choose one short passage with enough evidence for all three readings. Save it with one hand-authored, headerless program in `fixtures/three-readings/`. Keep any claims about motives or sacred significance that the passage leaves implicit in the readings.
- [x] Before running the compiler, write down what each reading should recognise and why. Include a move one reading should leave unsupported.
- [x] Define three fixture .hn readings with IDs, versions, vocabulary and a small set of explained rules each. Try narrative cause, psychological motive and religious symbolism. Include overlapping warrants within one reading.
- [x] Parse once, compile under each with `adjacent_forward` and save the reports. Test the results offline and document the command in `docs/demo/E7.md`.
- [x] Compare intended and observed results by move. Record limits and recommendations for E2 and E3 in the demo and link the findings from the affected issues.

## Acceptance criteria

- A single documented test command reproduces all three reports. The atoms, quotations, markers, spans and scope match across runs.
- The comparison shows at least one change in whether a move has a warrant and one pair with multiple warrants within a reading. Each warrant can be traced to a rule and its grounds.
- The review explains which differences arise from different matching conditions and which only rename a kind. It documents any reading the model cannot represent without adding information to the narration.
- The review includes a joint-premise example and identifies what scope, matching and reporting would each need to support it. Any proposed change to R1–R4 is flagged before implementation.

## Notes

- A negative finding about expressiveness is useful. Preserve the intended reading alongside the engine's actual output.
- For example, a tragic reading might need love (A1), fear of loss (A2) and a backward glance (A3) together to interpret a loss (A4). One joint warrant `{A1, A2, A3} → A4` differs from three independent edges. Explore a directed hypergraph on paper, retaining `supporting_atoms` for the joint support. Compare with E8 joint premises, keeping the adjacent scope intact.
- Results, review and recommendations are in [`docs/demo/E7.md`](../../demo/E7.md). The files are in [`fixtures/three-readings/`](../../../fixtures/three-readings/README.md), and `tests/three_readings.rs` checks them.
- The predictions in `intended.md` were written before the readings were compiled, and not edited afterwards. One of 15 failed: a rule cannot bring in the god who sets the trial.
- Main finding: for a move whose first atom has distinct arguments, two warrants are always the same condition under two names. Readings differ in substance only in which pairs of predicates they connect.
- The three readings share one vocabulary module, since a narration can only use one set of predicates.
- The passage has the god's command as an atom of its own, so that a joint premise could be tried. `Limits.JointPremises.hn` shows it working as a claim and refused as a narrative rule.
- No change to R1–R4 is proposed. A joint premise in narrations would change what R2 means by a move, so it would have to be flagged first.
- No compiler code changed.
