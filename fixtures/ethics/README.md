# Ethics I, P1–P11

A reconstruction of two arguments: that one substance cannot produce another (P1–P6), and that God necessarily exists (P7–P11). [`source/`](source/README.md) has the text. [`docs/demo/E8.md`](../../docs/demo/E8.md#the-first-move-in-the-ethics) covers P1 and its controls. `tests/ethics_substance.rs` and `tests/ethics_existence.rs` check the results below.

```sh
target/debug/hermeneia check fixtures/ethics/WithBridges.hn -I library
target/debug/hermeneia check fixtures/ethics/WithExistence.hn -I library
```

| Module | Contents |
| - | - |
| `Ethics.I.Definitions`, `Ethics.I.Axioms` | The vocabulary, the definitions and the axioms used |
| `Ethics.I.Propositions`, `Ethics.I.Substance` | P1, then P2–P6 and the corollary to P6 |
| `Ethics.I.Existence` | P7–P11 |
| `Readings.DependencePriority`, `Readings.SubstanceBridges`, `Readings.ExistenceBridges` | Editorial principles, each with a note on the gap it closes |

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

## Controls

| Entry module | What it shows |
| - | - |
| `NarratedProduction` | A narrative rule with the pattern of *NoCauseNoProduction* supports no claim. The results are those of `WithoutProduction`. |
| `SharedAttribute` | With every principle enabled, two substances that share an attribute are neither equal nor interchangeable. |
| `SensesOfExistence` | With every principle enabled, only the move from an essence involving existence to necessary existence is licensed. The other five moves between the three senses are leaps. |
