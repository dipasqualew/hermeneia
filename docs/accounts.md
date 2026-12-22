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

Nothing here has been moved to `library/`. A candidate should become shared only if a second corpus uses it with the same meaning.

| Candidate | Declared in | What a second corpus should test |
| - | - | - |
| `Equal` and `Distinct`, with no law of substitution | `Std.Identity` | Two figures who share a name, role or trait. Repeat the control `SharedAttribute`. |
| `CauseOf(cause, effect)` and `ProducedBy(product, producer)` | `Ethics.I.Definitions` | Whether a story also separates them. Their arguments are in opposite orders, so they also suit a test of inverse relations. |
| `In`, `ConceivedThrough` and `PartOf` | `Ethics.I.Definitions` | Whether any of them is transitive. No reading here assumes it, and P1–P15 as reconstructed do not need it. |
| `Exists` apart from `NecessarilyExists` and `Conceivable` | `Ethics.I.Definitions` | Whether a tradition that speaks of beings who are absent, dead or imagined needs the same division. |
| Principles that state a contrapositive, such as `A4_backwards` and `NoCauseNoProduction` | `Readings.SubstanceBridges` | Whether the pattern recurs. It is a way of writing principles, not a law about any of these relations. |

The predicates for substance, mode, attribute and God belong to this work and are not candidates.
