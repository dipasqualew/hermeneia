# Ethics I, P1–P15

A reconstruction of three arguments: that one substance cannot produce another (P1–P6), that God necessarily exists (P7–P11), and that whatever is, is in God (P12–P15). [`source/`](source/README.md) has the text. [`docs/demo/E8.md`](../../docs/demo/E8.md#the-first-move-in-the-ethics) covers P1 and its controls. `tests/ethics_substance.rs`, `tests/ethics_existence.rs` and `tests/ethics_unity.rs` check the results below.

```sh
target/debug/hermeneia check fixtures/ethics/WithBridges.hn -I library
target/debug/hermeneia check fixtures/ethics/WithExistence.hn -I library
target/debug/hermeneia check fixtures/ethics/WithUnity.hn -I library
```

To read the argument from its end, start at [Back from P15](#back-from-p15), or follow the [recorded walkthrough](../../docs/demo/E9.md).

| Module | Contents |
| - | - |
| `Ethics.I.Definitions`, `Ethics.I.Axioms` | The vocabulary, the definitions and the axioms used |
| `Ethics.I.Propositions`, `Ethics.I.Substance` | P1, then P2–P6 and the corollary to P6 |
| `Ethics.I.Existence` | P7–P11 |
| `Ethics.I.Unity` | P12–P15 |
| `Readings.DependencePriority`, `Readings.SubstanceBridges`, `Readings.ExistenceBridges`, `Readings.UnityBridges` | Editorial principles, each with a note on the gap it closes |

## P1–P6: outcomes

The three entry modules import the same work and the same principles, and differ only in what they enable.

| Claim | `AxiomsOnly` | `WithoutProduction` | `WithBridges` |
| - | - | - | - |
| `P1` | `hermeneutical_leap` | `verified` | `verified` |
| `P2_dem` | `indeterminate` | `verified` | `verified` |
| `P3_dem` | `hermeneutical_leap` | `verified` | `verified` |
| `P4_dem` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P5_dem`, `P5_dem_by_modes` | `indeterminate` | `conditional` | `conditional` |
| `P6_dem` | `hermeneutical_leap` | `hermeneutical_leap` | `conditional` |
| `P6_C_dem1` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P6_C_dem2` | `indeterminate` | `hermeneutical_leap` | `verified` |

`verified` means that the written steps reach the claim under the enabled principles, not that Spinoza held them. An `indeterminate` claim names the step where assessment stopped in its `diagnostics`.

## P1–P6: printed grounds and actual support

The last column is for `WithBridges`. Names in italics are editorial principles.

| Claim | Printed grounds | What the steps use |
| - | - | - |
| `P1` | D3, D5 | D5, *Priority*. D3 is expanded, but the target does not depend on the result. |
| `P2_dem` | D3 | *Independence*, *NothingShared*. D3 is expanded, but the target does not depend on the result. |
| `P3_dem` | A5, A4 | A5, *A4_backwards* |
| `P4_dem` | A1, D3, D5, A4 | Nothing. The proof divides all things into two kinds, and the checker has no cases. |
| `P5_dem` | P4, P1, D3, D6 | *SetAside*, P4, *TotalDifference*. P1 is only cited. |
| `P5_dem_by_modes` | P4, P1, D3, D6 | P1, *SetAsideByPriority*, P4, D5, *TotalDifference*. Covers only substances with modifications. |
| `P6_dem` | P2, P3 | P5, P2, P3, *NoCauseNoProduction* |
| `P6_C_dem1` | A1, D3, D5, P6 | Nothing. P6 needs the external thing to be a substance, which is only one of the cases. |
| `P6_C_dem2` | A4, D3 | *Independence*, *A4_backwards*, *NoCauseNoProduction* |

Two things follow for a reader:

- P6 rests on P4 through P5, so it stays `conditional` even with every principle enabled. The second argument for its corollary uses neither, and is `verified`.
- The text moves from "not the cause" to "not produced" without a ground. Without *NoCauseNoProduction*, both arguments stop at the claim about causes.

## P7–P11: outcomes

These entry modules import P1–P11 and differ only in what they enable. `WithExistence` adds A7 and every principle of `Readings.ExistenceBridges` to the selection of `WithBridges`. `WithoutNecessity` leaves out *EssenceToNecessity*.

| Claim | `ExistenceAxiomsOnly` | `WithoutNecessity` | `WithExistence` |
| - | - | - | - |
| `P7_dem` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P7_dem_in_general` | `indeterminate` | `verified` | `verified` |
| `P8_dem` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P8_dem_finite` (part) | `conditional` | `conditional` | `conditional` |
| `P8_n1` | `hermeneutical_leap` | `verified` | `verified` |
| `P9_from_D4` | `hermeneutical_leap` | `hermeneutical_leap` | `hermeneutical_leap` |
| `P10_dem` | `hermeneutical_leap` | `verified` | `verified` |
| `P11_dem1` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P11_dem1_supposition` (part) | `indeterminate` | `verified` | `verified` |
| `P11_dem1_directly` | `hermeneutical_leap` | `hermeneutical_leap` | `verified` |
| `P11_dem2` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P11_dem2_external` (part) | `hermeneutical_leap` | `verified` | `verified` |
| `P11_dem3` | `indeterminate` | `indeterminate` | `indeterminate` |
| `P11_dem3_in_itself` (part) | `indeterminate` | `indeterminate` | `verified` |

A **part** checks one case of a demonstration, or what follows from its supposition. It has no `demonstrates` line, and a verified part does not verify the demonstration.

## P7–P11: printed grounds and actual support

The last two columns are for `WithExistence`.

| Claim | Printed grounds | What the steps use | Where it stops |
| - | - | - | - |
| `P7_dem` | P6 C | Both arguments for P6 C. Only the second is verified. | One given thing does not produce the substance. The text needs that nothing external does. |
| `P7_dem_in_general` | P6 C | *NoExternalProducer*, *OwnCause*, D1. P6 C is only cited. | |
| `P8_dem` | P7, D2, P5 | P7 | The division into finite and infinite |
| `P8_dem_finite` | | D2, P5 | |
| `P8_n1` | P7 | P7, *UnlimitedAffirmation* | |
| `P9_from_D4` | D4 | Nothing | D4 compares nothing. A principle that closed the gap would be P9 itself. |
| `P10_dem` | D4, D3 | D3, *AttributeAsEssence* | |
| `P11_dem1` | P7 | D6, P7 | The reductio |
| `P11_dem1_supposition` | | *ConceivableIfNot*, A7 | |
| `P11_dem1_directly` | P7 | D6, P7, *EssenceToNecessity* | |
| `P11_dem2` | P7, P2 | D6, P7 | The two cases, and that nothing at all prevents God's existence |
| `P11_dem2_external` | | P2, *NoPowerToPrevent*. D6 gives that God is a substance. | |
| `P11_dem3` | A1, P7, D6 | D6 | The two cases of A1, and so that anything necessarily exists |
| `P11_dem3_in_itself` | | D6, P7, *EssenceToNecessity*, *GreaterPower* | |

P7 is applied as `P7_dem_in_general` throughout. Four things follow for a reader:

- **From the corollary to existence.** The corollary to P6 stops short of P7. *NoExternalProducer* states its general form as a principle, so P7 no longer depends on the check of the corollary. A reading that rejects the grounds of `P6_C_dem2` has to drop this principle too.
- **Three senses of existence.** An essence that involves existence, actual existence and necessary existence are separate predicates. *EssenceToNecessity* leads from the first to the third. *ConceivableIfNot* with A7 leads from not existing to an essence that does not involve existence, and the checker does not contrapose it. Without *EssenceToNecessity*, P7 still holds and no step reaches necessary existence.
- **No proof of P11 relies on another.** They share P7, but support for one never completes another. All three as printed stop at a method the checker lacks. The first uses reductio, which would give that God exists, not that he necessarily does. The third has a premise from experience, that something exists.
- **Nothing here says that there is a God.** Each formula is about a given thing that is God by D6. It says that such a thing necessarily exists.

The second note to P8 and the notes to P10 and P11 are not reconstructed.

## P12–P15: outcomes

These entry modules import the whole sequence, P1–P15. `WithUnity` adds every principle of `Readings.UnityBridges` to the selection of `WithExistence`. `UnityWithoutNecessity` leaves out *EssenceToNecessity*. P1–P11 have the results given above for `WithExistence` and `WithoutNecessity`.

| Claim | `UnityWithoutNecessity` | `WithUnity` |
| - | - | - |
| `P12_dem` | `indeterminate` | `indeterminate` |
| `P12_dem_substance` (part) | `conditional` | `conditional` |
| `P12_dem_not_substance` (part) | `verified` | `verified` |
| `P13_dem` | `indeterminate` | `indeterminate` |
| `P13_dem_same_nature` (part) | `conditional` | `conditional` |
| `P13_dem_lost_nature` (part) | `conditional` | `verified` |
| `P14_dem_granted` (part) | `conditional` | `conditional` |
| `P14_dem_conceived` (part) | `conditional` | `conditional` |
| `P14_dem` | `indeterminate` | `indeterminate` |
| `P15_dem_substance_being`, `P15_dem_substance_conception` (parts) | `conditional` | `conditional` |
| `P15_dem_mode_being`, `P15_dem_mode_conception` (parts) | `conditional` | `conditional` |
| `P15_dem_mode_in_god`, `P15_dem_mode_through_god` (parts) | `verified` | `verified` |
| `P15_dem_in`, `P15_dem_conceived`, `P15_dem_without` (parts) | `indeterminate` | `indeterminate` |
| `P15_dem` | `indeterminate` | `indeterminate` |

## P12–P15: printed grounds and actual support

The text cites its grounds for a demonstration as a whole:

| Claim | Printed grounds | Where it stops |
| - | - | - |
| `P12_dem` | P8, P6, P5, P2, D4, P10, P7 | The division into parts that are substances and parts that are not |
| `P13_dem` | P5, P7, P11 | The same division, for absolutely infinite substance |
| `P14_dem` | D6, P11, P5, the first part of this proof | It says two things, and a claim has one conclusion |
| `P15_dem` | P14, D3, D5, A1 | It says three things |

The parts are where the steps are. These are the grounds that each result depends on, under both selections:

| Part | What the result depends on | What is missing |
| - | - | - |
| `P12_dem_substance` | P6, *FormedFromWhole*. Separately: P5, P2, *PartInCommon* | P5 is unresolved, and P6 rests on it |
| `P12_dem_not_substance` | P7, *NoCeasing*, *LostSubstance* | |
| `P13_dem_same_nature` | D6, P5, *SameNatureShares* | P5 |
| `P13_dem_lost_nature` | P11, *NecessaryNoCeasing*, *LostInfinity* | P11, without *EssenceToNecessity* |
| `P14_dem_granted` | D6, P11, P5, *NoAttributeLeft* | P5. Also P11, without *EssenceToNecessity* |
| `P14_dem_conceived` | `P14_dem_granted`, P7, *ConceivedAsExistent* | What `P14_dem_granted` lacks |
| `P15_dem_substance_being`, `P15_dem_substance_conception` | *D3_backwards*, the matching part of P14 | What P14 lacks |
| `P15_dem_mode_being` | D5, `P14_dem_granted`, *NotWithoutGround* | What P14 lacks |
| `P15_dem_mode_conception` | D5, `P14_dem_conceived`, *NotConceivedWithoutGround* | What P14 lacks |
| `P15_dem_mode_in_god`, `P15_dem_mode_through_god` | D5 | |
| `P15_dem_in`, `P15_dem_conceived` | No result. D6 and D3 give that God is in himself and is conceived through himself. | That whatever exists, or can be conceived, is God or a mode of God |
| `P15_dem_without` | Not translated | A way to say what could not be if there were no God |

P7 is applied as `P7_dem_in_general`. P11 is applied as `P11_dem1`, `P11_dem1_directly` and `P11_dem2`, which are alternatives. Only the second is ever verified. The third proof of P11 also needs something that is given as existing, so it is not applied.

Four things follow for a reader:

- **Cases are not discharged.** In P12 and P13 both cases conclude that a given thing is not a part, one supposing that it keeps the nature of the whole and the other that it does not. No step says that one of them must hold, so neither demonstration is complete, even where a case is `verified`.
- **P14 is about whatever is distinct from God.** It never says that a given substance is God. The checker has no laws of equality, so P15 takes a mode *of God* as a hypothesis of its own.
- **Being and conception are separate all the way.** P15 applies one part of P14 for each. *ConceivedAsExistent* is the only link between them.
- **P14 and P15 use neither P12 nor P13.** The text does not cite them there, and coming earlier in the order supports nothing.

The corollaries to P13 and P14 and the notes to P13 and P15 are not reconstructed. The demonstrations of P14 and P15 do not cite them.

## Back from P15

In the report, `cited_grounds` in the declaration of `P15_dem` refers to P14. An actual use is a fact with `via` set to `claim`. There are four, and each names the part of P14 it applies. This is the route from one of them under `WithUnity`:

| Claim | Outcome | Go on to |
| - | - | - |
| `P15_dem_mode_being` | `conditional` | `P14_dem_granted`. D5 and *NotWithoutGround* are in place. |
| `P14_dem_granted` | `conditional` | `P11_dem1_directly` and `P5_dem`. D6 and *NoAttributeLeft* are in place. |
| `P11_dem1_directly` | `verified` | `P7_dem_in_general`, with D6 and *EssenceToNecessity* |
| `P7_dem_in_general` | `verified` | Nothing earlier. It ends in *NoExternalProducer*, *OwnCause* and D1. |
| `P5_dem` | `conditional` | `P4_dem`. *SetAside* and *TotalDifference* are in place. |
| `P4_dem` | `indeterminate` | The route ends here, at the division of all things in A1. |

Under `UnityWithoutNecessity` the outcomes of the first two are the same, but the route through P11 ends as well: `P11_dem1_directly` is a `hermeneutical_leap`, and its last supported step is that God's essence involves existence.

The `rests_on` field of a warrant gives the ends of all its routes at once. For `P15_dem_mode_being` under `WithUnity`, `unresolved` lists `P4_dem`, `P11_dem1` and `P11_dem2`. The last two are the alternatives to `P11_dem1_directly`, and a verified claim lists them too: `P13_dem_lost_nature` is `verified` through `P11_dem1_directly` alone.

To see everything that differs between `WithUnity` and `UnityWithoutNecessity`, save both reports and [compare them](../../docs/modules.md#comparing-two-readings). [`expected.replace-priority.comparison.json`](expected.replace-priority.comparison.json) is a shorter example, which compares P1 under `WithPriority` and `ReplacePriority`.

## Controls

| Entry module | What it shows |
| - | - |
| `NarratedProduction` | A narrative rule with the pattern of *NoCauseNoProduction* supports no claim. The results are those of `WithoutProduction`. |
| `SharedAttribute` | With every principle enabled, two substances that share an attribute are neither equal nor interchangeable. |
| `SensesOfExistence` | With every principle enabled, only the move from an essence involving existence to necessary existence is licensed. The other five moves between the three senses are leaps. |
| `Analogies` | The link between cause and production in P6 is not an inverse, and a part in the sense of P12 is not a part as a plank is. [The review](../../docs/accounts.md#analogies-that-fail) compares both with the ship. |
