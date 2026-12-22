# 001 · Check explicit reconstructions in a selected reading

Accepted for E8, 22 December 2026. The redesign supersedes the original permission to keep readings in Rust. The original narration and its controls remain acceptance tests.

## Baseline

Clean main at a433131, five commits after 5e8383c. These added markers, assigned IDs, wrappers, the three-reading plan and simultaneous warrants. With rustc 1.100.1, `cargo build`, `cargo test` (58 unit and 39 integration tests), `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` all passed before edits.

## Decision

Rust loads local modules, resolves names and citations, checks signatures, scopes, cycles and each supplied step, and emits a deterministic evidence graph. A narration still selects forward neighbours. A reconstruction selects explicit sequents and steps, including non-local references. Neither scope implies an assessment of every possible argument.

An author can supply a new system entirely as modules. Import makes a name available. Only the entry module selects active principles. The standard library supplies ordinary definitions. Works supply source evidence and proposed formalisations. A reading can add commitments without editing the work.

* A primitive ends expansion at a signature. Even an equality predicate grants no substitution. Variables range over one domain. A negative literal is distinct from its positive counterpart.
* A definition permits explicit forward expansion and projection of conjuncts. The report links each result to its definition and input.
* An enabled assumption (axiom schema) licenses its declared implication. Narrative rules carry an explicit kind and license relationships only. They cannot prove formal claims.
* Each claim starts with just its local hypotheses. A step may apply a selected principle or instantiate an earlier claim. All ordered premises must agree on one binding. Only an exact target with a checked path is verified relative to that reading. A path through an unresolved claim is conditional. Keep alternatives independently traceable through their inputs.

Quotations and cited grounds record what the text says. They grant no steps. An unsupported target after all supplied steps is a leap **within this scope**. Opaque translations, unsupported methods, invalid inputs and any future search limit require separate diagnostics. There is no search budget in this fragment. No outcome settles textual fidelity or logical impossibility.

## Consequence for Ethics I

In [Part I](https://en.wikisource.org/wiki/Ethics_%28Spinoza%29/Part_1), P1 cites Definitions III and V. Expanding ModeOf(m,s) gives Substance(s) and DependsOn(m,s). Neither expansion supplies PriorByNature(s,m). With the additional Priority principle, matching DependsOn(a,b) binds a to m and b to s, producing PriorByNature(s,m). The reverse target still lacks support. This compares two reconstructions and leaves the author's argument open to other readings.
