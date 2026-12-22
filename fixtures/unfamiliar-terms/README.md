# Terms outside the vocabulary

A narration that uses two expressions `orpheus` does not recognise.

| File | Contents |
| - | - |
| `passage.txt`, `program.hn` | The passage and its narration. |
| `expected.report.json` | The report under `orpheus` v1. |

| Atom | Warning | Why |
| - | - | - |
| A2 `weeps(Orpheus)` | `W001` | `orpheus` does not declare `weeps`. |
| A3 `loses_again(Orpheus)` | `W002` | `loses_again` takes two arguments. |

The program still compiles, with exit code `0`. All three atoms are kept, and both moves are leaps.
