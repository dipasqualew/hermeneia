# Aristotle's conversions

The opening of *Prior Analytics* I.2 asks which statements about A and B still hold with the terms exchanged. These five runs check its answers under one classical logic.

| Entry | From | To | Result |
| - | - | - | - |
| `WithExistence.hn` | every B is A, and some B exists | some A is B | `verified` |
| `WithoutExistence.hn` | every B is A | some A is B | `unwarranted_in_scope` |
| `UniversalNegative.hn` | no B is A | no A is B | `verified` |
| `ParticularAffirmative.hn` | some B is A | some A is B | `verified` |
| `ParticularNegative.hn` | some B is not A | some A is not B | `unwarranted_in_scope` |

[`docs/demo/E13.md`](../../docs/demo/E13.md) follows the first two, the pair, to their reports. The same evidence for the pair, written by hand for the Lean checker, is in [`tests/lean/`](../../tests/lean).

| File | Contents | Kind |
| - | - | - |
| `passage.txt` | *Prior Analytics* I.2, complete | Source |
| `source.json` | The edition, and the exact spans used | Source |
| This page | How the words are modelled, and why | Editorial decisions |
| `Aristotle.Terms.hn` | The vocabulary, shared by all five runs | Reconstruction |
| `Aristotle.Conversion.hn` | The premise and the claim of the pair | Reconstruction |
| `Aristotle.UniversalNegative.hn`, `Aristotle.ParticularAffirmative.hn`, `Aristotle.ParticularNegative.hn` | The premise and the claim of each other conversion | Reconstruction |
| `Aristotle.Commitments.hn` | "Some B exists" | Reconstruction |
| The five entries above | What each run selects, and its evidence | Reconstruction |
| `expected.json` | The five runs and the result expected of each | Expected results |
| `reference/Conversion.lean` | Proofs of all five results, written by hand | Independent reference |

The compiler must never read `expected.json` or import the reference. They exist to test it.

## Check the references

[Install Lean](../../README.md#setup) once. Then, from the repository root and without a network:

```sh
lean -DwarningAsError=true fixtures/aristotle/reference/Conversion.lean
```

No output and exit code `0` mean that every proof checks. `cargo test --offline --test aristotle_reference` runs the same check, and also that a damaged proof fails.

## Verify the reconstructions

```sh
for run in WithExistence WithoutExistence UniversalNegative ParticularAffirmative ParticularNegative; do
  cargo run -- verify fixtures/aristotle/$run.hn -o target/$run.json --text target/$run.txt
done
```

[Typed modules](../../docs/typed-modules.md) explains the syntax and the result. Both runs of the pair have the same shared modules, claim, premise and rules. The first also has `assume some_B_exists` and offers a derivation, where the second offers a countermodel.

The other three each have a module for their premise and claim. They are separate runs because "no B is A" contradicts "some B is A", so nobody could assume both. All three enable the same eight rules: the five of the pair, `andElimLeft`, `andElimRight` and `notIntro`.

## Source

A. J. Jenkinson's translation, from the [Internet Classics Archive](https://classics.mit.edu/Aristotle/prior.1.i.html), retrieved on 23 December 2026. `source.json` has the checksum of that page. The words and punctuation are kept, including the misprint "every pleasure,is good". Each paragraph is one line, and the heading "Part 2" is left out.

The archive prints no line numbers. The Bekker numbers come from [Wikisource's copy](https://en.wikisource.org/wiki/The_Works_of_Aristotle/Prior_Analytics/Book_I) of the same translation, which prints them in the margin. They are counted from the numbers in the margin of the translation, so they can differ from the Greek by a line.

Offsets count Unicode scalar values in `passage.txt` from 0, line breaks included. `end` is exclusive.

## Editorial decisions

### The pair

Both runs use the span `inference`, 25a17–18: "if every B is A then some A is B".

| Words | Modelled as |
| - | - |
| every B is A | `∀ x, B x → A x` |
| some A is B | `∃ x, A x ∧ B x` |
| *nothing in the passage* | `∃ x, B x`, in the first run only |

- **A and B are the letters of the text.** B is the subject of the premise. The backlog calls it S, and A it calls P.
- **"Every" does not assert existence.** This is the modern reading, chosen for the whole milestone. A model must contain something, but a term may be true of nothing.
- **"Some B exists" is ours.** Aristotle states the conversion without it. A reading on which "every B is A" is false when there is no B would need no extra premise. The pair does not show that Aristotle made a mistake. It shows what the modern reading must add.
- **His own argument needs it at the same point.** At 25a18–19 (`argument`) he supposes that no A is B, infers that no B is A, and sets that against "every B is A". When there is no B, those two are both true, so nothing is contradicted.

### The other three

| Words | Modelled as |
| - | - |
| no B is A | `¬ ∃ x, B x ∧ A x` |
| neither can any A be B | `¬ ∃ x, A x ∧ B x` |
| some B is A | `∃ x, B x ∧ A x` |
| some of the As must be B | `∃ x, A x ∧ B x` |
| some B is not A | `∃ x, B x ∧ ¬ A x` |
| some of the As should not be B | `∃ x, A x ∧ ¬ B x` |

- **The term order is that of the text.** The subject comes first in each formula, so "B is A" has `B x` before `A x`. Exchanging the terms is the whole move, so the order is never tidied away.
- **"No B is A" denies "some B is A".** Aristotle uses it so at 25a15–17. "Every B is not A" would say the same in every model, which the reference proves.
- **"Not" belongs to the predicate in "some B is not A".** Some B lacks A. It does not deny that some B is A.
- **"Some" means at least one.** The text has the plural "some of the As", and nothing here depends on there being several. "Some" also does not suggest "not all".
- **"Can" and "must" mark that the conclusion follows.** Conversions of statements about what is necessary or possible come later, in I.3.
- **No commitment is needed.** "Some B is A" already supplies a B. "No B is A" supplies none, and its conversion needs none.

## Results

All five came out as expected, so there is no discrepancy to explain.

- **With existence**, the witness is the B that the extra premise supplies. The universal premise makes it an A.
- **Without it**, take one thing that is A and not B. Every B is A, because there are none, and no A is B. The same model falsifies "some B exists", so it does not touch the first run.
- **Universal negative.** The derivation is Aristotle's own argument. Suppose that some A is B, and call it C. Then C is a B that is A, which the premise denies.
- **Particular affirmative.** The B that is A is also an A that is B. Aristotle argues instead that if no A were B, no B would be A (25a22), which is the universal negative again. The direct derivation needs no further rule, where his would need one that turns "not not" into an assertion. The result is the same.
- **Particular negative.** The countermodel is Aristotle's example: B is animal and A is man. Not every animal is a man, but every man is an animal. The text says that this conversion does not hold, so the report agrees with him. "Leap" describes the move, and he does not make it.

In the reference all five runs are statements about `Follows`, from a list of premises. Those of the pair differ only in that list. `Follows` is truth in every model. It says nothing about which rules may be used: that is for [the checker](../../docs/decisions/002-lean-derivability.md#the-fragment-as-implemented).
