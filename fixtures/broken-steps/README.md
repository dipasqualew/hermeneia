# Tracing a broken step

A small argument in three files, with one mistake in it. It reconstructs no text, so what it assumes is all commitments.

`Voyage.Departure.hn` wants to show that Odysseus is away, because whoever sails is away. Its last step uses the wrong thing: that he has a ship, where the rule needs that he sails.

| Claim | File | Outcome | Why |
| - | - | - | - |
| `away` | `Voyage.Departure.hn` | `rejected_step` | The mistake |
| `equipped` | `Voyage.Departure.hn` | `verified` | It comes after the mistake but does not need it. |
| `missed` | `Voyage.Absence.hn` | `unresolved` | It needs `away`. |
| `sought` | `Voyage.hn` | `unresolved` | It needs `missed`. The report says that the trouble starts at `away`. |
| `sung` | `Voyage.hn` | `verified` | One route needs `sought` and waits. The other does not. |
| `all_are_sought` | `Voyage.hn` | `unwarranted_in_scope` | The countermodel holds even if `sought` is granted. The report says that `sought` is not verified. |

Run it from the repository root:

```sh
cargo run -- verify fixtures/broken-steps/Voyage.hn --text target/voyage.txt -o target/voyage.json
```

To repair it, replace the `ship` step of `by_ship` with `step sails: Sails(odysseus) by ground he_sails`, and `ship` in the last step with `sails`. Then `away`, `missed` and `sought` are all verified, and the leap stays.

`cargo test --offline --test broken_steps` checks this. It also makes other mistakes in copies of these files, and a Lean that fails on one proof only.
