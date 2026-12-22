# Edits to the *Encheiridion* translation

**None.** [`program.hn`](program.hn) is the code block of [`raw_response.txt`](raw_response.txt), character for character. There were no follow-up turns.

| First attempt | Result |
| - | - |
| `compile` under `orpheus` | Exit code `0`, with a `W001` warning for each of the five atoms. |
| `check-translation` | Exit code `0`, no defects. |

The warnings say that `orpheus` has no predicate for this subject. They are not defects in the translation.

## Replay

From the root of the repository, with no imports and no rules disabled:

```sh
d=fixtures/translations/encheiridion
hermeneia compile $d/program.hn --hermeneutic orpheus | diff $d/report.json -
hermeneia check-translation $d/program.hn --passage $d/passage.txt
```

`diff` prints nothing when the output is [`report.json`](report.json), and the five warnings go to stderr. The second command prints the source check, with the status `passed`. `cargo test --test e5_acceptance` reads these lines and runs both.
