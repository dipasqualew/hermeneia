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
hermeneia compile $d/program.hn --hermeneutic orpheus
hermeneia check-translation $d/program.hn --passage $d/passage.txt
```

The first command prints [`report.json`](report.json). `cargo test --test model_handoff` runs both.
