---
id: E19-05
title: "Find and reuse a concept from the complete reading"
type: issue
epic: E19
priority: 5
requirements: [R3, R4, R5, R6, R7]
depends_on: [E19-04]
---

# E19-05 · Find and reuse a concept from the complete reading

## Goal

Start with a word from the text, find how it has already been formalised and use it to translate a passage without knowing a module name.

## Tasks

- [x] Use [`vocabulary`](../../typed-modules.md#looking-up-a-sense) over the standard library and the Ethics modules. Add a searchable or browsable index to the reading, with names, meanings, signatures, imports and links to actual uses. Include the terms a reader would look up.
- [x] On the rule map, explain each used rule in plain language and show its `.hn` application from a real proof. Link the steps back to the senses they use.
- [x] Show one worked passage from Part I from prose to typed steps. Find a library sense, import it and trace the resulting rule application into Lean. Show how to repeat this on another passage.
- [x] Put one command in the README to regenerate the complete work, generated Lean, reports, rule map and index offline after setup. Run it and link the opening page. Record coverage and outstanding moves.

## Acceptance criteria

- Starting with an ordinary word, find a shared declaration and two uses in different sections. Follow one to a checked step and see how to apply its rule. The worked translation resolves and runs using the same declaration without copying it or changing Rust.
- Run the command on the saved modules. Open the page, go from a rule count to a passage, inspect its grounds and open the generated Lean. Confirm [the whole-work acceptance tests](E19-ethics-in-lean.md#acceptance-tests) on that run.

## Notes

Use the existing lookup and report data first. A linked HTML index and a short example suffice if they answer the reader’s questions. This demonstration completes the MVP.

- **The command** is `make ethics`. It writes `target/ethics.html`, the reports beside it, the vocabulary and `target/ethics-lean/`.
- **The index** is on the same page, built from the saved report by [`src/view/index.rs`](../../../src/view/index.rs). It has no search box, because the page has no scripts: use the browser's search. It covers only the modules that the entry imports. `vocabulary` covers a whole directory.
- **The worked passage** is [the corollary to P13](../../../fixtures/ethics-lean/README.md#from-a-word-to-a-checked-step), which was already in the reading. It shares `Std.Parts.Divisible` with P12 and the note to P15.
- **Coverage** on that run: 132 claims, 87 `verified`, 5 `unwarranted_in_scope` and 40 `unresolved`. The quotations all match the edition. P9 is the only open proposition. The page lists every open claim first.
- **Lean files** open from the page if `--obligations` is under its folder. Some browsers download `.lean` files.
