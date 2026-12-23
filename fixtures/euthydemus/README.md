# Your father the dog

In *Euthydemus* 298d–e, Dionysodorus gets Ctesippus to grant that he has a dog and that the dog is a father, and concludes that the dog is his father. One run checks the two moves under the classical logic of [Aristotle's conversions](../aristotle/README.md), with the same eight rules.

| Claim | From | To | Result |
| - | - | - | - |
| `a_father_and_yours` | the dog is the father of the puppies, and is yours | he is a father, and he is yours | `verified` |
| `your_father` | that result, and both things granted | he is your father | `unwarranted_in_scope` |

**The argument loses its support at "ergo".** Everything before it follows from what Ctesippus granted.

| File | Contents | Kind |
| - | - | - |
| `passage.txt` | *Euthydemus* 298d–e, complete | Source |
| `source.json` | The edition, and the exact spans with their speakers | Source |
| This page | How the words are modelled, and why | Editorial decisions |
| `Std.Ownership.hn`, `Std.Kinship.hn`, `Std.Kinds.hn` in [`library/`](../../library) | The two relations and their type, [shared with other works](../../docs/typed-modules.md#shared-vocabulary) | Reconstruction |
| `Euthydemus.Terms.hn` | The edition, and the vocabulary of this passage alone | Reconstruction |
| `Euthydemus.Dog.hn` | The two premises and the two claims | Reconstruction |
| `YourFather.hn` | What the run selects, and its evidence | Reconstruction |
| `expected.json` | The result expected of each move | Expected results |
| `reference/DogPassage.lean` | Proofs of both results, written by hand | Independent reference |

The compiler must never read `expected.json` or import the reference. They exist to test it.

## Run it

[Install Lean](../../README.md#setup) once. Then, from the repository root and without a network:

```sh
lean -DwarningAsError=true fixtures/euthydemus/reference/DogPassage.lean
cargo run -- verify fixtures/euthydemus/YourFather.hn -I library -o target/dog.json --text target/dog.txt --html target/dog.html
```

The first command checks the reference, and prints nothing if every proof holds. The second writes the reports. To compare the two uses of the possessive, look at `Owns` and `FatherOf` in the vocabulary of either readable report, where a note says which use each is. The claims quote the words. `cargo run -- vocabulary possessive -I library -I fixtures/euthydemus` shows both together, with every use and its words. `cargo test --offline --test euthydemus` checks all of this.

## Source

Benjamin Jowett's translation, from the [Internet Classics Archive](https://classics.mit.edu/Plato/euthydemus.html), retrieved on 23 December 2026. `source.json` has the checksum of that page. The words and punctuation are kept, with one line for each paragraph.

- **Sections.** The archive prints no Stephanus numbers. The letters come from the [Greek text in the Perseus library](https://github.com/PerseusDL/canonical-greekLit/blob/master/data/tlg0059/tlg021/tlg0059.tlg021.perseus-grc2.xml), where 298d begins at "Of all, he said" and 298e in the middle of "And he has puppies?".
- **Speakers.** Socrates tells the story. Jowett names Dionysodorus and Ctesippus only at the start of the exchange about the dog. After that `source.json` assigns the questions to the first and the answers to the second, as the Greek edition does.

Offsets count Unicode scalar values in `passage.txt` from 0, line breaks included. `end` is exclusive.

## Editorial decisions

| Words | Modelled as |
| - | - |
| he has puppies; the dog is the father of them | `∃ x, Puppy x ∧ FatherOf dog x` |
| you have a dog; is he not yours? | `Owns ctesippus dog` |
| he is a father | `∃ x, FatherOf dog x` |
| he is a father, and he is yours | `(∃ x, FatherOf dog x) ∧ Owns ctesippus dog` |
| he is your father | `FatherOf dog ctesippus` |

- **Two relations.** "Yours" answers to "you have a dog", so it says whose property the dog is. In "your father", "your" says whose father he is, just as "of them" does. "Have" shifts in the same way, from having a dog to having puppies.
- **Nothing connects the relations.** A rule that whoever owns a father is his child would supply the conclusion. The text states no such rule, so none is added.
- **The intermediate step is a conjunction.** Jowett has "he is a father, and he is yours". The Greek is closer to "being a father, he is yours" (πατὴρ ὢν σός ἐστιν), which puts the words for "father" and "yours" side by side. We follow Jowett.
- **"Father" alone means father of someone.** `IsAFather` is a definition, so the report shows that "of whom" is dropped at this step.
- **The second move keeps everything granted.** The text draws it from the intermediate step. The two premises are cited too, so the gap cannot be blamed on forgetting them.
- **One type for men and dogs.** Otherwise "the dog is your father" would be an error in the vocabulary, and the argument would never be tested.
- **"Some" puppies means at least one.** Nothing here depends on there being several.
- **Left out.** "The puppies are your brothers" is a further conclusion from the disputed one, as is "you beat your father". That the bitch was seen with the dog is Ctesippus's reason for his answer, and is quoted but not modelled.

## Results

Both came out as expected, so there is no discrepancy to explain.

- **The intermediate step** takes one of the puppies. The dog is its father, so he is a father. That he is yours is repeated in the sense in which it was granted.
- **The disputed step** fails in an ordinary household: Ctesippus owns the dog, the dog is the father of a puppy, and the father of Ctesippus is a man. All that was granted is true there, and so is the intermediate step. The man is our addition. The reference does without him.

## Readings that need review

- **"Your father" as "a father who is yours".** If the last step means only this, it repeats the intermediate step and follows. But then it says nothing about descent, and the puppies would not be brothers of Ctesippus. The argument needs the kinship reading there, so we use it.
- **Is "your" ambiguous?** Aristotle discusses "Is the dog your father?" in [*Sophistical Refutations* 24](https://classics.mit.edu/Aristotle/sophist_refut.html), and says no. For him the fault is one of accident: something can be yours, and a child, without being your child. He rejects the solution by several meanings of the word. Our two relations model what the whole phrases say. They agree with him that the inference fails, and do not decide whether the word has two senses.
