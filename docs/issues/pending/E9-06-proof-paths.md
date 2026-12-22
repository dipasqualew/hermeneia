---
id: E9-06
title: "Trace the grounds of each proof path"
type: issue
epic: E9
priority: 6
requirements: [R2, R4]
depends_on: [E9-02]
---

# E9-06 · Trace the grounds of each proof path

## Goal

From any warrant, follow every required premise back to hypotheses, definitions, selected assumptions or unresolved claims across modules.

## Tasks

- [ ] Audit `facts`, `inputs`, `warrants` and `declaration` in `src/modules/check.rs`. Document how to follow a path in JSON and supply any missing links, including links from a claim application to its earlier demonstration and bindings.
- [ ] Keep the alternatives for each required input grouped. Expose the commitments used on each route and the first unresolved grounds on conditional routes, even when another route verifies the target.
- [ ] Test a joint step with two supports for one premise, an unresolved earlier claim, a shared dependency and an unused enabled assumption.

## Acceptance criteria

- Each link resolves in the correct claim. A reader can recover the declaration, step location, bindings and required inputs, then continue through an earlier result without confusing local fact numbers.
- One verified support for each required premise suffices for a checked application of a verified claim. Removing the only verified support from one group leaves the route conditional if unresolved support remains.
- A verified alternative does not hide a conditional path. Mere imports, citations, unused steps and unused selections are absent from the target's proof dependencies.
- Shared subproofs can be followed by reference without materialising every combination of alternatives.

## Notes

Build on the graph in [E8-02](../completed/E8-02-steps.md). A claim's overall outcome alone cannot explain which of its paths depend on an assumption.
