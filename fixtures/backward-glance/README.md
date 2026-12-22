# The backward glance

The first acceptance fixture, taken from the reference example in [`brief.md`](../../brief.md).

| File | Contents |
| - | - |
| `passage.txt` | The three sentences of the passage, exactly as the brief gives them. |
| `program.hn` | A hand-authored narration program with one atom per sentence. Each atom keeps its sentence as a `source` quotation. "Therefore" stays in A3's quotation as evidence. It is not turned into a premise. |
| `expected.report.json` | The report under `orpheus` v1. A1 → A2 is a `narrative_consequence` licensed by `return_condition`, with bindings `x=Orpheus, y=Eurydice`. A2 → A3 is a `hermeneutical_leap`. A1 → A3 is outside the `adjacent_forward` scope, so it is listed as unassessed. |
| `expected.no-return-rule.report.json` | The control experiment: the same program under `orpheus` v1 with `return_condition` switched off, which the report records under `hermeneutic.disabled_rules`. Both moves are leaps. The `atoms` array is identical to the one in `expected.report.json`. |
| `malformed.hn` | The same program with the closing parenthesis of A2 missing. It gives a syntax error at line 4, column 33, and a report with no atoms and no relationships. |

The expected reports are the contract for the compiler. If the implementation disagrees with them, change them deliberately and explain why in the commit message.

Spans use 1-based lines and columns. An atom's span runs from the start of its ID to the end of its `source` line. `end_column` is exclusive: it is one past the last character.
