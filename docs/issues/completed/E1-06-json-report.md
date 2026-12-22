---
id: E1-06
title: JSON report emitter
type: issue
epic: E1
priority: 6
requirements: [R4]
depends_on: [E1-05]
---

# E1-06 · JSON report emitter

## Goal

Serialise a `CompileResult`, or a syntax error, into the deterministic JSON report that `fixtures/backward-glance/expected*.report.json` defines.

## Tasks

- [x] `src/report/json.rs`:
  - `to_report(result, hermeneutic) -> Report` and `to_json(&Report) -> String`, using `serde` and `serde_json` (struct field order gives the key order). The output has 2-space indentation and keys in a fixed order (not sorted, so that it reads like the brief's example). It ends with a trailing newline.
  - A successful compilation gives `status: "compiled"`, `hermeneutic {id, version}`, `scope`, `atoms[]`, `relationships[]`, `unassessed[]` and `diagnostics[]`.
  - Each atom has `id`, `source`, `expression {predicate, args[]}` and `span`. Each arg has a type, such as `{"constant": "Orpheus"}` or `{"string": "…"}`.
  - A licensed relationship has `from`, `to`, `kind`, `rule`, `bindings` and `supporting_atoms`.
  - A leap has `from`, `to`, `kind: "hermeneutical_leap"`, `rule: null` and `reason`.
  - A syntax error gives `status: "syntax_error"`, the `hermeneutic`, `atoms: []`, `relationships: []` and `diagnostics: [{code, severity, message, span}]`.
- [x] No timestamps, absolute paths or other environment-dependent data (AS-7). Spans use 1-based lines and columns.
- [x] Unit tests: the reference run equals `expected.report.json`, and the control run equals `expected.no-return-rule.report.json`.

## Acceptance criteria

- Golden comparisons pass byte for byte.
- Emitting the same result twice gives identical strings.

## Notes

- If the report shape needs to differ from the E1-02 fixture, update the fixture in the same commit and say why.
- Formal schema and `report_version` are left for E4.
- Decided: a syntax error has its own function, `syntax_error_report(error, hermeneutic)`. `Report` is an enum whose variant gives the `status`, so a syntax error report cannot hold atoms or relationships. It has no `scope` or `unassessed`, because nothing was assessed.
- Decided: the report has its own types that mirror the compiler's, so an internal rename cannot silently change the report.
- Decided: a variable bound to a constant is written as a bare string, as in the brief and the fixture. One bound to a quoted string is written as `{"string": "…"}`, because E1-05 treats the two as different arguments (AS-10).
- Decided: an atom with no `source` line has `source: null`.
- The fixtures did not need to change.
