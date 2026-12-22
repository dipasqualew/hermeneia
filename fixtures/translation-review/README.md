# Translation review controls

Programs with known defects, written for this project. No model produced them. They show what `check-translation` finds and what it leaves to a person. See [Reviewing a translation](../../docs/translation-review.md).

| Program | Passage | Source check |
| - | - | - |
| [`bad-quotation.hn`](bad-quotation.hn) | [Job](../job/passage.txt) | `T002` on A2: “has” for “hath”. `T005` on A3: “therefore” is not in the quotation. |
| [`missing-evidence.hn`](missing-evidence.hn) | Job | `T001` on A2. The quotations without spans are accepted. |
| [`invented-reason.hn`](invented-reason.hn) | Job | Passes. [The review](review.md) finds the reason that A3 adds. |
| [`echo.hn`](echo.hn) | [`echo.txt`](echo.txt) | Passes, with repeated text, accents, a gap and an overlap. |
| [`wrong-spans.hn`](wrong-spans.hn) | `echo.txt` | `T003` on A1: the span counts bytes. `T003` on A2: the quotation occurs twice, but not there. `T004` on A3: out of range. |

`expected.<program>.check.json` has each result, and `expected.invented-reason.report.json` is what `compile` prints under `Readings.Parallel`. From the root of the repository:

```sh
cargo run -- check-translation fixtures/translation-review/wrong-spans.hn --passage fixtures/translation-review/echo.txt
cargo test --test check_translation
```
