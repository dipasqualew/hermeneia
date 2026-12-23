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

- [ ] Read the repository instructions, [brief](../../../brief.md), [decision 002](../../decisions/002-lean-derivability.md), compiler and tests at the starting HEAD. Run the baseline and document reusable parts and gaps.
- [ ] Fetch [Prior Analytics I.2](https://classics.mit.edu/Aristotle/prior.1.i.html). Save the opening conversion passage, translator, edition URL, canonical locator and exact span for each run. Document offset units and verify the quoted slices.
- [ ] Locate `AncientFixtures.lean` if supplied. Review its modelling against the edition or reconstruct the pair by hand. Separate source, editorial decisions, expected results and independent reference proofs.
- [ ] Pin a reproducible Lean toolchain. Document setup and an offline replay of both references with no unfinished proofs or undeclared axioms.

## Acceptance criteria

- After setup both references check offline. They use the same source, premise, target and classical logic. Only the availability of an explicit existence premise changes.
- One proof uses the witness. A nonempty domain with an empty subject predicate satisfies the universal and falsifies the conclusion in the other run. Explain any discrepancy with the expected pair.

## Notes

The repository search during planning found no tracked `AncientFixtures.lean`. Recheck at implementation time. Reserve the other five cases for E14.
