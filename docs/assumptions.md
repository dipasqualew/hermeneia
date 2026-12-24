# Assumptions and flagged decisions

Record new cross-issue assumptions here with the next AS number. If a change would affect [R1–R4](../brief.md#four-product-requirements), add it under [Flagged](#flagged--needs-a-decision) and ask before acting.

## Flagged — needs a decision

None outstanding.

## Assumptions

Find a decision by ID with `rg '^\| AS-54 ' docs/assumptions.md docs/assumptions/` or choose a topic.

| Topic | AS numbers |
| - | - |
| [Compiler, narration and readings](assumptions/compiler.md) | 1–17, 19–28 |
| [Rust reconstructions and proof paths](assumptions/reconstruction.md) | 18, 29–38 |
| [Translation and review](assumptions/review.md#translation-and-review) | 39–41, 61–65 |
| [Offline reader](assumptions/review.md#offline-reader) | 42, 51, 57–60 |
| [Typed modules and Lean](assumptions/lean.md) | 43–50, 52–56, 70 |

| ID | Assumption | Reversible? | Where it applies |
| - | - | - | - |
| AS-66 | The local web app runs the installed Hermeneia binary on the same machine. A review keeps the passage, modules, settings, reports and any generated Lean together for each run. Sentence boundaries aid navigation. Only the recorded source evidence and checker results establish links and verdicts. The standalone reader remains available offline. | Yes | E18 |
| AS-67 | **Decided by the product owner.** Build the web app with Vite, TypeScript, React and Material UI components. Require Playwright end-to-end tests only for happy paths through critical user journeys. | By product decision | E18, E18-01, E18-08 |
| AS-68 | Use Spinoza’s *Ethics* Part I as the first complete work because E9 supplies the opening text and a reconstruction. Translate it into typed modules under the existing classical rules. A single provisional reading with visible open steps is enough for the MVP. Keep the adjacent narration and Rust examples intact. | Yes | [E19](issues/completed/E19-ethics-in-lean.md), E12 |
| AS-69 | Use the offline reader and existing vocabulary lookup for Part I. Build shared definitions where the text needs them. The full local web app, accuracy studies and report standardisation follow the complete visual reading. | Yes | E19, E18, E12, E4 |
| AS-73 | A single uploaded module with the same filename and declaration as a bundled example can use local copies of its companions. The web app shows the entry when the selected file depends on a different entry for rules and proofs. | Yes | [E18-09](issues/completed/E18-09-simple-run.md) |
| AS-74 | The book view shows checker outcomes in plain words: Follows, Leap, Broken proof and Open. A verified claim whose proof uses an editorial commitment says so. The report’s own terms stay under **In formal terms**. | Yes | [E18-10](issues/completed/E18-10-read-as-a-book.md) |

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
