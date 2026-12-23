# 002 · Check derivability in one declared classical fragment

Planning decision for [E13](../issues/pending/E13-existential-import.md) and [E14](../issues/pending/E14-ancient-corpus.md). Implementation is pending. [Decision 001](001-reconstructions.md) still describes the Rust reconstruction checker.

## Why change the checker?

Narration currently matches adjacent expressions. The Rust checker follows explicit applications and unfolds definitions. Its negative literals, signatures and supplied proof paths cannot by themselves express quantified conversion or certify a countermodel. Reuse module resolution, source locations, cycle diagnostics and dependency reporting where they fit. Preserve the current commands and examples during the transition.

## What Lean should check

Represent the object logic explicitly in Lean. The judgement is “this evidence derives this proposition from these grounds under these enabled rules”. A Lean proof of the translated conclusion alone would let the prover bypass the selected calculus.

Start with typed subjects, bound variables, unary and binary predicates, conjunction, implication, negation, universal and existential quantification. Use ordinary nonempty domains and allow empty predicate extensions. For the first pair, `∀ x, S(x) → P(x)` gives no witness for `∃ x, P(x) ∧ S(x)`. Add `∃ x, S(x)` as an editorial premise in one run. Do not encode existence into the type of S. Record the exact rules and side conditions used by the corpus before widening this fragment.

- **Hermeneia authors** select the classical hermeneutic and declare vocabulary, source mappings, claims, cited grounds and proposed steps in `.hn`. Only the program can enable rules. Library definitions must respect sense permissions through their dependencies.
- **Rust** resolves and type-checks declarations, checks scope and cycles, and lowers a fixed statement, allowed context and supplied evidence for each move. Keep a map from each generated obligation and application to the move ID, `.hn` location, premise IDs and source spans. Treat translator input as data. Keep trusted library code and generated data separate.
- **Lean** checks a derivation with explicit rule membership, premise references, substitutions, binder scope and witness freshness. A certificate must establish the exact requested judgement. Imported names grant no rules. Reject unfinished proofs and dependencies outside a documented foundation allowlist. Never grant the target as a premise. Pin the toolchain and test the trust boundary in E13.

This separation also permits a future calculus to describe an ad hominem step without asserting its truth preservation. Only the classical calculus is in scope here.

## Negative evidence and failure isolation

For this fragment, justify the connection between permitted rules and classical semantics. A supplied finite countermodel must satisfy the exact premises and falsify the target. Check that evidence in Lean and establish why the rules preserve truth, so the model excludes a derivation. A failed tactic or a missing witness alone cannot do so. Reference proofs are independent tests. Generated obligations may consume model data, never an imported reference verdict.

Check independent moves separately. Report a rejected application at the first mismatch. A later move with an unsupported required premise stays unresolved and names that dependency unless an independent checked path suffices. Keep execution errors separate. Retain generated inputs and enough information to replay the judgement without a model service.

## Decisions to test against the editions

Justify the interpretation of existential import, the precise intermediate step in the dog passage and the argument positions of ownership and kinship. Keep alternatives in editorial notes. Four derivations and three countermodels are a baseline to investigate, never a reason to silently change the text or axioms.
