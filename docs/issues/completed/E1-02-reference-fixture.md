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

- [x] `fixtures/backward-glance/passage.txt`, containing the three sentences from the brief exactly as written.
- [x] `fixtures/backward-glance/program.hn`, the hand-authored program. Proposed notation (it may change during E1-03, but update the fixture if it does):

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
- [x] `fixtures/backward-glance/expected.report.json`, the report under `orpheus` v1. It follows the brief's shape and adds:
  - `expression` for each atom (the parsed predicate and its arguments)
  - `supporting_atoms` on the licensed relationship
  - `unassessed: [{"from": "A1", "to": "A3"}]`
  - `diagnostics: []`
- [x] `fixtures/backward-glance/expected.no-return-rule.report.json`, the control run, with two leaps. The `atoms` array must be identical to the one in the reference report.
- [x] `fixtures/backward-glance/README.md`, which explains each file and the control experiment in a few lines.

## Acceptance criteria

- The fixture files exist and are valid JSON. A test checks that each JSON file parses, and that the `atoms` arrays of the two expected reports are equal.
- A2 → A3 in both reports has `kind: hermeneutical_leap`, `rule: null` and a reason that names `orpheus` v1.

## Notes

- The expected reports are the contract. If the implementation later disagrees with them, change the fixture deliberately and explain why in the commit message.
- Decided: the program is the proposed notation unchanged, with one atom per sentence and a leading comment line.
- Decided: in each atom's `expression`, an argument is written with its type, `{"constant": "Orpheus"}` or `{"string": "…"}`. `bindings` map a variable to the plain value (`"x": "Orpheus"`), as in the brief's example.
- Decided: an atom's `span` runs from the start of its ID to the end of its `source` line. Lines and columns are 1-based and `end_column` is exclusive (AS-9). E1-03 must produce these spans.
- Decided: the leap reason is the generic `"No matching rule in orpheus v1"` that E1-05 specifies, rather than the brief's more specific wording. The brief allows this when a more specific explanation would be speculative.
- Decided: `serde_json` is added now as a **dev-dependency** only, so the fixture test can parse the reports. It becomes a runtime dependency in E1-06 (AS-1).
- The JSON uses 2-space indentation with a trailing newline, the layout `serde_json::to_string_pretty` produces, so E1-06 can compare byte for byte.
- The check is in `tests/fixtures.rs`. Besides parsing and comparing `atoms`, it checks that A1 → A2 is licensed only in the reference run, and that A1 → A3 is unassessed and never a leap.
