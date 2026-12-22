# What each reading licensed

These are the results for the moves in [`intended.md`](intended.md), which has not been edited since. The identity claims there are for `check`, and are not tested here. To see one report:

```sh
cargo run --quiet -- compile fixtures/ship/program.hn --hermeneutic fixtures/ship/Readings.Service.hn
```

| Move | `service` v1 | `material` v1 | `imports_only` v1 |
| - | - | - | - |
| A9 → A10 | `name_goes_with_work`, `entry_is_kept` | leap | leap |
| A13 → A14 | leap | `name_goes_with_timber` | leap |
| A14 → A15 | indeterminate | indeterminate | indeterminate |

The other 11 moves are leaps in all three. Atoms, quotations, spans and scope are identical, and pairs that are not neighbours are only listed as unassessed. Every outcome is as predicted, including the three moves that an account wants and cannot have.

## Different conditions

The readings disagree about two moves because their rules have different premises. `service` looks for `continues_service`, and `material` for `restores_positions`. Each finds its premise once, before a different ship gets the name. No choice of names or notes could remove this difference.

## Different explanations of one condition

`name_goes_with_work` and `entry_is_kept` have the same premise and conclusion, so they match the same moves in every narration. Their kinds, names and notes differ. `hermeneutics show` lists them as `rules with the same condition`.

| Disabled with `--disable-rule` | A9 → A10 | Listed by `show` as the same condition |
| - | - | - |
| Neither | `name_goes_with_work`, `entry_is_kept` | Both |
| `entry_is_kept` | `name_goes_with_work` | No group |
| `name_goes_with_work` | `entry_is_kept` | No group |
| Both | One leap | No group |

Losing one explanation leaves the move licensed. That does not make the other a second piece of evidence: both rest on A9 alone.

## Predictions that need joint premises

A narrative rule sees one atom, the one just before. These grounds need several:

| Prediction | Joint ground | What happens today |
| - | - | - |
| The clerks keep the entry, and the name with it (A9 → A10). | A8, the entry, with A9, the unbroken service. | Licensed by A9 alone. The rule would also match in a story with no harbour roll. |
| These planks had positions in the ship they came from (A12 → A13). | A5, where the planks came from, with A12, what was built from them. | A leap. `Original` is in A5 and not in A12, so one premise cannot supply it. |
| The reassembled ship is made of the original's timber, and is the original. | A5 and A12 for the timber, and A13 too for the identity. | Not a move. It is for `check`. |

The first is the reason to keep the two explanations apart. With the entry as a premise of its own they would have different conditions. E10-05 states these grounds as claims.

Joint premises would not help the other two wanted moves, A5 → A6 and A11 → A12. `NewPlanks` and `Reassembled` are in no earlier atom at all.
