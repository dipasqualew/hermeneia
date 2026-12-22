# Two versions of one reading

`song` v2 adds a rule to `song` v1. The two files have the same ID, so the version tells their reports apart.

| File | Contents |
| - | - |
| `passage.txt` | The passage. |
| `program.v1.hn`, `program.v2.hn` | The same narration. Only the header differs: `hermeneutic song 1` or `hermeneutic song 2`. |
| `Stories.Song.hn` | The vocabulary and both rules. |
| `Readings.SongV1.hn` | `song` v1, which enables `memory_needs_song`. |
| `Readings.SongV2.hn` | `song` v2, which also enables `life_in_memory`. |
| `expected.v1.report.json`, `expected.v2.report.json` | The report of each program under the version it names. |

| Move | `song` v1 | `song` v2 |
| - | - | - |
| A1 → A2 | `memory_needs_song` | `memory_needs_song` |
| A2 → A3 | leap | `life_in_memory` |

A program given to the other version stops with `H001` and has no assessments.
