---
id: E17
title: "Test a second hermeneutic on the same words"
type: epic
priority: 17
requirements: [R1, R4, R5, R6, R7]
depends_on: [E12, E14]
---

# E17 · Test a second hermeneutic on the same words

## User outcome

A reader can ask two distinct questions of the same passage and see exactly what each system licenses, excludes or leaves open.

## Requirements covered

R1 and R5 require explicit selection and checked rule applications. R4, R6 and R7 preserve the senses, sources, evidence and limits of each judgement.

## Dependencies

E12 supplies the observed limits and candidate questions from the completed Part I reading and earlier cases. E14 supplies the classical baseline and failure controls. This work follows the completed [classical milestone](../../../brief.md#corpus-and-acceptance).

## Acceptance tests

- Specify a genuinely different judgement and a near miss before implementation. Choose the account from observed examples.
- Check an application offline, reject an unauthorized rule and keep both systems isolated. Replay the classical controls unchanged.
- Test the frozen second account on a reserved passage. Show both readings, actual dependencies and failed predictions without conflating their outcomes.

## Exclusions

Automatic interpretation, implicit switching, general translation between systems, a general-purpose logic framework and broad library expansion.

## Open questions

Which account justifies its cost in E12's evidence? Which parts of the existing checker and reader can safely be shared?

## Issues

| ID | Title |
| - | - |
| E17-01 | [Define what the second hermeneutic licenses](E17-01-second-judgement.md) |
| E17-02 | [Check the second hermeneutic under explicit selection](E17-02-separate-checker.md) |
| E17-03 | [Compare the two systems on a reserved passage](E17-03-transfer.md) |
