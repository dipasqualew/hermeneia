# Finding and reusing meanings

Small modules that add senses to the [shared vocabulary](../../docs/typed-modules.md#shared-vocabulary) and reuse it, without a change to Rust or Lean. They reconstruct no text, so what they assume is all commitments.

| File | Shows |
| - | - |
| `Household.Property.hn`, `Household.Family.hn` | Two new senses with one name. "Has" is ownership in one and fatherhood in the other. |
| `Household.Terms.hn` | Odysseus, his dog and his son |
| `Household.hn` | An entry that uses both senses by their full names. Its claim is `verified`. |
| `Disputation.Terms.hn` | A sense that is only for the dialectical hermeneutic, and a definition that gives it a plainer name |
| `Smuggled.hn` | An entry that uses the plainer name under the classical hermeneutic, and is refused |

Run these from the repository root.

**Find a sense by what it means.** Both uses of the possessive in the [dog passage](../euthydemus/README.md) come up, each with its uses there and here:

```sh
cargo run -- vocabulary possessive -I library -I fixtures/euthydemus -I fixtures/vocabulary
```

**Reuse it.** The dog's possessives and this household's `Has` are built from the same declarations:

```sh
cargo run -- verify fixtures/vocabulary/Household.hn -I library --text target/household.txt -o target/household.json
```

**Choose between senses.** In `Household.hn`, shorten `Household.Property.Has` to `Has`. The entry is refused with `ambiguous_name`, and the message lists both full names.

**Try to get round a restriction.** This is refused with `restricted_sense`, and names the sense behind the alias. `vocabulary father` shows the same restriction before you use it:

```sh
cargo run -- verify fixtures/vocabulary/Smuggled.hn -I library
```

`cargo test --offline --test vocabulary` checks all of this.
