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

- [ ] `src/syntax/ast.rs`, with immutable value types (`#[derive(Debug, Clone, PartialEq, Eq)]`): `Program { atoms }`, `Atom { id, expression, source, span }`, `Expression { predicate, args }`, `Arg::Constant(name)` / `Arg::String(value)` and `Span { line, column, end_line, end_column }`.
- [ ] `src/syntax/parser.rs`, a hand-written line-oriented lexer and parser. `parse(text: &str) -> Result<Program, SyntaxDiagnostic>`. On the first error it returns `Err(SyntaxDiagnostic { code, message, span })`.
- [ ] Diagnostic codes for E1: `E001 unexpected token`, `E002 unterminated string`, `E003 missing closing parenthesis` and `E004 source line without atom`.
- [ ] A short `docs/language.md` stub that holds the grammar above. E2 expands it.
- [ ] Unit tests for the reference program, the empty program, a single atom, string arguments with escaped quotes, comments and blank lines, and each error code with its expected line and column.

## Acceptance criteria

- Parsing the reference program gives three atoms, A1 to A3, with the expected predicates, arguments and source quotations.
- `A1 looks_back(Orpheus, Eurydice` (the closing parenthesis is missing) returns `E003` at line 1, with the column pointing to the end of the line.
- The parser never returns a partially built program after an error.

## Notes

- Error recovery and multiple diagnostics are left for E2.
- Duplicate ID checking is also left for E2. In E1, a duplicate ID can raise a plain `E001`-style error.
