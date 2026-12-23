# Hermeneia · Project brief

## MVP · Read a complete work

Turn a text into an ordered narrative of claims and inferences under a named set of rules. Generate Lean, run the checks and let a reader explore the result. The first complete work is [Spinoza’s *Ethics*, Part I](docs/issues/completed/E19-ethics-in-lean.md). The [existing P1–P15 reconstruction](fixtures/ethics/README.md) gives us a starting point.

- Translate the definitions, axioms, all 36 propositions and their demonstrations, corollaries, explanations, notes and Appendix. Use [typed `.hn` modules](docs/typed-modules.md) with explicit grounds and the existing classical rules. A person or model can supply the first reading.
- Show the whole argument visually. From a passage, follow its dependencies into a proof and the generated Lean. From a rule, see how often it was applied and visit the steps that used it.
- Build a small standard library from concepts the work needs. Let a contributor find one using the words of the text, see where it is used and import it into another passage.

**Done when** one command regenerates the complete reading and visualisation offline, and a reader can follow those paths. We can ship a provisional interpretation with open proofs. Label assumptions and gaps as we go. Defer accuracy studies, competing systems, a general editing app and project-wide acceptance work until a reader can use the complete result.

## Completed classical milestone

Write reconstructions of ancient arguments in `.hn`, compile each claimed move to Lean under one declared classical logic and show which steps check, which fail and why.

[E13](docs/issues/completed/E13-existential-import.md) delivers two runs of one passage. [E14](docs/issues/completed/E14-ancient-corpus.md) expands that same pipeline to seven checks. Both are complete, and [the review](docs/demo/E14.md) has the results. The [README](README.md) describes the current commands.

## Research question

Is the reasoning a person performs isomorphic to some mathematical structure? The words available to us can be ambiguous, incomplete or misleading. Several structures may occur in one work. Encoding a passage gives us a hypothesis about the reasoning. To test it, define the rules independently, reuse them on unfamiliar arguments and look for superficially similar moves they exclude.

A human or LLM proposes the interpretation. Lean checks the formal reconstruction. Whether that reconstruction captures the author's thought remains open to argument. A faithful reconstruction of a bad inference is a successful result.

## What the writer supplies

| Term | Meaning in a reconstruction |
| - | - |
| Subject | An entity with an explicit identity and type. |
| Predicate | A property or relation on one or more subjects. Every sense has a qualified identity, signature and definition or declared primitive status. |
| Proposition | A claim built by applying predicates, combining propositions or binding variables. |
| Inference rule | A schema licensing a conclusion from specified premises under stated conditions. |
| Hermeneutic | A collection of inference rules defined independently of the narrative and selected explicitly before checking. |
| Narrative | An ordered presentation of propositions and claimed moves. A move may cite several earlier premises across intervening text and module boundaries. |
| Hermeneutical leap | A move shown to lack a warrant within an explicitly assessed scope. |

1. Declare the permitted hermeneutic. Importing a module makes names available. Enabling rules is a separate act. Never change systems or invent a rule to rescue a step.
2. Import or declare typed subjects and predicate senses in `.hn`. Keep competing senses separately addressable. Declare and enforce any restriction to particular hermeneutics.
3. Give each proposition and move a stable ID. Cite the words, record interpretive choices and distinguish textual premises, editorial assumptions, definitions and derived results. Preserve a claimed move even when the author gives no proof.
4. Supply proposed derivations, citing premises and rule applications. Make every suggested extra commitment explicit and traceable. A saved program must check offline without the translator or a model.

## Milestone requirements

