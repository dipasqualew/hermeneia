# Assumptions and flagged decisions

This file records assumptions made while planning and building the MVP. Reversible decisions are listed under **Assumptions**. Decisions that could change the meaning of R1–R4 are listed under **Flagged** and need the product owner to decide.

## Assumptions

| ID | Assumption | Reversible? | Where it applies |
| - | - | - | - |
| AS-1 | **Decided (E1-01, revised).** The compiler is written in Rust (edition 2024, MSRV 1.100) for performance, as one Cargo crate with a library and a `hermeneia` binary. It is tested with `cargo test` and linted with `clippy` (pedantic) and `rustfmt`. An earlier Python scaffold was replaced at the product owner's request. Runtime dependencies are kept small: `serde` and `serde_json` (since E1-06, for the report), and anything else is noted in the issue that adds it. The parser is hand-written, which keeps location diagnostics under our control and avoids a parser-generator dependency. | Yes, while the codebase is small | E1-01 |
| AS-2 | Narration program files use the `.hn` extension. | Yes | E1-02 |
| AS-3 | The hermeneutic is chosen on the command line (`--hermeneutic orpheus`). E2 may add an optional header to the program, which must agree with the flag. | Yes | E1-07, E2 |
| AS-4 | The MVP has a single scope policy, `adjacent_forward`. It is a separate component from rule assessment, and the report names it. Pairs outside the scope are listed as unassessed and are never reported as leaps. | Yes | E1-05 |
| AS-5 | In the MVP, a rule has one premise and one conclusion. Its patterns are a predicate plus positional arguments, which are variables or constants. Matching uses one-way pattern matching against the ground arguments of an atom. This is not general unification or proof search. | Yes | E1-04, E1-05 |
| AS-6 | Hermeneutics are written in Rust for the MVP. There is no public configuration language (as the brief allows). Test fixtures can switch individual rules off. | Yes | E1-04, E3 |
| AS-7 | The JSON report is deterministic: keys and lists are in a stable order, and it contains no timestamps or absolute paths. Golden-file tests compare reports byte for byte. | Yes | E1-06 |
| AS-8 | Exit codes: `0` when compilation succeeds (including all-leap narrations), `1` for a syntax error, `2` for a usage error (including a program that cannot be read as UTF-8 text, or a report that cannot be written), `70` for an internal error. | Yes | E1-07 |
| AS-9 | Spans in the report use 1-based lines and columns. `end_column` is exclusive (one past the last character). An atom's span runs from the start of its first line (its ID, or its expression when IDs are left out) to the end of its last line (its last annotation line, such as `source`, when it has any). Columns count Unicode scalar values, not bytes (E1-03). | Yes | E1-02, E1-03, E1-06 |
| AS-10 | In the report's `bindings`, a constant is a bare string (`"x": "Orpheus"`), as in the brief. A quoted string is an object (`"x": {"string": "Orpheus"}`), so the two stay distinct. E4 may revisit this when it writes the formal schema. | Yes | E1-06, E4 |
| AS-11 | `hermeneutic.disabled_rules` appears in the report only when a rule was switched off, sorted by name. An `internal_error` report has no `hermeneutic`, because loading it may be what failed, and its diagnostic has `span: null`. E4 may revisit both when it writes the formal schema. | Yes | E1-07, E4 |
| AS-12 | `docs/demo/E1.md` is kept current, not frozen at the end of E1. A test fails if the output it shows differs from what the binary prints, so an issue that changes the report must also re-record the demo. | Yes | E1-08, E4 |
| AS-13 | **Decided (E2-01).** What changes the meaning of an atom is part of its expression: negation, modality, speaker attribution and opaque text are wrappers or expression forms. What describes how the atom relates to the passage is an annotation line: quotation, inference marker, uncertainty. A rule matches expressions only, so it cannot license a move from a denied, possible or reported event as if it were a plain one. | Yes, until E5 teaches the grammar | E2, E3, E5 |
| AS-14 | A field for an optional annotation, such as `markers`, appears on an atom in the report only when the atom has that annotation. Reports of programs that do not use it stay unchanged. E4 may revisit this when it writes the formal schema. | Yes | E2, E4 |

## Flagged — needs a decision

| ID | Question | Why it matters | Proposed default |
| - | - | - | - |
| FL-1 | When an assessed move involves an **opaque** atom (one the translator could not formalise), what is the result? | R2 says that a move no rule licenses is a `hermeneutical_leap`. The brief also says that translator failures must never masquerade as leaps. An opaque atom is arguably a translator limitation, and the two statements pull against each other. | Report a `hermeneutical_leap`, as R2 says, but add `involves_opaque_atom: true` and a diagnostic. Do not invent a third kind without approval. |
| FL-2 | Should a contradiction between two atoms have its own relationship kind (for example `contradiction`)? | The "opposing claims" case says the hermeneutic determines the relationship. A built-in contradiction check would be a judgement made outside the hermeneutic. | No built-in check. Contradiction is a relationship kind only if a hermeneutic's rule produces it. Under `orpheus` v1, opposing claims are a leap. |
| FL-3 | Does a relationship require the author to have asserted a connection, or is every adjacent pair assessed? | The brief separates textual order, asserted causality and licensed causality. The MVP assesses every adjacent pair whatever the author asserted. | Assess every pair in scope. Record asserted inference (for example "Therefore") on the atom as evidence. Do not let it affect the classification. |
