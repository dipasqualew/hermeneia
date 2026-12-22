# Opaque text

The [backward glance](../backward-glance/README.md) with one more sentence, an image that the translator kept as `opaque`.

| File | Contents |
| - | - |
| `passage.txt` | The passage, with "The dark closed like water." between the glance and the loss. |
| `program.hn` | The narration. A2 is `opaque("the dark closed like water")`. |
| `expected.report.json` | The report under `orpheus` v1. |

| Move | Outcome | Why |
| - | - | - |
| A1 → A2, A2 → A3 | `indeterminate` | A2 is opaque, so no rule is tried. |
| A3 → A4 | `hermeneutical_leap` | Both atoms are formalised, and no rule matches. |
| A1 → A3, A1 → A4, A2 → A4 | `unassessed` | They are outside the scope. `return_condition` would match A1 → A3, but it is not tried across the opaque atom. |
