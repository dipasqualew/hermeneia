# Aristotle's conversion of the universal affirmative

One inference, checked twice under one classical logic. "Every B is A" yields "some A is B" when some B exists. Without that commitment there is a countermodel. The Lean checker accepts evidence for both runs, written by hand in [`tests/lean/`](../../tests/lean). The pair is also written in `.hn`, but Hermeneia does not send that to Lean yet: `expected.json` says what [E13](../../docs/issues/pending/E13-existential-import.md) should find.

| File | Contents | Kind |
| - | - | - |
| `passage.txt` | *Prior Analytics* I.2, complete | Source |
| `source.json` | The edition, and the exact spans used | Source |
| This page | How the words are modelled, and why | Editorial decisions |
| `Aristotle.Terms.hn`, `Aristotle.Conversion.hn` | The vocabulary, the premise and the claim | Reconstruction |
| `Aristotle.Commitments.hn` | "Some B exists" | Reconstruction |
| `WithExistence.hn`, `WithoutExistence.hn` | What each run selects, and its evidence | Reconstruction |
| `expected.json` | The two runs and the result expected of each | Expected results |
| `reference/Conversion.lean` | Proofs of both results, written by hand | Independent reference |

The compiler must never read `expected.json` or import the reference. They exist to test it.

## Check the references

[Install Lean](../../README.md#setup) once. Then, from the repository root and without a network:

```sh
lean -DwarningAsError=true fixtures/aristotle/reference/Conversion.lean
```

No output and exit code `0` mean that both proofs check. `cargo test --offline --test aristotle_reference` runs the same check, and also that a damaged proof fails.

## Resolve the reconstructions

```sh
cargo run -- resolve fixtures/aristotle/WithExistence.hn
cargo run -- resolve fixtures/aristotle/WithoutExistence.hn
```

[Typed modules](../../docs/typed-modules.md) explains the syntax and the result. Both runs have the same shared modules, claim, premise and rules. The first also has `assume some_B_exists` and offers a derivation, where the second offers a countermodel. Neither command says whether the evidence is right.

## Source

A. J. Jenkinson's translation, from the [Internet Classics Archive](https://classics.mit.edu/Aristotle/prior.1.i.html), retrieved on 23 December 2026. `source.json` has the checksum of that page. The words and punctuation are kept, including the misprint "every pleasure,is good". Each paragraph is one line, and the heading "Part 2" is left out.

The archive prints no line numbers. The Bekker numbers come from [Wikisource's copy](https://en.wikisource.org/wiki/The_Works_of_Aristotle/Prior_Analytics/Book_I) of the same translation, which prints them in the margin.

Offsets count Unicode scalar values in `passage.txt` from 0, line breaks included. `end` is exclusive.

## Editorial decisions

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

## Results

Both came out as expected, so there is no discrepancy to explain.

- **With existence**, the witness is the B that the extra premise supplies. The universal premise makes it an A.
- **Without it**, take one thing that is A and not B. Every B is A, because there are none, and no A is B. The same model falsifies "some B exists", so it does not touch the first run.

In the reference both runs are statements about `Follows`, and differ only in their list of premises. `Follows` is truth in every model. It says nothing about which rules may be used: that is for [the checker](../../docs/decisions/002-lean-derivability.md#the-fragment-as-implemented).
