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

To find an atom in the passage, use the span after its quotation. It counts the characters of `passage.txt` from 0, locators included. The quotations, read in order, give the whole passage. Later modules cite a sentence by its locator, as in `S6`. `tests/ship.rs` checks all of this, and `tests/ship_readings.rs` checks the readings.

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
