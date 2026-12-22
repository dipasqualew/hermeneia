---
id: E9-09
title: "Exercise a chain of hundreds of modules"
type: issue
epic: E9
priority: 9
requirements: [R2, R4]
depends_on: [E9-07, E9-08]
---

# E9-09 · Exercise a chain of hundreds of modules

## Goal

Check that proof tracing and error isolation still work when a result depends on hundreds of earlier files.

## Tasks

- [ ] Generate a deterministic chain of at least 300 local `.hn` modules in a temporary test directory. Each link must apply the preceding claim. Include shared imports, a side branch with alternative support and an independent branch.
- [ ] Run the binary twice per reading. Remove support at the root, compare the downstream results, then introduce a cycle deep in the chain and rerun.
- [ ] Assert the expected module, claim and dependency counts. Check for duplicated subproofs and correct any traversal or reporting failures exposed by the test.

## Acceptance criteria

- The clean run verifies the final claim and can be traced to the first. Shared modules appear once. The test completes on the normal test stack without network access.
- Removing the root's only warrant makes the root a leap. Every later claim that depends solely on that route becomes conditional. The comparison finds the expected affected paths, including those with surviving alternatives.
- The cyclic run identifies the loop and retains the independent branch. Identical runs give byte-identical JSON without temporary paths.

## Notes

The chain measures actual proof depth as well as import depth. E8 already orders imports iteratively. Generate the files during the test so the repository need not carry hundreds of fixtures.
