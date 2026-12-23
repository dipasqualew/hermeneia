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

- [x] Specify the first-order fragment, typed binders, substitution, witness freshness and inference rules needed by the pair. Define rules independently of the examples.
- [x] Implement the derivability judgement and check supplied evidence against a fixed target, cited grounds and explicitly enabled rules. Keep the calculus separate from Lean’s ambient tactics.
- [x] Check finite countermodel evidence against the same context and goal. Establish the soundness argument connecting the permitted fragment to that evidence.
- [x] Audit proof dependencies against an explicit allowlist and reject unfinished proofs, circular evidence and extra axioms. Keep the independent references outside the checker.

## Acceptance criteria

- A fresh instance with different predicate names checks. A wrong witness, an uncited premise and a disabled rule each fail for the stated reason, even for a Lean-provable conclusion.
- An empty subject extension defeats conversion without import. The same model fails the added existence premise. A bad model cannot establish a leap.
- A placeholder proof or a transitive dependency on a fabricated axiom cannot yield verified.

## Notes

Exercise the checker directly before relying on Rust lowering. Record any changes to the planned fragment in [decision 002](../../decisions/002-lean-derivability.md).

- The checker is in [`lean/Hermeneia/`](../../../lean/Hermeneia): `Classical.lean` has the language, the rules, the meaning and the proof that the rules preserve truth, `Check.lean` checks evidence, and `Audit.lean` decides whether a compiled obligation establishes its verdict. The obligations written by hand are in `tests/lean/`, and `tests/classical_checker.rs` alters them for the controls.
- [Decision 002](../../decisions/002-lean-derivability.md#the-fragment-as-implemented) records the fragment, the side conditions and the audit.
- Decided: only the five rules that the pair uses. The language already has negation, which countermodels can use, but no rule for it. E14-01 adds the rules that its conversions need.
- Decided: a derivation is a flat list of steps with IDs, and each step states its conclusion. The checker compares that with what the rule yields, so the first mismatch has a location and both formulas. A step can cite only earlier steps, so evidence cannot be circular.
- Decided: a countermodel is judged against the cited grounds alone, and excludes derivations under every selection of the rules.
- Decided: the audit reads the obligation as data and has the kernel check it again. Lean alone accepted a false verdict from a file that sets `debug.skipKernelTC`. A test covers this.
- Left for E13-03 and E13-04: a move whose target is also one of its cited grounds checks, because a ground supports itself. Lowering must never offer the target as a ground.
