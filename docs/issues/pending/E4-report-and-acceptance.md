---
id: E4
title: "Report contract and acceptance suite"
type: epic
priority: 18
requirements: [R2, R4, R5, R7]
depends_on: [E2, E3, E10, E12, E14, E17]
---

# E4 · Report contract and acceptance suite

## User outcome

A reader or downstream tool can rely on a documented and versioned JSON report. Every compiler case in the brief has a checked-in fixture and a passing test. The reader can trust that every classification is traceable and can be reproduced.

## Requirements covered

- **R2:** all compilable inputs give a report, including single atoms, all-leap programs and opposing claims.
- **R4:** the complete report: atoms with their parsed expressions and evidence, relationships with grounds and supporting atoms, the scope policy, optional enumeration of unassessed pairs and diagnostics.
- R5 and R7 cover verified evidence, negative evidence, dependencies and diagnostics in the Lean reports.

## Dependencies

- [E19](../completed/E19-ethics-in-lean.md) supplies the complete Part I reading. Preserve its dependency links and rule counts when versioning the reports.
- E14 supplies the seven-case reports. E12 reviews their interpretation alongside earlier scopes.
- E17 supplies a second judgement. E15 and E16 supply reviewed translations and trial records that must remain replayable across report versions.
- E10 supplies the cross-tradition evidence cases.
- E2, which supplies the evidence fields, opaque atoms and diagnostics that the report must carry.
- E3, which supplies the vocabulary diagnostics and the hermeneutic metadata.

## Scope

- A JSON Schema with distinct variants for narration, Rust reconstruction and Lean assessment in `schema/report.schema.json`, with a `report_version` field. Every golden file is validated against it in CI.
- Report documentation in `docs/report.md`, with a field-by-field description and the reference example.
- [Move outcomes](../../assumptions.md#how-to-read-a-move) with separate assertion evidence. A move can have several licensed relationships. An indeterminate move identifies its opaque endpoints and gives a reason.
- Grounds for each relationship. A licensed relationship has the rule, the bindings, the supporting atom IDs and the rule's gloss. A leap has `rule: null` and a reason that is precise but generic ("No matching rule in orpheus v1"), unless a more specific reason can be derived.
- A fixture layout in `fixtures/<case>/`, containing the program, the hermeneutic settings and the expected report.
- The acceptance cases from the brief that earlier epics do not cover.

## Acceptance tests

| Case | Observable result |
| - | - |
| Reference passage | Same atoms and classifications as E1. A1 → A3 is unassessed by scope. The versioned report validates. |
| Compact scope | Unassessed pairs are implicit by default. Optional enumeration agrees with the scope and changes no assessment. |
| Multiple warrants | Every match appears with independent grounds, including matches of the same kind. No leap accompanies a match. |
| Opaque content | In-scope moves touching opaque text are indeterminate. Other forward pairs outside scope remain unassessed. |
| Asserted inference | The report preserves “Therefore” alongside the unsupported conclusion. Marker changes leave the rule results unchanged. |
| Rule removed | Two leaps. The atoms are identical to the reference. |
| Participant mismatch | The return rule does not match, and the move is a leap. |
| Single atom | `status: compiled`. One atom, `relationships: []`, nothing unassessed. |
| Opposing claims | Both atoms survive. Their relationship is whatever `orpheus` v1 decides (a leap, per FL-2). |
| Unrecognised but grammatical expression | The atom survives with a warning. The move is a leap. |
| Malformed syntax | A located diagnostic, no relationships and `status: syntax_error`. |
| Repeat compilation | The same program, hermeneutic version and settings give byte-identical reports. |
| Reconstructions | Validate linked citations, applications, alternatives and transitive commitments. Distinguish unsupported inference, opaque input, resource exhaustion and bad references from leaps. |
| Classical corpus | Validate all seven cases and failure controls. Keep the scope, checked evidence, rejected attempts, dependent results, source maps and backend errors distinct. |
| Two hermeneutics | Identify the judgement, its rules and what its evidence establishes. Catch a report that attributes one system's evidence to the other. |
| Saved readings | E11 comparisons, E15 translations and E16 trial results remain reproducible. Earlier raw replies and the frozen trial record survive schema changes. |
| Schema | Every golden report validates against the schema. |

## Exclusions

- Building the viewer belongs to E11. Check the contract against its needs, [the questions that its walkthrough left](../../demo/E11.md#7-what-was-hard-to-find) and the results of E12.
- Performance tuning beyond eliminating eager enumeration of unassessed pairs.

## Open questions

- How should the schema signal the transition from E1's required list to optional enumeration?

## Issues

| ID | Title |
| - | - |
| E4-01 | [Make unassessed pairs implicit by default](E4-01-implicit-scope.md) |
| E4-02 | [Show asserted connections alongside warrants](E4-02-assertions-and-warrants.md) |
| E4-03 | [Version the report and verify the acceptance fixtures](E4-03-report-contract.md) |
