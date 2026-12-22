---
id: E10-04
title: "Check inverse and transitive uses of parthood"
type: issue
epic: E10
priority: 4
requirements: [R1, R2, R4]
depends_on: [E10-01]
---

# E10-04 · Check inverse and transitive uses of parthood

## Goal

Show exactly when a reader may reverse the roles of part and whole or follow a chain of parts.

## Tasks

- [ ] Declare local predicates for `PartOf(part, whole)` and `HasPart(whole, part)`. Give each direction of conversion its own assumption and give transitivity of `PartOf` a third.
- [ ] Supply explicit steps over the same claims with no assumptions enabled, each assumption alone and the required combination. Use a plank, a hull and a ship from one stage of the story.
- [ ] Test the wrong argument order, a mismatched middle term and a chain of `HasPart` premises. Inspect the bindings and ordered inputs of every successful application.

## Acceptance criteria

- With imports alone, both inverse targets and the transitive target are leaps. Enabling one conversion verifies only its direction with the arguments exchanged. It never gives symmetry of `PartOf`.
- From `PartOf(p, h)` and `PartOf(h, s)`, only the explicit transitivity assumption licenses the direct step to `PartOf(p, s)`. A different middle term or another predicate fails to match it.
- A supplied two-step path to `HasPart(s, p)` records both transitivity and conversion in `rests_on`. Removing either breaks that path.
- The direct controls have all their inputs. If a later step loses an input, its diagnostic identifies the missing premise and the incomplete assessment is `indeterminate`.

## Notes

Use [wildcard applications](../../modules.md#declarations) to test selection without naming an inactive assumption. Compare the proposed meaning of parthood with [I P12 and P13](../../../fixtures/ethics/Ethics.I.Unity.hn) in E10-06. E9 checks those claims without assuming transitivity.
