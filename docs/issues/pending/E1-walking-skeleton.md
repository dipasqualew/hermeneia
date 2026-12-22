---
id: E1
title: "Walking skeleton: the backward glance end to end"
type: epic
priority: 1
requirements: [R1, R2, R4]
depends_on: []
---

# E1 · Walking skeleton: the backward glance end to end

## User outcome

A reader runs one command on the hand-authored backward-glance program and gets a JSON report. In the report they can point to A1 → A2 and see that `return_condition` licensed it, with bindings `x=Orpheus, y=Eurydice`. They can point to A2 → A3 and see a `hermeneutical_leap`. If the rule is switched off, the same program gives two leaps, and the atoms and source evidence are unchanged.

This is the smallest end-to-end demonstration in the brief ("First demonstration").

## Requirements covered

- **R1 (minimal):** one hardcoded hermeneutic, `orpheus` v1. It has the predicates it recognises and one rule, `return_condition`.
- **R2:** a valid program compiles to atoms and assessed relationships. A move that no rule licenses is a `hermeneutical_leap`.
- **R4:** a JSON report shows the atoms, their parsed expressions, the relationships and the grounds for each one.

## Dependencies

None. This is the first epic.

## Acceptance tests

| Case | Observable result |
| - | - |
| Reference passage | `status: compiled`. Three atoms. A1 → A2 is `narrative_consequence` via `return_condition` with bindings `{x: Orpheus, y: Eurydice}`. A2 → A3 is `hermeneutical_leap` with `rule: null` and a reason. |
| Control experiment (rule removed) | Same program. Both moves are `hermeneutical_leap`. The `atoms` array is byte-identical to the reference run. |
| Scope reported | The report has `scope: adjacent_forward` and lists A1 → A3 as unassessed, not as a leap. |
| Malformed program (smoke) | Exit code `1` and a diagnostic with line and column. No relationships, so no leap is invented. |
| Determinism | Compiling twice gives byte-identical output. |
| Demo recorded | The commands, their output and the test run are checked in under `docs/demo/E1.md`. |

## Exclusions

- Opaque expressions, uncertainty markers, negation, modality and speaker attribution (E2).
- Rich diagnostics and error recovery beyond the first syntax error (E2).
- Declared vocabulary and diagnostics for unrecognised expressions (E3).
- The remaining acceptance cases from the brief (E4).
- Any LLM involvement (E5).
- HTML output, a configuration language for hermeneutics, multi-premise rules and non-adjacent scopes.

## Open questions

- None block this epic. See FL-1 to FL-3 in `docs/assumptions.md` for later epics.

## Issues

| ID | Title |
| - | - |
| E1-01 | [Project scaffold and tooling](../completed/E1-01-project-scaffold.md) |
| E1-02 | [Reference fixture: passage, program and expected report](../completed/E1-02-reference-fixture.md) |
| E1-03 | [Minimal narration grammar and parser](../completed/E1-03-minimal-parser.md) |
| E1-04 | [Hermeneutic model and hardcoded `orpheus` v1](../completed/E1-04-orpheus-hermeneutic.md) |
| E1-05 | [Scope policy and rule assessment](../completed/E1-05-scope-and-assessment.md) |
| E1-06 | [JSON report emitter](../completed/E1-06-json-report.md) |
| E1-07 | [`hermeneia compile` CLI](../completed/E1-07-cli.md) |
| E1-08 | [Golden tests, control experiment and recorded demo](E1-08-golden-tests-and-demo.md) |
