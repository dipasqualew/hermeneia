---
id: E3
title: "Hermeneutic model: vocabulary, rules and versions"
type: epic
priority: 3
requirements: [R1, R2]
depends_on: [E1]
---

# E3 · Hermeneutic model: vocabulary, rules and versions

## User outcome

A hermeneutic is a single object that can be inspected. It has an ID, a version, the forms of expression it recognises (predicates with arity and argument roles) and the rules that license relationships. A reader can see which hermeneutic, and which version of it, produced each classification. A program that uses an expression the hermeneutic does not recognise still compiles, with a diagnostic.

## Requirements covered

- **R1:** a hermeneutic specifies the forms it recognises and the rules that license relationships. One hardcoded hermeneutic is still enough.
- **R2:** atoms that are grammatical but unrecognised survive compilation. Moves that no rule covers become leaps.

## Dependencies

- E1, which supplies the minimal hermeneutic structure and the matcher.
- E2 is recommended first, because vocabulary checks apply to the full set of expression forms. The two can overlap.

## Scope

- Hermeneutic data model: `id`, `version`, `description`, `vocabulary` (predicate name, arity, argument role names, gloss) and `rules` (name, premise pattern, conclusion pattern, relationship kind, gloss).
- Validation of the hermeneutic itself when it is loaded. Rules must use declared predicates, and every variable in a conclusion must be bound by the premise.
- Checking atoms against the vocabulary: unknown predicate, or a known predicate with the wrong arity. These give warnings, not errors.
- A registry of built-in hermeneutics (only `orpheus` v1 for now) and `hermeneia hermeneutics list` / `show <id>`.
- A test-only way to derive variants (for example `orpheus` without `return_condition`) without a public configuration language (AS-6).
- The hermeneutic is serialised to JSON, both for the report and for the translation packet in E5.

## Acceptance tests

| Case | Observable result |
| - | - |
| Unrecognised but grammatical expression | The atom survives. A warning diagnostic names the unknown predicate. A move that touches it, if no rule covers the move, is a `hermeneutical_leap`. |
| Participant mismatch | A2 is `loses_again(Orpheus, Persephone)`. The rule does not match, A1 → A2 is a leap, and the reason names `orpheus` v1. |
| Invalid hermeneutic | A rule that uses an undeclared predicate fails when the hermeneutic loads, with a clear error. It is never reported as a leap. |
| Version traceability | Each report states the hermeneutic `id` and `version`. Each licensed relationship names its rule. |
| `show orpheus` | Prints the vocabulary and rules in readable form and as JSON. |

## Exclusions

- A public language or file format for defining hermeneutics.
- More than one tradition or hermeneutic in the product (test variants are allowed).
- Rules with several premises, negated premises or chains of rules.

## Open questions

- FL-2: whether `contradiction` is a built-in relationship kind or must come from a rule.
