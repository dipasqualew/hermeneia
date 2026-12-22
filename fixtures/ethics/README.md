# Ethics I, P1–P6

A reconstruction of the argument that one substance cannot produce another. [`source/`](source/README.md) has the text. [`docs/demo/E8.md`](../../docs/demo/E8.md#the-first-move-in-the-ethics) covers P1 and its controls. `tests/ethics_substance.rs` checks the results below.

```sh
target/debug/hermeneia check fixtures/ethics/WithBridges.hn -I library
```

| Module | Contents |
| - | - |
| `Ethics.I.Definitions`, `Ethics.I.Axioms` | The vocabulary, the definitions and the axioms used |
| `Ethics.I.Propositions`, `Ethics.I.Substance` | P1, then P2–P6 and the corollary to P6 |
| `Readings.DependencePriority`, `Readings.SubstanceBridges` | Editorial principles, each with a note on the gap it closes |

## Outcomes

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

## Printed grounds and actual support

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

## Controls

| Entry module | What it shows |
| - | - |
| `NarratedProduction` | A narrative rule with the pattern of *NoCauseNoProduction* supports no claim. The results are those of `WithoutProduction`. |
| `SharedAttribute` | With every principle enabled, two substances that share an attribute are neither equal nor interchangeable. |
