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

- [ ] Add `hermeneia hermeneutics list` to the CLI and help. Get the embedded entries from the registry and the versions and descriptions from the readings.
- [ ] With `-I DIR`, also discover reading entries among that directory's `.hn` files. Reuse the module loader and validation. Distinguish narrations and supporting modules from faulty reading entries.
- [ ] Print each reading's ID, version, description when present and selectable name or path in a stable order. Document discovery, collisions and failures in [Modules](../../modules.md).

## Acceptance criteria

- From outside the repository, the default list includes `orpheus` v1. Adding `-I fixtures/icarus` from the repository root adds `icarus` and `excess`. Neither the story module nor `program.hn` appears as a reading.
- Adding a valid reading file with an arbitrary filename makes it discoverable without rebuilding. Two versions of an ID and two files with the same ID and version remain separately selectable. A file cannot override the embedded alias.
- A broken reading is identified with its diagnostic and excluded from usable entries. Valid siblings remain visible. An unreadable directory gives exit `2`.

## Notes

AS-27 keeps discovery local and explicit. The catalogue gives the selector accepted by `compile --hermeneutic`. For a file selected by path, `-I` on `compile` still means the fallback import directory.
