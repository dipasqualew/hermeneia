---
id: E15-01
title: "Generate a packet for typed reconstructions"
type: issue
epic: E15
priority: 1
requirements: [R3, R5, R6]
depends_on: [E5-06, E14-05, E11-06]
---

# E15-01 · Generate a packet for typed reconstructions

## Goal

Give a model enough information to propose an editable [typed reconstruction](../../typed-modules.md) without writing Lean.

## Tasks

- [x] Add an explicit typed option to the packet workflow. Include the selected calculus, enabled rules and side conditions, available senses and import instructions.
- [x] Ask for source spans and locators, notes on ambiguous readings, cited grounds, separately selectable commitments and optional derivations or finite countermodels. Show how to leave a claim open.
- [x] Include a small worked example and a reply format for named files. Test packet contents against the actual resolver and checker.

## Acceptance criteria

- The example resolves and its supplied evidence checks offline. The packet excludes disabled rules from the permitted list and explains that importing a name grants no premise.
- The packet contains no local paths or expected answers for trial passages. Existing narration packets and E5 replay still work.

## Notes

Use the existing copy-and-paste handoff. The writer chooses the hermeneutic before translation.

- `hermeneia packet --typed --hermeneutic classical [-I LIBRARY] [--disable-rule NAME]...` prints it ([AS-61](../../assumptions.md)). Without `--typed`, `packet` is unchanged.
- **Rules.** The calculus in `src/modules/typed/mod.rs` now says in words what each rule licenses, with its side conditions. The table in the packet comes from there, and the forms are those that the resolver asks for.
- **Disabled rules** are not mentioned at all. The derivation in the worked example is left out if its two rules are not both enabled, and `suppose` is taught only with a rule that can drop a supposition.
- **Senses** come from the vocabulary lookup, one directory only, because `verify` takes one `-I`. Senses that are restricted to another hermeneutic are left out. A faulty module stops the packet, since a list with gaps would look complete.
- **The example** is about a lamp on a quay. It has a countermodel without the added premise, a derivation with it, and a claim left open. Its logic differs from the Epictetus passage of E15-03, which the packet does not have.
- **For E15-02:** the grammar requires a span on every quotation, and a model often counts badly. The packet asks it to say when spans need checking.
- **For E16:** notes on senses are printed as they are. Check a library's notes for anticipated results before a trial.
- Tests are in `tests/typed_packet.rs`. They run the example through `resolve` and `verify` under three selections, and use every listed form and sense. No model has been given the packet yet. That is E15-03.
