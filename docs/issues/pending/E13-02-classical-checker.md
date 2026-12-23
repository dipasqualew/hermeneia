---
id: E13-02
title: "Check permitted derivations and countermodels in Lean"
type: issue
epic: E13
priority: 2
requirements: [R1, R5, R7]
depends_on: [E13-01]
---

# E13-02 · Check permitted derivations and countermodels in Lean

## Goal

Make the named calculus and the exact premises part of the judgement Lean verifies.

## Tasks

- [ ] Specify the first-order fragment, typed binders, substitution, witness freshness and inference rules needed by the pair. Define rules independently of the examples.
- [ ] Implement the derivability judgement and check supplied evidence against a fixed target, cited grounds and explicitly enabled rules. Keep the calculus separate from Lean’s ambient tactics.
- [ ] Check finite countermodel evidence against the same context and goal. Establish the soundness argument connecting the permitted fragment to that evidence.
- [ ] Audit proof dependencies against an explicit allowlist and reject unfinished proofs, circular evidence and extra axioms. Keep the independent references outside the checker.

## Acceptance criteria

- A fresh instance with different predicate names checks. A wrong witness, an uncited premise and a disabled rule each fail for the stated reason, even for a Lean-provable conclusion.
- An empty subject extension defeats conversion without import. The same model fails the added existence premise. A bad model cannot establish a leap.
- A placeholder proof or a transitive dependency on a fabricated axiom cannot yield verified.

## Notes

Exercise the checker directly before relying on Rust lowering. Record any changes to the planned fragment in [decision 002](../../decisions/002-lean-derivability.md).
