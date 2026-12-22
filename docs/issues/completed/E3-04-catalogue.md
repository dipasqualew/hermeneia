---
id: E3-04
title: "List available readings"
type: issue
epic: E3
priority: 4
requirements: [R1]
depends_on: [E3-01]
---

# E3-04 · List available readings

## Goal

Let a reader find a reading and copy the right ID or file path into a command without opening every module.

## Tasks

- [x] Add `hermeneia hermeneutics list` to the CLI and help. Get the embedded entries from the registry and the versions and descriptions from the readings.
- [x] With `-I DIR`, also discover reading entries among that directory's `.hn` files. Reuse the module loader and validation. Distinguish narrations and supporting modules from faulty reading entries.
- [x] Print each reading's ID, version, description when present and selectable name or path in a stable order. Document discovery, collisions and failures in [Modules](../../modules.md).

## Acceptance criteria

- From outside the repository, the default list includes `orpheus` v1. Adding `-I fixtures/icarus` from the repository root adds `icarus` and `excess`. Neither the story module nor `program.hn` appears as a reading.
- Adding a valid reading file with an arbitrary filename makes it discoverable without rebuilding. Two versions of an ID and two files with the same ID and version remain separately selectable. A file cannot override the embedded alias.
- A broken reading is identified with its diagnostic and excluded from usable entries. Valid siblings remain visible. An unreadable directory gives exit `2`.

## Notes

AS-27 keeps discovery local and explicit. The catalogue gives the selector accepted by `compile --hermeneutic`. For a file selected by path, `-I` on `compile` still means the fallback import directory.

- Decided: a module is a reading entry when it has a `reading` line, even a faulty one. No valid narration line starts with that word. A file without a module header counts only if it has a whole `reading ID VERSION` line.
- Decided: a faulty reading gives exit `1`, as in `compile` (AS-20). An unreadable `.hn` file gives `2`, because it may be a reading. The valid entries are printed in both cases.
- Decided: imports of a listed reading come from its own directory only, because `list` takes one directory.
- Line breaks in a note are printed as spaces, so that a note cannot pass for another entry.
- The tests are in `tests/catalogue.rs`. They compile with the printed selectors to check that each gives the reading it was listed with.
