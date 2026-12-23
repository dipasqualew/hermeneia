---
id: E19
title: "Read all of Spinoza’s Ethics I through Lean"
type: epic
priority: 14
requirements: [R1, R3, R4, R5, R6, R7]
depends_on: [E9, E11, E14, E15]
---

# E19 · Read all of Spinoza’s Ethics I through Lean

## User outcome

Open Part I and see how Spinoza gets from the definitions to the last proposition and the Appendix. Pick a conclusion to see its words, grounds, rules and Lean result. Pick an inference rule to see where the reconstruction uses it. Find a library definition and reuse it when translating another passage.

## Requirements covered

R1 and R3 guide the translation into an ordered narrative of typed claims under explicit rules. R5 checks the supplied steps in Lean. R6 supplies shared vocabulary. R4 and R7 make the results visible across the work.

## Dependencies

Use [E9’s edition and reconstruction](../../../fixtures/ethics/README.md) as a starting point. The earlier Rust modules cannot be imported by [typed modules](../../typed-modules.md). Use E15’s translation packet if useful, E14’s classical checker and [E11’s offline reader](../../demo/E11.md). Keep one editable reading. A person or a model can draft it.

## Acceptance tests

- One documented command after setup runs the saved Part I translation through Lean and produces the generated Lean files, reports and a linked visual overview offline.
- Account for the entire edition in order. Include definitions, axioms, P1–P36, each demonstration, corollaries, explanations, notes and the Appendix. Translate arguments in the prose too. Keep non-argument text readable in place.
- Each proposition has a source-linked formula. Each argument records its conclusion, grounds and proposed steps. Generate Lean for the whole sequence, including the targets of open moves. Show which steps actually checked and where a reading stops. A table of citations or a list of unproved headings alone fails.
- Follow a dependency across propositions, inspect alternative demonstrations of P11 and open a move in the Appendix. Follow a rule from its count to the step, the quoted text and the generated Lean. Distinguish editorial assumptions from Spinoza’s premises.
- Find a shared concept by a word from the text, see its definition and uses, and reuse the same declaration in another section.

## Exclusions

No accuracy target, second translation, new calculus, general proof search, catalogue redesign, report migration or full web app. Keep rough choices visible. When a proof stalls, record the missing step and keep translating. Add tooling only for a concrete obstacle to this reading.

## Open questions

Which concepts recur with the same meaning? Decide as the passages are translated. Keep distinct senses local until there is a reason to share them.

## Issues

| ID | Title |
| - | - |
| E19-01 | [Translate P1–P3 and open the results in the reader](../completed/E19-01-first-propositions.md) |
| E19-02 | [Reach P15 and extract a small standard library](../completed/E19-02-shared-vocabulary.md) |
| E19-03 | [Visualise dependencies and rule use across propositions](../completed/E19-03-rule-map.md) |
| E19-04 | [Complete P16–P36 and the Appendix](../completed/E19-04-complete-part-one.md) |
| E19-05 | [Find and reuse a concept from the complete reading](E19-05-discovery.md) |
| E19-06 | [Reuse Lean results when nothing has changed](../completed/E19-06-lean-cache.md) |
