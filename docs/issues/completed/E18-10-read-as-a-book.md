---
id: E18-10
title: Read a compiled text as a book
type: issue
epic: E18
priority: 10
requirements: [R4, R7]
depends_on: [E18-09]
---

# E18-10 · Read a compiled text as a book

## Goal

Import a file, compile it and read the original text without distraction. Any annotated sentence shows what it rests on and where it leads.

## Tasks

- [x] Open on a library with import, bookmarks and examples. Keep the editor under **Workbench**.
- [x] Set the text as a book, with quiet marks, margin lines between connected sentences and keyboard steps.
- [x] Show notes, counts and details for the page in view and the whole text on the right.
- [x] Open the text before Lean finishes, then fill in the outcomes.
- [x] Find the original text without asking when the modules name it.

## Acceptance criteria

Import `program.hn` and `passage.txt` from [three readings](../../../fixtures/three-readings/program.hn), press **Compile** and read. In the Euthydemus, select “ergo, he is your father”, see its grounds in the text and follow one back. Reload and find the text on the shelf.

## Notes

- `check-sources` runs in the web app use the `passage` that an `edition` declares, or a file of that name beside the module, when no edition file is chosen.
- Without a source text, the book shows the words that the file quotes. Without quotations, it shows the names of the claims.
- Bookmarks stay in the browser's local storage.
- Left open: comparing two readings side by side and writing a reading for plain prose still happen in the workbench.
