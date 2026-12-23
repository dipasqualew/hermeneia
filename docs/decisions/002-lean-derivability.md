# 002 · Check derivability in one declared classical fragment

Planning decision for [E13](../issues/completed/E13-existential-import.md) and [E14](../issues/completed/E14-ancient-corpus.md). The Lean checker is [implemented](#the-fragment-as-implemented). [Typed modules](../typed-modules.md) express a reconstruction in `.hn`. `hermeneia verify` [lowers them to Lean](#from-hn-to-an-obligation). [Decision 001](001-reconstructions.md) still describes the Rust reconstruction checker.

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

## The fragment as implemented

E13-02 added the checker in [`lean/Hermeneia/`](../../lean/Hermeneia). It needs only Lean's prelude and the pinned toolchain.

| Part | As implemented |
| - | - |
| Types | Every subject and binder has a declared type. Each type has at least one thing, so a class whose existence is in question must be a predicate, never a type. |
| Predicates | Qualified names with typed arguments, any number of them. A predicate may be true of nothing. |
| Formulas | Predicates, conjunction, implication, negation, "every" and "some". |
| Variables | A variable is the number of its binder, counted outwards, so the names chosen for bound variables make no difference. Subjects are substituted for variables, and contain none, so nothing is captured. |

The rules are those that the corpus needs so far. An author enables each one by name.

| Rule | From | To | Condition |
| - | - | - | - |
| `andIntro` | φ, ψ | φ ∧ ψ | |
| `impliesElim` | φ → ψ, φ | ψ | |
| `everyElim` | every x is φ(x) | φ(s) | s has the type of x |
| `someIntro` | φ(s) | some x is φ(x) | s has the type of x |
| `someElim` | some x is φ(x), and χ on the supposition φ(w) | χ, without that supposition | w has the type of x, and occurs in none of φ(x), χ and whatever else χ rests on |
| `andElimLeft` | φ ∧ ψ | φ | |
| `andElimRight` | φ ∧ ψ | ψ | |
| `notIntro` | ψ and ¬ψ, each on the supposition φ | ¬φ, without that supposition | either may do without the supposition |

Citing a ground, supposing something and ignoring a ground need no permission. A supposition grants nothing: only `someElim` and `notIntro` discharge it, and a derivation that still rests on one is rejected.

- **Rules follow the corpus.** E13 needed the first five. E14-01 added the last three, each with its case in the proof that the rules preserve truth. Aristotle's argument for converting "no B is A" is a reductio: it takes an A that is B, separates the two halves, and denies the supposition.
- **The rules are not complete.** Nothing yet derives an `implies` or an `every`, or φ from ¬¬φ. A valid move that needs another rule stays unresolved. It cannot become a leap, because its countermodel would have to be a real one.
- **Nonempty types are felt in the rules.** As usual in classical logic, `everyElim` may name any subject of the right type. So "every thing is φ" yields "some thing is φ" with no further ground. It never yields a member of a predicate.
- **The judgements.** `Derivable` says that the enabled rules lead from the cited grounds to the target. `Unwarranted` says that no selection of these rules does. A countermodel proves the second, since the rules preserve truth in every model. Its scope is the cited grounds. Both also require a well-typed move with unique IDs.
- **The evidence.** A derivation is a list of steps, each with an ID, its conclusion and its reason. A countermodel lists the things of each type, what each subject is, and the facts. The checker returns the first problem. It never searches.

### Obligations and the audit

An obligation is a Lean file that imports `Hermeneia.Check`, defines `move` and proves `verdict`. See [`tests/lean/WithExistence.lean`](../../tests/lean/WithExistence.lean). To check one by hand, from the repository root:

```sh
export LEAN_PATH=target/lean
mkdir -p target/lean/Hermeneia
lean -R lean -o target/lean/Hermeneia/Classical.olean lean/Hermeneia/Classical.lean
lean -R lean -o target/lean/Hermeneia/Check.olean lean/Hermeneia/Check.lean
lean -R tests/lean -o target/lean/WithExistence.olean tests/lean/WithExistence.lean
lean --run lean/Hermeneia/Audit.lean target/lean/WithExistence.olean
```

The last command prints `derivable` or `unwarranted`, or else says why there is no verdict and exits with `1`, or `2` if it cannot read a file. Only this output counts as a verdict. What the obligation itself prints is a diagnostic.

The audit runs nothing from the obligation. It requires that

- the obligation imports only `Hermeneia.Check`, and so no reference proof
- `verdict` is a theorem that says exactly `move.Derivable` or `move.Unwarranted`
- the kernel accepts every declaration again
- the verdict depends only on `propext`, `Classical.choice` and `Quot.sound`, the axioms of Lean's own classical logic. An unfinished proof adds `sorryAx`, and `native_decide` an axiom that trusts compiled code. Both are refused, as is any axiom that the file declares.

What remains trusted is Lean's kernel, the three files in `lean/Hermeneia/`, and that `move` says what the author wrote. That last link can be inspected in the saved obligation and its map.

### From `.hn` to an obligation

E13-04 added `hermeneia verify`, in `src/modules/typed/verify/`. [Typed modules](../typed-modules.md#verifying) describes its outcomes and report.

- **One file for each piece of evidence.** It has the claim, the cited grounds, the enabled rules and the evidence, and only the vocabulary these use. A comment gives each ground and the target as in `.hn`. Every name is a plain identifier, so nothing an author writes becomes Lean code.
- **The checker is part of the binary.** Each run compiles it in a new temporary folder, with only that folder on Lean's search path. So no file nearby, and no reference proof, can take part.
- **Offline.** elan downloads a missing toolchain when asked to run it. `verify` first asks elan what is installed, and stops if the pinned version is not there.
- **Two sources of information.** The audit alone accepts evidence. What the checker prints explains a rejection, and names the grounds behind an accepted derivation. If the two disagree, that is a failure of the backend.
