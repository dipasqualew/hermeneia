---
id: E18-09
title: Import, edit and run a file in one place
type: issue
epic: E18
priority: 9
requirements: [R2, R4, R5]
depends_on: [E18-08]
---

# E18-09 · Import, edit and run a file in one place

## Goal

Open a file, make an optional edit and see the result without setting up a workspace by hand.

## Tasks

- [x] Reuse successful checks when settings and input files match.
- [x] Open an import directly in the text box and run it with sensible defaults.
- [x] Show readable results by the editor and keep the other E18 workflows available.
- [x] Exercise the import, edit and cache path in Chromium.

## Acceptance criteria

Import [the backward glance](../../../fixtures/backward-glance/program.hn) and run without choosing an entry. Show both moves. Repeat the run and see a cache hit. Edit the input and get a fresh result.

Import either version of `Ethics.I.Propositions.hn` alone and run it without selecting dependencies. Ignore Finder metadata in both example copies and folder uploads.

## Notes

- A single module that matches a bundled filename and module declaration gets its companion files. Typed declarations use their example’s entry. The editor keeps the selected file. The two Ethics readings use separate folders.
- The server reuses a successful run for identical inputs, settings and binary modification time during its lifetime. Lean also uses the CLI’s persistent cache. Setting `HERMENEIA_NO_CACHE` bypasses both.
- Left open: a custom project needs its dependency files imported too. A browser supplies only the files selected.
