---
id: E1-03
title: Minimal narration grammar and parser
type: issue
epic: E1
priority: 3
requirements: [R2]
depends_on: [E1-01, E1-02]
---

# E1-03 · Minimal narration grammar and parser

## Goal

Parse `fixtures/backward-glance/program.hn` into a typed AST that records source positions. Report a malformed program as a located syntax error, never as a partial result.

## Grammar for E1 (minimal)

```ebnf
program     = { blank | comment | atom } ;
atom        = atom_id ws expression newline [ indent "source" ws string newline ] ;
atom_id     = "A" digit { digit } ;
expression  = predicate "(" [ argument { "," argument } ] ")" ;
predicate   = lower { lower | digit | "_" } ;
argument    = constant | string ;
constant    = upper { letter | digit | "_" } ;
string      = '"' { char | '\"' } '"' ;
comment     = "#" { any } newline ;
```

## Tasks

- [x] `src/syntax/ast.rs`, with immutable value types (`#[derive(Debug, Clone, PartialEq, Eq)]`): `Program { atoms }`, `Atom { id, expression, source, span }`, `Expression { predicate, args }`, `Arg::Constant(name)` / `Arg::String(value)` and `Span { line, column, end_line, end_column }`.
- [x] `src/syntax/parser.rs`, a hand-written line-oriented lexer and parser. `parse(text: &str) -> Result<Program, SyntaxDiagnostic>`. On the first error it returns `Err(SyntaxDiagnostic { code, message, span })`.
- [x] Diagnostic codes for E1: `E001 unexpected token`, `E002 unterminated string`, `E003 missing closing parenthesis` and `E004 source line without atom`.
- [x] A short `docs/language.md` stub that holds the grammar above. E2 expands it.
- [x] Unit tests for the reference program, the empty program, a single atom, string arguments with escaped quotes, comments and blank lines, and each error code with its expected line and column.

## Acceptance criteria

- Parsing the reference program gives three atoms, A1 to A3, with the expected predicates, arguments and source quotations.
- `A1 looks_back(Orpheus, Eurydice` (the closing parenthesis is missing) returns `E003` at line 1, with the column pointing to the end of the line.
- The parser never returns a partially built program after an error.

## Notes

- Error recovery and multiple diagnostics are left for E2.
- Duplicate ID checking is also left for E2. In E1, a duplicate ID can raise a plain `E001`-style error.
- Decided: a duplicate ID is reported as `E001` on the second ID, and the message names the line of the first one.
- Decided: `E003` is a zero-width span just past the last character of the line, where the `)` belongs. For the acceptance example (31 characters) that is line 1, column 32. The issue's "end of the line" is read as this position.
- Decided: reaching the end of the line anywhere inside an argument list (`p(`, `p(X,`) is `E003`. A wrong token inside the list (`p(X Y)`) is `E001`.
- Decided: `E004` is checked on the `source` keyword before the rest of the line, so it wins over a later `E002`. A blank line or comment between an atom and its `source` line counts as "without atom", as the grammar requires the source line to follow directly. A second `source` line is also `E004`.
- Decided: an indented line that is not a comment and does not start with `source` is `E001`.
- Decided: whitespace is spaces and tabs. It is allowed around arguments and commas, but not between the predicate and `(`. Trailing whitespace is ignored. `\r\n` line endings are accepted.
- Decided: strings support `\"` and `\\`. Any other escape is `E001`.
- Decided: columns count Unicode scalar values (added to AS-9).
- Decided: diagnostic codes are an enum, `DiagnosticCode`, with `as_str()` giving `E001` and so on. `SyntaxDiagnostic` implements `Display` (`line:column: code: message`) and `std::error::Error`, ready for the CLI in E1-07.
- `tests/parser.rs` parses the reference program and checks every atom field, including spans, against `atoms` in `expected.report.json`. The fixture needed no change.
