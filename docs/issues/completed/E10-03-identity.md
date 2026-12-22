---
id: E10-03
title: "Keep names, identity and substitution separate"
type: issue
epic: E10
priority: 3
requirements: [R1, R2, R4]
depends_on: [E10-01]
---

# E10-03 · Keep names, identity and substitution separate

## Goal

Find out what a shared ship name, an explicit distinction and an assertion of equality each allow a reader to conclude.

## Tasks

- [x] Write formal controls alongside the ship work using [`Std.Identity`](../../../library/Std.Identity.hn). Link each to a passage locator or mark it as a hypothetical test.
- [x] Repeat the [shared attribute experiment](../../../fixtures/ethics/SharedAttribute.hn) with two ships bearing the same name. Try to infer equality and to transfer a fact about one ship to the other.
- [x] Test a supplied equality as a premise for the transfer. Separately unfold an explicit `Distinct` hypothesis and inspect the definition and input in the report.

## Acceptance criteria

- Separate variable names establish neither equality nor its denial. A common name alone warrants neither equality nor transfer of a fact about a ship's planks.
- Even with `Equal(x, y)` supplied, the transfer is a leap without a selected principle. The two arguments stay visible in the facts.
- Unfolding `Distinct(x, y)` yields `not Equal(x, y)` with a trace to `Std.Identity.Distinct`. Merely importing the definition supplies no fact.
- The parallel *Ethics* controls still give leaps for both `Same` and `Exchanged`.

## Notes

AS-18 and [decision 001](../../decisions/001-reconstructions.md) distinguish an explicit expansion from an equality law. Keep separate claims for the controls so one hypothesis cannot settle another test.

- The controls are in [`Stories.Ship.Identity.hn`](../../../fixtures/ship/Stories.Ship.Identity.hn), the outcomes in the [README of the fixture](../../../fixtures/ship/README.md#names-identity-and-substitution), and the tests in `tests/ship_identity.rs`.
- Three claims cite S4 and S7. The other seven have a note that starts with "Hypothetical test."
- Decided: add an entry, `WithSubstitution.hn`, that selects a substitution principle for planks. With nothing enabled every `apply *` fails, so the contrast shows that the principle is what was missing. Only `GivenEqualPlanks` changes, and the controls about names stay leaps.
- Decided: test an imported but unsupplied `Distinct` with an `unfold` step. It gives `missing_premise`, so that claim is `indeterminate` and not a leap.
- No compiler code changed, and `Std.Identity` is as it was.
