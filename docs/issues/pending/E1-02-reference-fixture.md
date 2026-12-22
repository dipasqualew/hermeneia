---
id: E1-02
title: "Reference fixture: passage, program and expected report"
type: issue
epic: E1
priority: 2
requirements: [R2, R4]
depends_on: [E1-01]
---

# E1-02 · Reference fixture: passage, program and expected report

## Goal

Check in the acceptance target before writing the compiler: the passage, a hand-authored program and the expected JSON reports for the normal run and the control run. These files fix the notation and the report shape that E1-03 to E1-06 must produce.

## Tasks

- [ ] `fixtures/backward-glance/passage.txt`, containing the three sentences from the brief exactly as written.
- [ ] `fixtures/backward-glance/program.hn`, the hand-authored program. Proposed notation (it may change during E1-03, but update the fixture if it does):

  ```text
  # The backward glance
  A1 looks_back_before_daylight(Orpheus, Eurydice)
     source "Orpheus looked back at Eurydice before they reached daylight."
  A2 loses_again(Orpheus, Eurydice)
     source "He lost her again."
  A3 universal_claim("love always destroys what it loves")
     source "Therefore love always destroys what it loves."
  ```

  "Therefore" is kept in A3's source quotation. It is not turned into a premise.
- [ ] `fixtures/backward-glance/expected.report.json`, the report under `orpheus` v1. It follows the brief's shape and adds:
  - `expression` for each atom (the parsed predicate and its arguments)
  - `supporting_atoms` on the licensed relationship
  - `unassessed: [{"from": "A1", "to": "A3"}]`
  - `diagnostics: []`
- [ ] `fixtures/backward-glance/expected.no-return-rule.report.json`, the control run, with two leaps. The `atoms` array must be identical to the one in the reference report.
- [ ] `fixtures/backward-glance/README.md`, which explains each file and the control experiment in a few lines.

## Acceptance criteria

- The fixture files exist and are valid JSON. A test checks that each JSON file parses, and that the `atoms` arrays of the two expected reports are equal.
- A2 → A3 in both reports has `kind: hermeneutical_leap`, `rule: null` and a reason that names `orpheus` v1.

## Notes

- The expected reports are the contract. If the implementation later disagrees with them, change the fixture deliberately and explain why in the commit message.
