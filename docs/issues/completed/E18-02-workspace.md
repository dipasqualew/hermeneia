---
id: E18-02
title: "Edit local inputs and rerun the checkers"
type: issue
epic: E18
priority: 2
requirements: [R1, R2, R3, R4, R5, R6, R7]
depends_on: [E18-01]
---

# E18-02 · Edit local inputs and rerun the checkers

## Goal

Bring my own text and modules, correct a diagnostic and check the revision without losing the earlier result.

## Tasks

- [x] Let me open or import a passage, editions, programs, readings, modules and libraries into a local workspace. Create, edit, save and export text files. Preserve directory structure for imports and offer editable copies of examples.
- [x] Provide controls for `compile`, `check`, `resolve`, `verify`, `check-translation` and `check-sources`. Support the applicable reading, disabled rules, import directory, passage and repeated edition mappings. Offer the CLI's output formats including Lean obligations.
- [x] Extend the server with validated operations and workspace-relative file choices. Confine reads, imports and writes to authorised locations, including through symlinks. Keep outputs in separate run directories.
- [x] Keep each run's input files, settings, reports and diagnostics together. Link located errors to the corresponding file. Mark older results when inputs change, including imports. Keep an in-flight run tied to its original inputs.

## Acceptance criteria

- Compile a narration, disable a rule and rerun. Both reports can be reopened with the exact settings and files that produced them. A syntax error opens at the faulty line and can be corrected and rerun.
- Run `check` on an Ethics entry with `-I library`. For Plato run `check-sources` with the Jowett text, `resolve` and `verify` separately. Changing only a quotation in the passage produces a source defect and leaves the formal judgement unchanged.
- Download the JSON, text, HTML and generated Lean from a verification. A later run cannot replace them. A path escape, an option disguised as a filename or an attempted write to an original example is refused.

## Notes

Use plain text editing. Keep source fidelity, well-formedness, process status and logical outcomes separate throughout the app.

- The workspace is a plain folder, `workspace/` by default. `files/` holds the editable text. Each folder in `runs/` holds one run's `inputs/`, `outputs/` and `run.json`.
- A run works in its own copy of the chosen files and of the modules they import, so its paths and output match the CLI. A result is marked older when a new run would read different files.
- Opening an example or importing never replaces a file that is there. Links are neither listed nor followed.
- `verify` always writes all four forms. The other commands only have JSON.
- A diagnostic opens the workspace file, or the run's own copy if that file has changed since.
- Left open: renaming and deleting happen in the folder itself, and there is no limit on the number of saved runs. The downloaded HTML links to Lean files that must be downloaded beside it, in `lean/`.
