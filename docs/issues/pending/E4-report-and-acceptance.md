---
id: E4
title: "Report contract and acceptance suite"
type: epic
priority: 4
requirements: [R2, R4]
depends_on: [E2, E3]
---

# E4 · Report contract and acceptance suite

## User outcome

A reader, or a downstream tool such as a later HTML view, can rely on a documented and versioned JSON report. Every case in the brief's acceptance table has a checked-in fixture and a passing test. The reader can trust that every classification is traceable and can be reproduced.

## Requirements covered

- **R2:** all compilable inputs give a report, including single atoms, all-leap programs and opposing claims.
- **R4:** the complete report: atoms with their parsed expressions and evidence, relationships with grounds and supporting atoms, the scope policy, unassessed pairs and diagnostics.

## Dependencies

- E2, which supplies the evidence fields, opaque atoms and diagnostics that the report must carry.
- E3, which supplies the vocabulary diagnostics and the hermeneutic metadata.

## Scope

- A JSON Schema for the report in `schema/report.schema.json`, with a `report_version` field. Every golden file is validated against it in CI.
- Report documentation in `docs/report.md`, with a field-by-field description and the reference example.
- Grounds for each relationship. A licensed relationship has the rule, the bindings, the supporting atom IDs and the rule's gloss. A leap has `rule: null` and a reason that is precise but generic ("No matching rule in orpheus v1"), unless a more specific reason can be derived.
- A fixture layout in `fixtures/<case>/`, containing the program, the hermeneutic settings and the expected report.
- The acceptance cases from the brief that earlier epics do not cover.

## Acceptance tests

| Case | Observable result |
| - | - |
| Reference passage | Unchanged from E1, and valid against the schema. |
| Rule removed | Two leaps. The atoms are identical to the reference. |
| Participant mismatch | The return rule does not match, and the move is a leap. |
| Single atom | `status: compiled`. One atom, `relationships: []`, nothing unassessed. |
| Opposing claims | Both atoms survive. Their relationship is whatever `orpheus` v1 decides (a leap, per FL-2). |
| Unrecognised but grammatical expression | The atom survives with a warning. The move is a leap. |
| Malformed syntax | A located diagnostic, no relationships and `status: syntax_error`. |
| Repeat compilation | The same program, hermeneutic version and settings give byte-identical reports. |
| Schema | Every golden report validates against the schema. |

## Exclusions

- The HTML report (deferred, although the schema is designed so that a renderer can consume it).
- Performance work.

## Open questions

- None beyond FL-1 and FL-2.
