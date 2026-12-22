# The ship of Theseus

A short retelling written for this project. It is not a translation or a quotation of Plutarch or anyone else. Two later ships each have some claim to be the one Theseus sailed, and the passage does not choose.

| File | Contents |
| - | - |
| `passage.txt` | The passage, one sentence to a line. Each line starts with its locator, `[S1]` to `[S11]`. |
| `program.hn` | A hand-authored narration, A1 to A15. It has no header, so any reading can be used. |
| `Stories.Ship.hn` | The vocabulary. It has no rules and no principles. |
| `intended.md` | What each account should support, written before the readings. |
| `Readings.Service.hn` | `service` v1: the ship is the one that goes on doing the work. Two of its rules explain one move. |
| `Readings.Material.hn` | `material` v1: the ship is its timber in its arrangement. |
| `ImportsOnly.hn` | `imports_only` v1, a control. It imports both accounts and enables nothing. |
| `expected.*.report.json` | The report under each of the three. |
| `observed.md` | The results beside the predictions, and what the readings cannot express. |
| `Stories.Ship.Identity.hn` | Controls for `check`: what a shared name, an equality and a distinction each support. It enables nothing. |
| `WithSubstitution.hn` | The same controls with one principle of substitution selected. |
| `Stories.Ship.Parts.hn` | Controls for `check`: which uses of parthood need a principle of their own. |
| `Readings.Parthood.hn` | The three principles: a conversion in each direction, and transitivity. It enables nothing. |
| `PartsImportsOnly.hn`, `WithHasPart.hn`, `WithPartOf.hn`, `WithTransitivity.hn`, `WithTransitivityAndHasPart.hn`, `WithAllParthood.hn` | The same controls under [six selections](#parts-and-wholes) of those principles. |

To find an atom in the passage, use the span after its quotation. It counts the characters of `passage.txt` from 0, locators included. The quotations, read in order, give the whole passage. Later modules cite a sentence by its locator, as in `S6`. `tests/ship.rs` checks all of this, `tests/ship_readings.rs` checks the readings, and `tests/ship_identity.rs` and `tests/ship_parthood.rs` check the controls below.

## Who and what

| Constant | Stands for | First in |
| - | - | - |
| `Original` | The ship Theseus sailed home in | S1 |
| `Repaired` | The ship in the harbour once every plank is new. It is the one that **stayed in service**. | S4 |
| `Reassembled` | The ship the carpenter built from the **old planks**, which had been in the shed | S9 |
| `BowPlank`, `Hull` | A part and an intermediate whole of `Original` on the day of landing | S2 |
| `OldPlanks`, `NewPlanks` | All the planks taken out, and all those put in | S3 |

## Editorial choices

The old puzzle has a ship repaired plank by plank, and a later addition has a second ship made from the discarded timber. These details are ours:

- the name *Dolphin*, and that all three descriptions share it;
- the entry in the harbour roll, which gives the name a second explanation;
- that the voyage to Delos never missed a season;
- the shed, the carpenter, and that each plank went back to its own position;
- the single day on which the plank, the hull and the ship are related (S2).

## Ambiguities

The program marks these with `uncertain` where they belong to one atom.

- **Three constants for perhaps two ships.** A single constant for `Original` and `Repaired` would decide for the service account before any reading was chosen. Different constants decide nothing either: they do not say that the ships are distinct.
- **"Carried on" (S6)** can suggest that it was the same ship all along. `continues_service` says only that the work went on without a break.
- **The planks as a group.** S3 says "every old plank", so the bow plank is among them. No atom says so, and a claim that needs it must add it as a hypothesis.
- **"Over the years" (S3)** is in the quotation but not in the expression. The narration does not say that the repair was gradual.
- **The question (S11)** asserts nothing, so it is `opaque`. It also assumes that one of the two is the ship, which neither account has to accept.

## Names, identity and substitution

```sh
cargo run --quiet -- check fixtures/ship/Stories.Ship.Identity.hn -I library
cargo run --quiet -- check fixtures/ship/WithSubstitution.hn -I library
```

`Equal` and `Distinct` come from [`Std.Identity`](../../library/Std.Identity.hn), which has no laws of equality. The first three claims cite the passage. The others are hypothetical tests. None of them says which ship is the original.

| Claim | Nothing enabled | `WithSubstitution` | What it shows |
| - | - | - | - |
| `SharedNameEqual` | leap | leap | The ship in the harbour has the name (S7), and that does not make it the one Theseus sailed. |
| `SharedNameDistinct` | leap | leap | The shared name does not make them different either. |
| `SharedNamePlanks` | leap | leap | Its new planks (S4) are not carried over to the ship Theseus sailed. |
| `OneNameEqual` | leap | leap | Two bearers of one name need not be one ship. |
| `OneNamePlanks` | leap | leap | Nor do they share their planks. |
| `TwoVariablesEqual` | leap | leap | Two variables do not say that there is one ship. |
| `TwoVariablesDistinct` | leap | leap | They do not say that there are two. |
| `GivenEqualPlanks` | leap | verified | Even a supplied equality transfers nothing until the entry selects a principle for it. |
| `GivenDistinct` | verified | verified | `Distinct` unfolds to `not Equal` by its definition alone. |
| `ImportedDistinct` | indeterminate | indeterminate | Importing `Distinct` supplies no fact, so there is nothing to unfold (`missing_premise`). |

`OneNameEqual` and `OneNamePlanks` have the same form as `Same` and `Exchanged` in the *Ethics* control [`SharedAttribute`](../ethics/SharedAttribute.hn), with a name in place of an attribute. All four are leaps.

`EqualShipsSharePlanks` in `WithSubstitution` is there for contrast. It covers one predicate in one direction, and neither account of the ship uses it.

## Parts and wholes

```sh
cargo run --quiet -- check fixtures/ship/PartsImportsOnly.hn -I library
cargo run --quiet -- check fixtures/ship/WithTransitivityAndHasPart.hn -I library
```

On the day Theseus lands, the bow plank is part of the hull and the hull is part of the ship (S2). May a reader say that the hull *has* the plank, or that the plank is part of the *ship*? Each answer needs a principle that the entry selects from `Readings.Parthood`:

| Principle | From | To |
| - | - | - |
| `PartOfToHasPart` | `PartOf(part, whole)` | `HasPart(whole, part)` |
| `HasPartToPartOf` | `HasPart(whole, part)` | `PartOf(part, whole)` |
| `PartOfTransitive` | `PartOf(part, middle)` and `PartOf(middle, whole)` | `PartOf(part, whole)` |

The outcomes of these claims depend on the selection. The columns are the entries: `PartsImportsOnly` (none), `WithHasPart` (the first principle), `WithPartOf` (the second), `WithTransitivity` (the third), `WithTransitivityAndHasPart` (the first and third) and `WithAllParthood`.

| Claim | None | HasPart | PartOf | Transitivity | Transitivity and HasPart | All |
| - | - | - | - | - | - | - |
| `PartToWhole` | leap | verified | leap | leap | verified | verified |
| `WholeToPart` | leap | leap | verified | leap | leap | verified |
| `PlankOfShip` | leap | leap | leap | verified | verified | verified |
| `ShipHasPlank` | indeterminate | indeterminate | indeterminate | leap | verified | verified |
| `SymmetryByReturn` | indeterminate | leap | indeterminate | indeterminate | leap | leap |
| `HasPartChainConverted` | indeterminate | indeterminate | indeterminate | indeterminate | indeterminate | verified |

A claim with several steps is `indeterminate` when a later step has lost its input, and the `missing_premise` diagnostic names it. It is a leap when every step had its inputs and none reached the target. So `ShipHasPlank` fails in two ways. Without transitivity, its second step lacks `PartOf(p, s)`. With transitivity alone, that premise is there and nothing converts it.

These are leaps under all six:

| Claim | What it shows |
| - | - |
| `Symmetry` | A part does not have its whole as a part. `SymmetryByReturn` converts there and back, and only reaches its hypothesis again. |
| `SameOrder` | Conversion exchanges the arguments. It does not only rename the predicate. |
| `PremisesExchanged` | The premises of a step are matched in the order written. |
| `MiddleMismatch` | A chain needs the same middle term in both premises. |
| `NarratedChain` | `part_at_landing`, the predicate of the narration, is not `PartOf`. |
| `HasPartChain` | Transitivity of `PartOf` says nothing about `HasPart`. `HasPartChainConverted` gets there with all three principles. |

All of this concerns one stage of the story. Nothing here says what is part of the ship after the repairs.
