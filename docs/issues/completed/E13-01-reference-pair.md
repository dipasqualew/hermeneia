---
id: E13-01
title: "Establish the source and independent Lean pair"
type: issue
epic: E13
priority: 1
requirements: [R3, R5, R7]
depends_on: [E5, E8, E9, E10]
---

# E13-01 · Establish the source and independent Lean pair

## Goal

Give the compiler two independently checkable expectations for a single passage before implementing the new checker.

## Tasks

- [x] Read the repository instructions, [brief](../../../brief.md), [decision 002](../../decisions/002-lean-derivability.md), compiler and tests at the starting HEAD. Run the baseline and document reusable parts and gaps.
- [x] Fetch [Prior Analytics I.2](https://classics.mit.edu/Aristotle/prior.1.i.html). Save the opening conversion passage, translator, edition URL, canonical locator and exact span for each run. Document offset units and verify the quoted slices.
- [x] Locate `AncientFixtures.lean` if supplied. Review its modelling against the edition or reconstruct the pair by hand. Separate source, editorial decisions, expected results and independent reference proofs.
- [x] Pin a reproducible Lean toolchain. Document setup and an offline replay of both references with no unfinished proofs or undeclared axioms.

## Acceptance criteria

- After setup both references check offline. They use the same source, premise, target and classical logic. Only the availability of an explicit existence premise changes.
- One proof uses the witness. A nonempty domain with an empty subject predicate satisfies the universal and falsifies the conclusion in the other run. Explain any discrepancy with the expected pair.

## Notes

The repository search during planning found no tracked `AncientFixtures.lean`. Recheck at implementation time. Reserve the other five cases for E14.

- The source, the modelling and the references are in [`fixtures/aristotle/`](../../../fixtures/aristotle/README.md). The tests are in `tests/aristotle_reference.rs`.
- `AncientFixtures.lean` was not supplied: it is in neither the working tree nor the history. The pair was reconstructed by hand from the edition.
- Both runs came out as expected, one derivation and one countermodel.
- Decided: both references are statements of semantic consequence over nonempty models, differing only in their list of premises. This keeps them independent of the calculus that E13-02 will define.
- Decided: pin Lean 4.37.1 in `lean-toolchain` at the root, for the references and the coming checker. They need only the Lean prelude, so there is no Lake project or Mathlib. `cargo test` now needs Lean, and fails without it instead of skipping (AS-46).
- The offline replay was tried on macOS with network access denied to the process.
- The archive prints no Bekker numbers. They were taken from Wikisource's copy of the same translation.

### Baseline

At 5b6a07a, with rustc 1.100.1, `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` all passed before any edits.

| Part of the compiler | Reuse for E13 | Gap |
| - | - | - |
| Module loading and name resolution (`src/modules/mod.rs`, `resolve.rs`) | Imports, qualified names, arities, unbound variables and located diagnostics | Declarations have no types, and variables range over one untyped domain. |
| Formulas (`Literal`) | Predicate names and arguments | Only a possibly negated predicate applied to variables. There are no quantifiers, connectives or constants, so neither "every B is A" nor "some A is B" can be written. |
| Selection (`enable`) | Import grants nothing, and only the entry module selects | It selects assumptions. There are no logical rules to enable. |
| Checking (`check.rs`) | Explicit steps, joint premises, and `rests_on` for tracing a result to its assumptions | It is one-way matching in Rust, with no binders, witnesses or models. A claim with no warrant is a leap in the scope of its steps, where the Lean path needs *unresolved*. |
| Cycles (`cycles.rs`) | Finds and rejects circular imports, definitions and claims | None known for this pair. |
| Source evidence | `source`, `note` and `cited_grounds` on declarations | They are free text. Only narrations have checked spans. |
