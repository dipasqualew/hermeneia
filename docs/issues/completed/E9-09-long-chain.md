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

- [x] Generate a deterministic chain of at least 300 local `.hn` modules in a temporary test directory. Each link must apply the preceding claim. Include shared imports, a side branch with alternative support and an independent branch.
- [x] Run the binary twice per reading. Remove support at the root, compare the downstream results, then introduce a cycle deep in the chain and rerun.
- [x] Assert the expected module, claim and dependency counts. Check for duplicated subproofs and correct any traversal or reporting failures exposed by the test.

## Acceptance criteria

- The clean run verifies the final claim and can be traced to the first. Shared modules appear once. The test completes on the normal test stack without network access.
- Removing the root's only warrant makes the root a leap. Every later claim that depends solely on that route becomes conditional. The comparison finds the expected affected paths, including those with surviving alternatives.
- The cyclic run identifies the loop and retains the independent branch. Identical runs give byte-identical JSON without temporary paths.

## Notes

The chain measures actual proof depth as well as import depth. E8 already orders imports iteratively. Generate the files during the test so the repository need not carry hundreds of fixtures.

- The test is `tests/long_chain.rs`. It generates 306 modules with 304 claims: 300 links, a side branch, an independent branch, the shared vocabulary and an entry for the reading. It writes them under Cargo's temporary test directory and takes about a second.
- Decided: each link after the second applies the two links before it, not only the last one. Every link is then shared and the number of routes grows exponentially, so a copied subproof would show at once. All routes still end at the root.
- Decided: the root uses `apply *`. Naming a principle that is not enabled gives `inactive_assumption`, which is `indeterminate` and not a leap.
- In the cyclic work, link 150 also applies link 200. The claims are in different modules, so there is a `circular_import` beside the `circular_justification`. Links 150 and 151 stay verified, because they still reach links before the cycle. Links 152 to 200 are `indeterminate`, and those after them are `conditional`.
- The test exposed no failures, so `src/` is unchanged. As a one-off check, the same tests also passed with 5,000 links and a 512 KB stack.
