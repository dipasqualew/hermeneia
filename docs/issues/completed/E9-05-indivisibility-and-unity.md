---
id: E9-05
title: "Trace P12–P15 back to earlier results"
type: issue
epic: E9
priority: 5
requirements: [R1, R2, R4]
depends_on: [E9-04]
---

# E9-05 · Trace P12–P15 back to earlier results

## Goal

Let a reader start at P15 and work backwards through the argument, including places where only the text connects two results.

## Tasks

- [x] Add P12–P15 to the work and record the cases in the divisibility arguments. Keep each case's hypotheses local and mark any unsupported discharge of cases.
- [x] Follow the uses of P5 and P11 in P14 and of P14, D3, D5 and A1 in P15. Record the separate claims about being and conception, including any part left untranslated.
- [x] Run the complete sequence under two entry modules with the same work. Test coverage against E9-01 and record the expected checked dependencies, commitments and gaps per demonstration.

## Acceptance criteria

- Both runs cover P1–P15 with identical text, locators and cited grounds. Every demonstration has an inspectable result or an explicit reason assessment cannot be completed.
- Starting at P15, a reader can distinguish the reference to P14 from each actual use of P14 and follow the route back towards P11. Where a checked path ends, the report identifies the last supported step or missing ground.
- Checking only one part of a compound statement never verifies the whole. No conclusion follows merely from the order of propositions.

## Notes

Keep the [P14 and P15 citations](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) visible even if no one reconstruction spans the entire argument. E9 does not require closing these proofs.

- The modules and their results are described in [`fixtures/ethics/`](../../../fixtures/ethics/README.md#p12p15-outcomes), with the [route back from P15](../../../fixtures/ethics/README.md#back-from-p15). The tests are in `tests/ethics_unity.rs`. No change to the checker was needed.
- Decided: P12–P15 are in `Ethics.I.Unity`, with principles in `Readings.UnityBridges`. The two entry modules, `WithUnity` and `UnityWithoutNecessity`, differ only in *EssenceToNecessity*, so P11 has support under one and not the other.
- Decided: P14 and P15 each say several things. Their demonstrations have no formula, and each statement is a part (AS-34).
- Decided: each case in P12 and P13 concludes that a given `p` is not a part, from opposite hypotheses about `p`. The text supposes a division and finds it absurd. The steps take the same grounds in the opposite direction, so nothing has to be supposed.
- Decided: P14 applies P11 in every form that needs only `God(g)`, because the text does not choose.
- Decided: the corollaries to P13 and P14 and the notes to P13 and P15 are not reconstructed. P14 and P15 do not cite them.
- Result: no demonstration of P12–P15 is complete under either selection. P14 and the uses of it in P15 are `conditional`, because P5 rests on the division in P4. Without *EssenceToNecessity* they also lack P11, with the same outcome.
- Result: P14 and P15 depend on neither P12 nor P13.

For the epic's open question, these uses need distinct accounts:

| Topic | Kept apart | Where it matters | Competing interpretation |
| - | - | - | - |
| Sameness | Being God, not being distinct from God | P15: a mode of a substance that is not distinct from God is not thereby a mode of God | P14 says that God is the only substance, so every mode is his. This needs substitution of equals. |
| Sameness | Having the same nature, sharing an attribute, meeting the same definition | P13, first case (`SameNatureShares`). P8 uses `SameNature`. | They are one relation, as "nature or attribute" in P5 suggests. |
| Causation | Being produced by a whole, being a part of it | P12, first case (`FormedFromWhole`) | Dividing a thing produces nothing new, so P6 does not apply. |
| Existence | Not existing, being able to cease to exist | P12 and P13, second case (`NoCeasing`, `NecessaryNoCeasing`) | What exists by its nature is outside time, so ceasing does not apply to it. |
| Existence | Existing, being conceivable | P14 and P15 (`ConceivedAsExistent`) | To conceive a thing is not to grant it, so a substance besides God could be conceived though there is none. |
| Existence | Being in God, being impossible without him | P15 (`P15_dem_without`) | The second only restates the first. |
