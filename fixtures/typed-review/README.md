# Typed review controls

Typed modules with known faults, written for this project. No model produced them. They show what `check-sources` finds and what it leaves to a person. See [Reviewing typed modules](../../docs/translation-review.md#4-reviewing-typed-modules). The vocabulary and the passage are [Aristotle's](../aristotle/README.md).

| Entry | Source check | `verify` |
| - | - | - |
| [`Faulty.hn`](Faulty.hn) | Four faults in [`Faulty.Argument.hn`](Faulty.Argument.hn), below | `some_A_is_B` is `verified`, although its quotation and its premise's are wrong |
| [`Reversed.hn`](Reversed.hn) | Passes | `some_A_is_B` is `verified`. [The review](review.md) finds the reversed premise |

| Declaration in `Faulty.Argument` | Fault | Code |
| - | - | - |
| `every_B_is_A`, first source | The span is one character too far. | `T003` |
| `every_B_is_A`, second source | Nobody supplied the edition. With a path that does not exist, the code is `T007`. | `T006` |
| `some_A_is_B` | The words are Jenkinson's, cited from [the summary](summary.txt). | `T002`, and `T004` because the summary is shorter |
| `some_thing_is_A` | A claim without a quotation. | `T001` |

`expected.<entry>.check.json` has each result. From the root of the repository:

```sh
cargo run -- check-sources fixtures/typed-review/Faulty.hn -I fixtures/aristotle --edition Jenkinson=fixtures/aristotle/passage.txt --edition Summary=fixtures/typed-review/summary.txt
cargo run -- check-sources fixtures/typed-review/Reversed.hn -I fixtures/aristotle --edition Jenkinson=fixtures/aristotle/passage.txt
cargo test --offline --test check_sources
```
