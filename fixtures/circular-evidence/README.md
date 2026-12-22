# Circular evidence

Small invented examples of evidence that runs in a circle, each beside claims that do not depend on it. `Rumour.Grounds.hn` has the vocabulary and principles. `Rumour.Witness.hn` is the independent branch, which every entry module imports. [Modules](../../docs/modules.md#circular-evidence) explains the report.

| Entry module | Exit code | What it shows |
| - | - | - |
| `Acyclic.hn` | `0` | The control: the independent branch alone. |
| `SelfReference.hn` | `1` | A demonstration that applies itself, beside another of the same proposition that is verified. |
| `MutualClaims.hn` | `1` | Two claims with only each other for support, and two more of which one also has a witness. |
| `CircularDefinitions.hn` | `1` | Two predicates defined by each other, a third built on them, and a principle that names one. |
| `CircularImports.hn` | `1` | `Rumour.East.hn` and `Rumour.West.hn` import each other. Claims that use nothing from the other side survive. |
| `CircularCitations.hn` | `0` | Claims that cite each other and themselves. This is not a cycle of evidence, and it supports nothing. |

```sh
cargo run -- check fixtures/circular-evidence/MutualClaims.hn
```

In every case, the three claims of `Rumour.Witness` have the same facts, warrants and outcomes as in the control. `Listener` is a leap in all of them, because no entry module enables `Hearsay`.
