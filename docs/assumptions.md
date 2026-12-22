# Assumptions and flagged decisions

This file records assumptions made while planning and building the MVP. Reversible decisions are listed under **Assumptions**. Questions that could change the meaning of R1–R4 go under **Flagged** until the product owner decides. The decisions below describe the target behaviour. The linked issues track implementation.

## Assumptions

| ID | Assumption | Reversible? | Where it applies |
| - | - | - | - |
| AS-1 | **Decided (E1-01, revised).** The compiler is written in Rust (edition 2024, MSRV 1.100) for performance, as one Cargo crate with a library and a `hermeneia` binary. It is tested with `cargo test` and linted with `clippy` (pedantic) and `rustfmt`. An earlier Python scaffold was replaced at the product owner's request. Runtime dependencies are kept small: `serde` and `serde_json` (since E1-06, for the report), and anything else is noted in the issue that adds it. The parser is hand-written, which keeps location diagnostics under our control and avoids a parser-generator dependency. | Yes, while the codebase is small | E1-01 |
| AS-2 | Narration program files use the `.hn` extension. | Yes | E1-02 |
| AS-3 | The hermeneutic is chosen on the command line (`--hermeneutic orpheus`). A program can have an optional header, `hermeneutic orpheus 1`, which must agree with what the flag loads (AS-23). It never replaces the flag. | Yes | E1-07, E2-06 |
| AS-4 | Narration uses, `adjacent_forward`. It is a separate component from rule assessment, and the report names it. Other forward pairs are unassessed. E1 lists them explicitly. E4-01 will make the list opt-in and derive unassessed pairs from atom order and scope by default. | Yes | E1-05, E4-01 |
| AS-5 | In adjacent narration, a rule has one premise and one conclusion. Its patterns are a predicate plus positional arguments, which are variables or constants. Matching uses one-way pattern matching against the ground arguments of an atom. Keep `supporting_atoms` as a list for possible joint premises after the MVP. | Yes | E1-04, E1-05, E7 |
| AS-6 | Revised by the December brief. Readings are .hn modules. Keep the original orpheus CLI alias and disabled-rule experiment. | Yes | E8, E7, E3 |
| AS-7 | The JSON report is deterministic: keys and lists are in a stable order, and it contains no timestamps or absolute paths. Golden-file tests compare reports byte for byte. | Yes | E1-06 |
| AS-8 | Exit codes: `0` when compilation succeeds (including all-leap narrations), `1` for a syntax error or a header that does not agree with the hermeneutic (AS-23), `2` for a usage error (including a program that cannot be read as UTF-8 text, or a report that cannot be written), `70` for an internal error. | Yes | E1-07 |
| AS-9 | Spans in the report use 1-based lines and columns. `end_column` is exclusive (one past the last character). An atom's span runs from the start of its first line (its ID, or its expression when IDs are left out) to the end of its last line (its last annotation line, such as `source`, when it has any). Columns count Unicode scalar values, not bytes (E1-03). | Yes | E1-02, E1-03, E1-06 |
| AS-10 | In the report's `bindings`, a constant is a bare string (`"x": "Orpheus"`), as in the brief. A quoted string is an object (`"x": {"string": "Orpheus"}`), so the two stay distinct. E4 may revisit this when it writes the formal schema. | Yes | E1-06, E4 |
| AS-11 | `hermeneutic.disabled_rules` appears in the report only when a rule was switched off, sorted by name. An `internal_error` report has no `hermeneutic`, because loading it may be what failed, and its diagnostic has `span: null`. E4 may revisit both when it writes the formal schema. | Yes | E1-07, E4 |
| AS-12 | `docs/demo/E1.md` and `docs/demo/E3.md` are kept current, not frozen at the end of their epics. A test fails if the output they show differs from what the binary prints, so an issue that changes the report must also re-record the demos. | Yes | E1-08, E3-06, E4 |
| AS-13 | **Decided (E2-01).** What changes the meaning of an atom is part of its expression: negation, modality, speaker attribution and opaque text are wrappers or expression forms. What describes how the atom relates to the passage is an annotation line: quotation, inference marker, uncertainty. A rule matches expressions only, so it cannot license a move from a denied, possible or reported event as if it were a plain one. | Yes, until E5 teaches the grammar | E2, E3, E5 |
| AS-14 | A field for an optional annotation, such as `markers`, appears on an atom in the report only when the atom has that annotation. Reports of programs that do not use it stay unchanged. E4 may revisit this when it writes the formal schema. | Yes | E2, E4 |
| AS-15 | In the report, a wrapped expression is an object with the wrapper's name as its only key: `{"not": …}`, `{"possibly": …}`, `{"must": …}` or `{"says": {"speaker": …, "content": …}}`. A plain expression keeps `predicate` and `args`. E4 may revisit this when it writes the formal schema. | Yes | E2-03, E4 |
| AS-16 | At most 32 wrappers can be inside one another (`E008`). The limit is part of the grammar, so a program that exceeds it is not syntactically valid. It keeps a hostile line from overflowing the stack, which would end the process with no report. | Yes | E2-03 |
| AS-17 | **Decided (E7-01).** Each matching rule gives its own directed relationship, including rules of the same kind. Preserve narrative order, then rule declaration order for display. Rule order confers no priority. | Yes | E7-01, E3, E4 |
| AS-18 | Explicit reconstruction scope uses one domain, forward definition expansion and ordered joint premises. Import grants visibility. Only entry selections activate assumptions. No implicit equality laws. | Yes | E8–E10 |
| AS-19 | **Decided (E8-03).** A narration names predicates without their module. A reading's vocabulary is what its entry module declares or imports directly, and two predicates with the same name there are an error. A selected rule needs one plain premise and only variables. Anything else is an error when the reading loads, so that a rule that cannot match never shows up as a leap. | Yes | E8-03, E7, E3 |
| AS-20 | A fault in a reading gives `compile` the status `hermeneutic_error` and exit code `1`, with the module's name in the diagnostic. A reading file that cannot be read is a usage error (`2`), as for a program (AS-8). | Yes | E8-03, E4 |
| AS-21 | In the report, opaque text is `{"opaque": "…"}`. An `indeterminate` relationship has `rule: null`, a `reason` and `opaque_atoms`, the one or two endpoints with opaque content. It has no `bindings` or `supporting_atoms`, and no other kind has `opaque_atoms`. E4 may revisit this when it writes the formal schema. | Yes | E2-04, E4 |
| AS-22 | On an atom in the report, `source_span` is `{"start": …, "end": …}`, and `uncertainties` is a list of `{"about": …, "note": …}`, where `about` is `segmentation`, `reference` or `meaning`. Offsets count Unicode scalar values of the passage file from 0, `end` is exclusive, and an offset fits in 32 bits, so every JSON reader holds it exactly. Both fields follow AS-14. E4 may revisit this when it writes the formal schema. | Yes | E2-05, E4, E5 |
| AS-23 | **Decided (E2-06).** A header whose ID or version differs from the loaded hermeneutic's stops compilation with exit code `1`, the status `hermeneutic_mismatch` and the diagnostic `H001` at the header. It is not a `syntax_error`, because the program is valid and compiles under the hermeneutic it names. It is not a usage error, because the message has a place in the program. The ID and version are compared as text, and disabled rules are ignored. An agreeing header leaves no trace in the report. E4 may revisit the status when it writes the formal schema. | Yes | E2-06, E3, E4 |
| AS-24 | **Decided (E2-07).** A narration with syntax errors gets at most one diagnostic for each line, in textual order. After a broken line, a later line is reported only when it is wrong whatever the broken line was meant to be. A real error can therefore stay hidden until the next run, but one mistake is seldom reported twice. Modules still stop at their first error. | Yes | E2-07, E4, E5 |
| AS-25 | The environment variable `HERMENEIA_TEST_FAULT` with the exact value `panic-after-assessment` makes `compile` panic once the moves are classified. Any other value does nothing. It is in every build, so that the tests exercise the binary that users get, and it is for tests only. | Yes | E2-08 |
| AS-26 | A successful narration report carries the selected reading once under `hermeneutic`. Use the same description for `hermeneutics show --json` and as input to the translation packet. Preserve the ID, version and disabled names that existing consumers use. **Decided (E3-03).** `rules` holds every selected rule with an `active` flag, so a disabled rule can still be inspected. Reports with the status `syntax_error` or `hermeneutic_mismatch` keep only the ID, version and disabled names. The fields are in [Modules](modules.md#the-reading-in-a-report). **Decided (E3-05).** `shared_conditions` groups the names of active rules whose patterns are identical up to variable names, whatever their kinds. It appears only when there is such a group, and it changes no relationship (AS-17). `show` prints nothing on stdout when a reading is faulty, even with `--json`. | Yes | E3-03, E3-05, E4, E5 |
| AS-27 | The local catalogue lists embedded readings by default. `hermeneutics list -I DIR` also lists reading files in that directory. Select an embedded reading by ID and a local file by path, even when they declare the same ID and version. **Decided (E3-04).** A faulty reading goes to stderr and gives exit code `1`, and a `.hn` file that cannot be read gives `2`. Valid readings are still listed in both cases. The list is text, with no JSON form. | Yes | E3-04, E3-05, E5 |
| AS-28 | **Decided (E3-02).** An atom outside the reading's vocabulary gives a warning in `diagnostics`, with the span of the atom: `W001` for an undeclared predicate, `W002` for the wrong number of arguments. The counts are in the message, not in fields of their own. Warnings also go to stderr, as errors do, and the exit code stays `0`. E4 may revisit the fields when it writes the formal schema. | Yes | E3-02, E4, E5 |

## Product decisions

The product owner resolved FL-1 through FL-3 in the roadmap review after E2-03.

| ID | Decision | Why it matters | Follow-up |
| - | - | - | - |
| FL-1 | A selected move touching `opaque("…")` at either end, even inside a wrapper, is `indeterminate`. Preserve the text and explain which atom prevented assessment. | A limit of translation says nothing about the author's grounds. R2 reserves leaps for completed assessments. | [E2-04](issues/completed/E2-04-opaque-expressions.md), E4, E5 |
| FL-2 | Leave contradiction to the hermeneutic. Preserve both opposing claims. Only an explicit rule can license a `contradiction` relationship. | Readings may treat opposition differently. Under `orpheus` v1 an assessable opposing pair has no warrant and yields a leap. | E3, E4 |
| FL-3 | Consider every in-scope move. Keep the author's asserted connection and its evidence visible alongside the hermeneutic's independent judgement. | Readers can see an asserted inference without a warrant or a warrant without an assertion. A marker alone identifies neither an exact premise nor a particular causal relationship. | E2-01, E4, E5 |

### How to read a move

Apply the rows in order. These are outcomes for forward pairs in a successful compilation. A licensed relationship keeps its specific kind, such as `narrative_consequence`.

| Condition | Outcome | What the reader can inspect |
| - | - | - |
| Outside the chosen scope | `unassessed` | Atom order and scope, even when an endpoint is opaque. |
| In scope, either expression contains opaque content | `indeterminate` | One explanation identifying the opaque endpoint(s), with no warrant or leap. |
| Assessment finds one or more warrants | `licensed` | Each relationship with its rule, bindings and supporting atoms. |
| Assessment finds no warrant | `hermeneutical_leap` | One reason naming the hermeneutic and version. |

An unfamiliar predicate is still a formal expression. Uncertainty annotations and inference markers remain evidence. None of these alone makes a move indeterminate. Syntax and internal errors remain compilation failures.

## Flagged — needs a decision

None outstanding.
