# Several demonstrations of one proposition

A short text written for this fixture, whose propositions are argued for in more than one way. [`docs/modules.md`](../../docs/modules.md#propositions-and-their-demonstrations) explains the convention, and `tests/demonstrations.rs` checks these results.

```sh
target/debug/hermeneia check fixtures/demonstrations/Lamp.hn
```

| Claim | Outcome | Why |
| - | - | - |
| `P1_dem1` | `hermeneutical_leap` | Reaches heat, and goes no further. |
| `P1_dem2` | `indeterminate` | Starts from heat, which nothing in it supports (`missing_premise`). |
| `P2_dem1` | `verified` | Assumes a flame. |
| `P2_dem2` | `conditional` | Relies on `P1_dem1`. |
| `P2_C_by_dem1` | `verified` | Applies `P2_dem1`, so it assumes a flame too. |
| `P2_C_by_dem2` | `conditional` | Applies `P2_dem2`. |
| `P3_dem` | `indeterminate` | Its method is not available (`unsupported_inference`). |
| `P4_dem` | `indeterminate` | Its statement is not translated (`opaque_translation`). |

P5 has no demonstration.
