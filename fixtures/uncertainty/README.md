# Uncertainty and source spans

The [backward glance](../backward-glance/README.md) with a different ending. The narration says where each quotation is and what the translator is unsure of.

| File | Contents |
| - | - |
| `passage.txt` | The passage. The spans in the program count its characters from 0. |
| `program.hn` | The narration, with all three kinds of `uncertain` line. A2 has two. |
| `expected.report.json` | The report under `orpheus` v1. |

A1 → A2 is licensed and A2 → A3 is a leap, exactly as they are without the annotations. `orpheus` does not declare `forgives`, so A3 also gives the warning `W001`. The compiler does not read `passage.txt`. A test checks the spans of this fixture against it.
