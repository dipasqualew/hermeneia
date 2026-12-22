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

- E1 supplies the hermeneutic model, matcher and rule removal control.
- E8 loads vocabulary, roles, notes and selected rules from modules. The resolver already checks declarations and bindings. E3 closes the gaps in the Rust model's validation and retains the module information needed for inspection.
- E2 supplies the full expression grammar, including opaque expressions.
- E7 supplies multi-rule assessment and the [comparison of three readings](../../demo/E7.md#real-differences-and-new-names). Two warrants can give different explanations for exactly the same condition.

## Scope

- Hermeneutic data model: `id`, `version`, `description`, `vocabulary` (predicate name, arity, argument role names, gloss) and `rules` (name, premise pattern, conclusion pattern, relationship kind, gloss).
- Validation of the hermeneutic itself when it is loaded. Rule names must be unique within a hermeneutic version, rules must use declared predicates, and every variable in a conclusion must be bound by the premise.
- Checking atoms against the vocabulary: unknown predicate, or a known predicate with the wrong arity. These give warnings, not errors.
- A catalogue of embedded and local `.hn` readings through `hermeneia hermeneutics list` and `hermeneia hermeneutics show ID|READING.hn`.
- Expose imports and explicitly enabled rules, including disabled variants.
- The hermeneutic is serialised to JSON, both for the report and for the translation packet in E5.

## Acceptance tests

| Case | Observable result |
| - | - |
| Unrecognised but grammatical expression | The atom survives. A warning diagnostic names the unknown predicate. An assessable move that touches it, if no rule covers the move, is a `hermeneutical_leap`. |
| Wrong arity | A warning names the predicate and gives the expected and actual argument counts. The atom survives even in a one-atom program. |
| Participant mismatch | A2 is `loses_again(Orpheus, Persephone)`. The rule does not match, A1 → A2 is a leap, and the reason names `orpheus` v1. |
| Overlapping warrants | E7 fixtures keep each matching rule's name, bindings and supporting atoms, even when the evidence is identical. Duplicate rule names fail validation. |
| Opposing claims | Both atoms survive. Only an explicit rule may license contradiction. With `orpheus` v1 the move is a leap (FL-2). |
| Invalid hermeneutic | A rule that uses an undeclared predicate fails when the hermeneutic loads, with a clear error. It is never reported as a leap. |
| Version traceability | Each successful narration report states the hermeneutic `id` and `version`. Each licensed relationship names its rule. |
| Catalogue | `hermeneutics list` identifies available readings by ID and version and shows how to select each one. |
| `show orpheus` | Prints the vocabulary, imports and rules in readable form and as JSON. The selected variant agrees with the compiled report. |
| Same condition | Inspecting E7's `motive` identifies the shared condition of `fear_of_loss` and `need_to_see`. Both notes and both warrants remain distinct. |

## Exclusions

- General proof search and changes to the reconstruction checker.
- Joint narrative premises, new participants in a conclusion and a relation for what an atom stands for.
- The versioned report schema (E4) and the translation packet itself (E5).

## Open questions

- Which limitations from E7 warrant changes after the MVP? For E3, follow [the review](../../demo/E7.md#recommendations). Keep one plain premise and no priority between rules. Make shared conditions visible in `show`.

## Issues

| ID | Title |
| - | - |
| E3-01 | [Validate reading vocabulary and rules](../completed/E3-01-reading-validation.md) |
| E3-02 | [Warn about unfamiliar predicates and wrong arity](../completed/E3-02-vocabulary-warnings.md) |
| E3-03 | [Describe the selected reading in JSON](../completed/E3-03-reading-json.md) |
| E3-04 | [List available readings](../completed/E3-04-catalogue.md) |
| E3-05 | [Show a reading and its shared rule conditions](../completed/E3-05-show-reading.md) |
| E3-06 | [Verify E3 through the CLI](E3-06-acceptance.md) |
