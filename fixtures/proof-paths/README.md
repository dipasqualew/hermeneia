# Proof paths

A small invented example of how the grounds of a result are reported. `Paths.hn` is the entry module, and `Paths.Earlier.hn` has the claims it builds on. [Modules](../../docs/modules.md#following-a-proof-path) follows the route back from `Reuse`.

| Claim | Outcome | What it shows |
| - | - | - |
| `Gap` | `hermeneutical_leap` | An earlier claim with no support |
| `Shared` | `verified` | A verified route beside one that ends at `Gap` |
| `Tall` | `verified` | A verified claim with a conditional route behind it. It cites and applies `Unused`, but its result depends on neither. |
| `Pending` | `conditional` | Its only route ends at `Gap` |
| `Joint` | `verified` | A step with two required premises, and two supports for each |
| `Reuse` | `verified` | The same proof used again with other bindings |

```sh
cargo run -- check fixtures/proof-paths/Paths.hn
```
