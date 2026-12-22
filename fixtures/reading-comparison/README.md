# Comparing two readings

A small invented example of how a change of reading is followed through a work. `Garden.hn` is the work and `Waterings.hn` has the principles that readings choose from. `RainAndWell.hn` enables `Rain` and `Well`. `WellOnly.hn` drops `Rain` and adds `Shade`. [Modules](../../docs/modules.md#comparing-two-readings) explains the output.

```sh
cargo run -- check fixtures/reading-comparison/RainAndWell.hn -o before.json
cargo run -- check fixtures/reading-comparison/WellOnly.hn -o after.json
cargo run -- compare before.json after.json
```

[`expected.comparison.json`](expected.comparison.json) is the result.

| Claim | Before | After | Difference |
| - | - | - | - |
| `Rooted` | `verified` | `verified` | The warrant by `Rain` is lost. The one by `Well` is unchanged. |
| `Sprouted` | `verified` | `verified` | It applies `Rooted`, so both of its supports changed. |
| `Gap` | `hermeneutical_leap` | `hermeneutical_leap` | None. It has no support under either reading. |
| `Waiting` | `conditional` | `conditional` | One support for `Root(a)` is lost, and it still waits for `Gap`. |
| `Unrelated` | `verified` | `verified` | None. Its result uses neither `Rain` nor `Shade`. |
| `Cites` | `verified` | `verified` | None. It cites `Rooted` without applying it. |

`Shade` is listed under `commitments` but behind no difference, because no result uses it.
