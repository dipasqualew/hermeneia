---
id: E19-03
title: "Visualise dependencies and rule use across propositions"
type: issue
epic: E19
priority: 3
requirements: [R1, R4, R5, R7]
depends_on: [E19-02]
---

# E19-03 · Visualise dependencies and rule use across propositions

## Goal

Answer “Which propositions rely on this one?” and “Where does this reading use this rule?” from one offline page.

## Tasks

- [x] Build a linked overview from the saved text and [verification reports](../../typed-modules.md#verifying). Show the work in reading order and draw directed dependencies. Distinguish a printed citation, a ground used in a checked proof and an editorial addition.
- [x] Show a chart of rule applications across the work. Link each rule to the passages, demonstrations and steps that use it. Separate rules merely enabled and attempts that did not check from accepted applications.
- [x] Link through to the existing proof graphs (see `fn graph` in [verdict.rs](../../../src/view/verdict.rs)) and corresponding Lean files and lines. Give open claims a visible place in the overview.

## Acceptance criteria

- From P11, inspect the three demonstrations, visit an earlier ground and find what depends on it. Return to the quoted words and identify the rule and inputs of a particular step.
- Pick a rule used more than once. Its total agrees with the individual applications in accepted derivations, including repeated steps within one proof. An enabled but unused rule contributes zero. Regenerating the page from the same reports needs no model or server.

## Notes

Count each application once by derivation and step ID, even when several later claims depend on it. Label these as rules of the reconstruction. Build for the first fifteen propositions now and use the same view as the text grows.

- **The overview** is `src/view/overview.rs`. It starts every page for a single report from `verify`, not the page that compares two. `view` makes it from the saved JSON alone.
- **Kinds of dependency.** Reports have no field for a printed citation, so the page takes a claim's `from` as the editor's record of it. A ground that only a derivation names has its own colour (AS-71). Definitions are inside the formulas and have no arrows.
- **Lean files** are named with line numbers, not linked: the page stays a single file, and `--obligations` can save them anywhere.
