# Sameness, causation and existence

A review of the distinctions that the reconstruction of [Ethics I, P1–P15](../fixtures/ethics/README.md) makes, for E10 to test against a second corpus. The locators are those of the [source record](../fixtures/ethics/source/README.md#locators).

## What the runs show

Each row has two notions that the text moves between, and the principle that links them. The last two columns give the outcome of one claim under `WithUnity`, and under the same selection without that principle. `tests/e9_acceptance.rs` removes each principle in turn and checks the row.

| Topic | Kept apart | Text | Link | Claim | With | Without |
| - | - | - | - | - | - | - |
| Sameness | Differing in some attribute, sharing none | `I P5 dem` | `TotalDifference` | `P5_dem` | `conditional` | `hermeneutical_leap` |
| Sameness | Sharing no attribute, having nothing in common | `I P2 dem` | `NothingShared` | `P2_dem` | `verified` | `hermeneutical_leap` |
| Sameness | Keeping the nature of a whole, sharing an attribute with it | `I P13 dem` | `SameNatureShares` | `P13_dem_same_nature` | `conditional` | `hermeneutical_leap` |
| Causation | Conceptual dependence, cause | `I P3 dem` | `A4_backwards` | `P3_dem` | `verified` | `hermeneutical_leap` |
| Causation | Cause, production | `I P6 C dem 2` | `NoCauseNoProduction` | `P6_C_dem2` | `verified` | `hermeneutical_leap` |
| Causation | Having no external producer, being one's own cause | `I P7 dem` | `OwnCause` | `P7_dem_in_general` | `verified` | `indeterminate` |
| Causation | Causing, preventing | `I P11 dem 2` | `NoPowerToPrevent` | `P11_dem2_external` | `verified` | `hermeneutical_leap` |
| Existence | An essence that involves existence, necessary existence | `I P11 dem 1` | `EssenceToNecessity` | `P11_dem1_directly` | `verified` | `hermeneutical_leap` |
| Existence | Not existing, being conceivable as non-existing | `I P11 dem 1` | `ConceivableIfNot` | `P11_dem1_supposition` | `verified` | `indeterminate` |
| Existence | Necessary existence, being unable to cease | `I P13 dem` | `NecessaryNoCeasing` | `P13_dem_lost_nature` | `verified` | `indeterminate` |
| Existence | Existing, being conceivable | `I P14 dem` | `ConceivedAsExistent` | `P14_dem_conceived` | `conditional` | `hermeneutical_leap` |

`indeterminate` means that a later step lacked its premise, so the steps stopped earlier.

Two controls test the converse, that nothing links these notions unasked. In `SharedAttribute`, two substances with a common attribute are neither equal nor interchangeable. In `SensesOfExistence`, five of the six moves between essential, actual and necessary existence are leaps.

This is evidence that the argument, as reconstructed, uses each link. It is not evidence that Spinoza kept the notions apart: the vocabulary was written to keep them apart, so a missing link had to show. A reading can identify two of them by enabling the link, and should then say so.

## Unresolved questions

| Text | Question | What depends on it |
| - | - | - |
| `I P4 dem`, `I A1` | How should a division of all things into two kinds be expressed? The checker has no cases. | P5, and every claim that applies it, up to P15 |
| `I P5 dem` | Can two substances share one attribute and differ in another? The text does not exclude it. | P5 |
| `I P3 dem`, `I A4` | Is the dependence of knowledge in A4 the conceptual dependence of D3? | P3 and the second argument for the corollary to P6 |
| `I P7 dem`, `I P8 n2` | Does everything have a cause? P7 needs it, and the text says so only later. | P7, and all that applies it |
| `I P11 dem 1` | The reductio would give that God exists. Why does he exist necessarily? | P11, and through it P13 and P14 |
| `I P14 dem`, `I P15 dem` | If God is the only substance, is every mode a mode of God? That needs substitution of equals. | The first statement of P15 |
| `I P15 dem` | What does it mean that nothing *can* be without God? The language has no "could". | The second statement of P15 |

The first and the last two are limits of the language or the checker. The others are questions of interpretation, and a rival reading could answer them in `.hn`.

## Candidates for E10

E9 moved nothing to `library/`. A candidate should become shared only if a second corpus uses it with the same meaning. The [next section](#what-the-two-works-share) gives the decisions.

| Candidate | Declared in | What a second corpus should test |
| - | - | - |
| `Equal` and `Distinct`, with no law of substitution | `Std.Identity` | Two figures who share a name, role or trait. Repeat the control `SharedAttribute`. |
| `CauseOf(cause, effect)` and `ProducedBy(product, producer)` | `Ethics.I.Definitions` | Whether a story also separates them. Their arguments are in opposite orders, so they also suit a test of inverse relations. |
| `In`, `ConceivedThrough` and `PartOf` | `Ethics.I.Definitions` | Whether any of them is transitive. No reading here assumes it, and P1–P15 as reconstructed do not need it. |
| `Exists` apart from `NecessarilyExists` and `Conceivable` | `Ethics.I.Definitions` | Whether a tradition that speaks of beings who are absent, dead or imagined needs the same division. |
| Principles that state a contrapositive, such as `A4_backwards` and `NoCauseNoProduction` | `Readings.SubstanceBridges` | Whether the pattern recurs. It is a way of writing principles, not a law about any of these relations. |

The predicates for substance, mode, attribute and God belong to this work and are not candidates.

## What the two works share

E10 tested the candidates against the [ship of Theseus](../fixtures/ship/README.md). **`Std.Identity` is the only justified overlap**, and it was shared already. Nothing else has been extracted, so no name, span or saved report has changed. `tests/shared_library.rs` checks this section.

### Uses of `Std.Identity`

`Equal(left, right)` says that two descriptions name one thing, and `Distinct(x, y)` is defined as its denial. Both works take them in that sense, and in both a shared trait is not enough for equality. Locators such as `S6` are those of [the ship passage](../fixtures/ship/passage.txt).

| Declaration | Text | Claim | Entry module | Outcome | Role in the claim |
| - | - | - | - | - | - |
| `Equal` | `I P1` | `P1` | `ethics/WithUnity` | `verified` | Denied of a mode and its substance, when `Distinct` is unfolded. The warrant does not need this step. |
| `Equal` | control | `Same` | `ethics/SharedAttribute` | `hermeneutical_leap` | The target. A shared attribute does not give it. |
| `Equal` | `S6` | `RepairedIsOriginal` | `ship/ServiceAccount` | `verified` | The target. *UnbrokenServiceIsIdentity* gives it. |
| `Equal` | `S9` | `ReassembledIsOriginal` | `ship/MaterialAccount` | `verified` | The target. *TimberInPlaceIsIdentity* gives it. |
| `Equal` | control | `OneNameEqual` | `ship/Stories.Ship.Identity` | `hermeneutical_leap` | The target. A shared name does not give it. |
| `Distinct` | `I P1` | `P1` | `ethics/WithUnity` | `verified` | Part of D5: a mode is in something other than itself. |
| `Distinct` | `I P6 C dem 2` | `P6_C_dem2` | `ethics/WithUnity` | `verified` | A hypothesis that the warrant needs: the external thing is not the substance. |
| `Distinct` | control | `GivenDistinct` | `ship/Stories.Ship.Identity` | `verified` | The hypothesis. It unfolds to the denial of `Equal`. |

The case for `Distinct` is the weaker one. The ship uses it only in controls, because no account of the ship argues that two of them are distinct. It stays because it is an abbreviation: its definition fixes its meaning, and it adds no assumption.

The principles that lead to an identity, or on from one, belong to the readings. `Std.Identity` has none, so an import selects nothing.

### Decisions

| Candidate | Decision | *Ethics* | Ship | Reason |
| - | - | - | - | - |
| `Equal`, `Distinct` | Share, as now | `I P1`, `I P6 C dem 2` | S6, S9, controls | See above. |
| Laws of equality: symmetry, transitivity, substitution | Defer | `P2_dem` uses one direction only. The first statement of P15 would need substitution (`I P15 dem`). | `RepairedIsReassembled` stops for want of them. `SameShipSameVoyage` and `EqualShipsSharePlanks` each cover one predicate. | Both works show where a law is missing, and neither has a checked use of one. A general law of substitution cannot be written, because a principle names its predicates. |
| `PartOf` | Retain in each work | `I P12 dem`, `I P13 dem`: a part into which the whole *would be divided* | S2: a component that *is* in place on the day of landing | Different meanings. See [the first analogy](#analogies-that-fail). |
| `HasPart`, its conversions and `PartOfTransitive` | Retain in the ship | No use. Nothing there chains parts or starts from the whole. | S2: `ShipHasPlank` | One use only. |
| `CauseOf`, `ProducedBy` | Retain in the *Ethics* | `I P3 dem`, `I P6 dem` | None. S9 has a carpenter and planks, but `built_from(ship, planks)` names the material. | One use only. See [the second analogy](#analogies-that-fail). |
| `In`, `ConceivedThrough` | Retain in the *Ethics* | `I P1`, `I P15 dem` | None. `stored_in(things, place)` (S8) is about a place, and no atom is about conception. | One use only. A mode is not in substance as planks are in a shed. |
| `Exists`, `NecessarilyExists`, `Conceivable` | Defer | `I P11 dem 1`, `I P14 dem` | None. Whether the ship Theseus sailed still exists is what the accounts dispute, and no atom says it. | No evidence from a second work. A tradition that speaks of the dead or the absent would be a better test. |
| Contrapositives, such as `A4_backwards` and `NoCauseNoProduction` | Retain in the *Ethics* | `I P3 dem`, `I P6 dem` | None. Every principle of the ship leads from positive premises to a positive conclusion. | A pattern of writing. The language has no schema over predicates that could state it once. |

### Analogies that fail

`Analogies` in the *Ethics* fixtures and the ship's [controls on parts](../fixtures/ship/README.md#parts-and-wholes) check these. Neither imports the other work.

**The plank and the part of substance.** Both works have a `PartOf(part, whole)`, with the same spelling and the same order of arguments. P12 considers parts that would come from dividing the whole ("several substances could be formed out of one substance"). *FormedFromWhole* states what follows: what is not produced from the whole is not a part of it. A ship is the other way round. The planks come first, and the carpenter builds the ship from them (S9). With one shared `PartOf`, a reading that selects *FormedFromWhole* would deny that such a plank is part of its ship, as `PartNotFromWhole` shows. With two predicates, it says nothing about planks.

**The inverse of `PartOf` and the last step of P6.** Both exchange two arguments. Only the first is an inverse:

| Move | Parts of a ship, all principles | Causes and production, with *NoCauseNoProduction* |
| - | - | - |
| From the first relation to the second | `PartToWhole`: verified | `CauseToProduction`: leap |
| From the second to the first | `WholeToPart`: verified | `ProductionToCause`: leap |
| From the denial of the first to the denial of the second | not selected | `NoCauseToNoProduction`: verified |
| From the denial of the second to the denial of the first | not selected | `NoProductionToNoCause`: leap |

`PartOf` and `HasPart` tell one relation from its two ends. `NoCauseNoProduction` links two relations, in one direction and between denials. It is the contrapositive of "what produces a thing is its cause", which leaves room for a cause that produces nothing. A shared schema of inverses would add the move from cause to production, which P6 neither states nor needs.

### No new grounds

One entry can select everything that `WithUnity` selects together with every principle of the ship. All claims of both works then keep their outcomes, facts, warrants and grounds, P6 and P12–P15 included. The two works meet only in `Std.Identity`, and no principle leads from an equality alone to anything else.
