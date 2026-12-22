---
id: E3
title: "Hermeneutic model: vocabulary, rules and versions"
type: epic
priority: 5
requirements: [R1, R2]
depends_on: [E2, E7, E8]
---

# E3 · Hermeneutic model: vocabulary, rules and versions

## User outcome

A hermeneutic is a single object that can be inspected. It has an ID, a version, the forms of expression it recognises (predicates with arity and argument roles) and the rules that license relationships. A reader can see which hermeneutic, and which version of it, produced each classification. A program that uses an expression the hermeneutic does not recognise still compiles, with a diagnostic.

## Requirements covered

- **R1:** a hermeneutic specifies the forms it recognises and the rules that license relationships. Inspect and version file-based readings.
- **R2:** atoms that are grammatical but unrecognised survive compilation. Assessable moves keep every matching rule or give one leap when none match.

## Dependencies

- E8 supplies the module loader and reading selection.
- E1, which supplies the minimal hermeneutic structure and the matcher.
- E2 supplies the full expression grammar, including opaque expressions.
- E7 supplies multi-rule assessment and the comparison of three readings. Review which distinctions the vocabulary and rule model can express before finalising them.

## Scope

- Hermeneutic data model: `id`, `version`, `description`, `vocabulary` (predicate name, arity, argument role names, gloss) and `rules` (name, premise pattern, conclusion pattern, relationship kind, gloss).
- Validation of the hermeneutic itself when it is loaded. Rule names must be unique within a hermeneutic version, rules must use declared predicates, and every variable in a conclusion must be bound by the premise.
- Checking atoms against the vocabulary: unknown predicate, or a known predicate with the wrong arity. These give warnings, not errors.
- A catalogue of installed .hn libraries and `hermeneia hermeneutics list` / `show <id>`.
- Expose imports and explicitly enabled rules, including disabled variants.
- The hermeneutic is serialised to JSON, both for the report and for the translation packet in E5.

## Acceptance tests

| Case | Observable result |
| - | - |
| Unrecognised but grammatical expression | The atom survives. A warning diagnostic names the unknown predicate. An assessable move that touches it, if no rule covers the move, is a `hermeneutical_leap`. |
| Participant mismatch | A2 is `loses_again(Orpheus, Persephone)`. The rule does not match, A1 → A2 is a leap, and the reason names `orpheus` v1. |
| Overlapping warrants | E7 fixtures keep all matching rules with distinct names and independent grounds. Duplicate rule names fail validation. |
| Opposing claims | Both atoms survive. Only an explicit rule may license contradiction. With `orpheus` v1 the move is a leap (FL-2). |
| Invalid hermeneutic | A rule that uses an undeclared predicate fails when the hermeneutic loads, with a clear error. It is never reported as a leap. |
| Version traceability | Each report states the hermeneutic `id` and `version`. Each licensed relationship names its rule. |
| `show orpheus` | Prints the vocabulary and rules in readable form and as JSON. |

## Exclusions

- General proof search. E8 owns the initial proof language.

## Open questions

- Which limitations from E7 warrant changes to the model after the MVP? [The E7 review](../../demo/E7.md#recommendations) recommends:
  - Keep one premise per narrative rule and no priority between rules.
  - Have `show` list each rule's pattern and note, and point out enabled rules with the same condition.
  - Defer joint premises, new participants in a conclusion, and a relation for what an atom stands for.