These extend the [original requirements](#four-product-requirements) for a new Lean-backed path. See [decision 002](docs/decisions/002-lean-derivability.md) for the design and limits of the judgement.

| ID | Capability | Acceptance criterion |
| - | - | - |
| R5 | Check derivability under a named hermeneutic | Lean verifies the supplied applications of enabled rules to available grounds. A stronger undeclared rule, an unfinished proof, an undeclared axiom or a cycle cannot justify a result. Generated obligations remain inspectable. |
| R6 | Author and discover typed vocabulary | A contributor adds, reuses and looks up senses in `.hn` within the supported logic without changing Rust or writing Lean. Lookups expose signatures, meanings, dependencies, sources, permissions and uses. |
| R7 | Explain each move | Human-readable and machine-readable reports connect evidence, interpretation and verdict by stable ID. Locate the first broken step, its dependants and any independent results. Include the actual rules, definitions and assumptions used. |

### Verdicts for the Lean path

| Outcome | Required evidence |
| - | - |
| Verified | The supplied derivation checked under the permitted rules and recorded premises. |
| Rejected step | A specific application or proof failed. Locate it and show the mismatch. |
| Unwarranted in scope | A checked countermodel or a complete check of the stated fragment establishes a gap. Give the scope and evidence. This is a hermeneutical leap. |
| Unresolved | Evidence is missing, a required claim remains open or the procedure cannot settle the move. Identify the dependency or limit. |

A failed attempt alone cannot establish a gap. Preserve a rejected attempt separately if independent evidence settles the move. Distinguish malformed input, unavailable definitions, incompatible senses and backend failures from logical verdicts. Continue checking independent moves.

## Corpus and acceptance

Use modern classical first-order logic throughout. Record historical and editorial assumptions, especially existential import and the sense of a possessive. Fetch the linked editions during implementation. For each case keep the translator, URL, canonical locator and exact span in saved source text. Separate the source, reconstruction, expected result and independent Lean reference evidence.

| Edition | Checks | Expected evidence to investigate |
| - | - | - |
| Aristotle, [*Prior Analytics* I.2](https://classics.mit.edu/Aristotle/prior.1.i.html), opening conversion discussion | Universal affirmative conversion with and without a nonempty subject class | One derivation with the existence commitment and one countermodel without it |
| Same passage | Universal negative, particular affirmative, particular negative conversion | Two derivations and a countermodel for particular negative conversion |
| Plato, [*Euthydemus* 298d–e](https://classics.mit.edu/Plato/euthydemus.html), Dionysodorus and Ctesippus | The intermediate inference and disputed conclusion in the dog passage | A derivation and a countermodel, preserving ownership and kinship as distinct relations |

**First demonstration.** Hold the passage, universal premise, target and hermeneutic fixed. Vary only the explicit existence commitment. Trace the changed result to that premise. Finish this pair end to end before expanding the corpus.

**Exit criteria.** One documented command runs all seven checks from `.hn` through pinned Lean offline after setup. Compare with `AncientFixtures.lean` if available, otherwise reconstruct independent references from the editions. Investigate discrepancies with the expected four derivations and three countermodels. Generated proofs must never import the answers. Exercise changes to premises and cited rules without rebuilding Rust, denied permissions, broken proofs and downstream dependencies. Report results by passage, limitations, migration and decisions needing review.

The [backlog](docs/issues/README.md) builds on this corpus with a complete reading of Part I. Translations between systems, broad library expansion, proof search, automatic countermodel discovery and automatic selection of interpretations remain outside the MVP.

## Four product requirements

| ID | Capability | Acceptance criterion |
| - | - | - |
| R1 | Define a hermeneutic | The system can specify the forms of expression it recognises and the rules that license relationships. After the first demo, readings and libraries must be definable in Hermeneia. |
| R2 | Compile every syntactically valid narration | Compilation returns the atoms and the outcome of each in-scope move. A move touching opaque content is `indeterminate`. Otherwise report every licensed relationship, or one `hermeneutical_leap` if no rule matches. Even a narration consisting entirely of leaps compiles. |
| R3 | Support translation by LLMs | An LLM given the selected hermeneutic, its syntax and a passage can produce a narration program that the compiler can read. A person can inspect and edit that program before compilation. |
| R4 | Return an inspectable report | The compiler emits JSON or an HTML report showing the atoms, their relationships and the grounds for each classification. One format suffices for the MVP. |

## Compatibility with the existing compiler

Keep the [backward glance](fixtures/backward-glance/program.hn), its disabled-rule control and the [Spinoza reconstructions](fixtures/ethics/README.md) reproducible. The [narration language](docs/language.md) assesses adjacent atoms. A marker such as “Therefore” records an assertion and supplies no warrant. [Decision 001](docs/decisions/001-reconstructions.md) describes the existing Rust checker for explicit steps. Its outcomes describe the supplied paths. Keep that scope visible when comparing them with a Lean judgement.

## Existing narration acceptance tests

| Case | Observable result |
| - | - |
| Reference passage | Three atoms, one licensed consequence, one leap, successful compilation. |
| Rule removed | Same program, two leaps, successful compilation. |
| Participant mismatch | Replace Eurydice with a different person in A2. The return rule no longer matches. |
| Single atom | Successful report with the atom and no relationships. |
| Overlapping rules | Each matching rule supplies its own relationship and grounds. Removing the last warrant turns an assessable move into one leap. |
| Opposing claims | Both claims survive. Only a rule in the selected hermeneutic can classify their relationship as a contradiction. |
| Opaque expression | The text survives. Each in-scope move touching it is `indeterminate`, with a reason. |
| Unrecognised but grammatical predicate | The atom survives. Where no rule applies to an assessable move, the report records a leap. |
| Malformed syntax | A localised diagnostic identifies the problem. No fabricated leap. |
| Unseen prose | Translate a fresh passage with an LLM. Check the source mapping, inspect for invented premises and compile the result. Record any manual repairs. |
| Repeat compilation | The same saved program, hermeneutic version and settings yield the same classifications and evidence without an LLM. |
