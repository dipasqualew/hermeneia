# Edits to the backward-glance translation

**None.** [`program.hn`](program.hn) and the three `LoveDestroys` modules are the code blocks of [`raw_response.txt`](raw_response.txt), character for character. There were no follow-up turns.

| First attempt | Result |
| - | - |
| `compile` under `orpheus` | Exit code `0`, no warnings. |
| `check-translation` | Exit code `0`, no defects. |
| `check` on `LoveDestroys.Argument.hn` and `LoveDestroys.WithProposal.hn` | Exit code `0` with `-I library`. |

The model gave the `check` commands without `-I library`. Run that way, they stop with `missing_import`, because `Stories.BackwardGlance` is in `library/`. The packet does not mention the option, so this is a gap in the packet, not a mistake in the modules.

## Compared with the reference

| Program | Difference in the report |
| - | - |
| [E1](../../backward-glance/README.md) | A3 has `markers: ["Therefore"]`. The atoms are on other lines, because of the header and the marker. |
| [Marker fixture](../../inference-marker/README.md) | Line numbers only. |

The expressions, quotations and classifications are the same in all three. `return_condition` licenses A1 → A2, and A2 → A3 is a leap. The packet has this passage as its first worked example, so the agreement tests the handoff, not the model's ability to translate.

## Replay

From the root of the repository, with no rules disabled:

```sh
d=fixtures/translations/backward-glance
hermeneia compile $d/program.hn --hermeneutic orpheus | diff $d/report.json -
hermeneia check-translation $d/program.hn --passage $d/passage.txt
hermeneia check $d/LoveDestroys.Argument.hn -I library | diff $d/expected.Argument.check.json -
hermeneia check $d/LoveDestroys.WithProposal.hn -I library | diff $d/expected.WithProposal.check.json -
```

`diff` prints nothing when the output is the saved report. The second command prints the source check, with the status `passed`. `cargo test --test e5_acceptance` reads these lines and runs all four.
