# Review of the reversed premise

- Passage: [Aristotle, *Prior Analytics* I.2, 25a17-18, translated by A. J. Jenkinson](../aristotle/passage.txt)
- Original reply: [`Reversed.hn`](Reversed.hn), with [`Reversed.Argument.hn`](Reversed.Argument.hn) and [`Reversed.Additions.hn`](Reversed.Additions.hn). A control written for this project, not a model's reply.
- Reviewed program: [`WithExistence.hn`](../aristotle/WithExistence.hn), with its imports
- Reviewer and date: worked example for E15-02, prepared by Claude, 2026-12-23

**Finding:** the premise is quoted exactly and says the reverse of its words. The source check passes and the claim is `verified`, so neither shows it.

## Source check

```sh
hermeneia check-sources fixtures/typed-review/Reversed.hn -I fixtures/aristotle --edition Jenkinson=fixtures/aristotle/passage.txt
hermeneia check-sources fixtures/aristotle/WithExistence.hn --edition Jenkinson=fixtures/aristotle/passage.txt
```

Both pass with no defects.

## Declarations

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `every_B_is_A` | “every B is A” | Whatever is A is B. | **Reversed.** The words say that whatever is B is A. The name repeats the words, so it hides the fault. |
| `some_A_is_B` | “if every B is A then some A is B” | At least one thing is both A and B. | Faithful to “some A is B”. The condition is in `from`. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | Aristotle's own argument for the move, at 25a18-19, is left out. No note says so. |
| Segmentation | One premise and one claim. No finding. |
| Referents | A and B are the letters of the text. No finding. |
| Speaker | Aristotle, in his own voice. The premise is the condition of an “if”, which he later calls assumed (“we assumed that every B is A”). No finding. |
| Direction of relations | **`every_B_is_A` is reversed.** Let B be “man” and A “animal”. The words then say that every man is an animal, and the formula that every animal is a man. |
| Direction of support | The text goes from “every B is A” to “some A is B”, and so does `from`. No finding. |
| Negation | None in the quoted words. |
| Modality | None in the quoted words. |
| Inference markers | “if … then” presents the claim as following from the premise. `from` records it. |
| Competing senses | “Every B is A” can be read as implying that there is a B, or not. The original does not mention this. |
| Uncertainties | No note on the premise or the claim. |
| Editorial assumptions | `some_A_exists` is declared as a commitment and assumed only by the entry. Correctly labelled. |
| Additions to the cited grounds | The derivation `adds some_A_exists`, and the text does not cite it. It is needed only because the premise is reversed: the faithful premise needs a B, not an A. |
| Invented premises | The reversed premise is in effect one. The passage never says that every A is B. |

## Reconstruction

| Item | Group | Reason |
| - | - | - |
| `every_B_is_A` | Cited words, misread | The quotation is right and the formula is not. |
| `some_A_exists` | Editorial assumption | The passage does not say that there is an A. Added by the writer of the control. |
| Steps of `by_witness` | Supplied step | They follow from the two grounds. Aristotle argues differently. |

## Repairs

| Declaration | Original | Reviewed | Reason |
| - | - | - | - |
| `every_B_is_A` | `every x: Thing, A(x) implies B(x)` | `every x: Thing, B(x) implies A(x)` | Restore the direction of the words. |
| `some_A_exists` | `some x: Thing, A(x)` | `some_B_exists: some x: Thing, B(x)` | The faithful premise says nothing about an A until there is a B. Still an editorial assumption. |
| `by_witness` | From an A to a B | From a B to an A | Follows the repaired premise. |

## Remaining doubts

- Whether Aristotle's “every B is A” already implies that there is a B. The reviewed program does not assume that it does, and shows [both runs](../aristotle/README.md).

## Compiler report

```sh
hermeneia verify fixtures/typed-review/Reversed.hn -I fixtures/aristotle
hermeneia verify fixtures/aristotle/WithExistence.hn
```

Both runs report `some_A_is_B` as `verified`. The claims have the same formula and rest on different grounds. The review changes neither verdict. It says that the first is about an argument that Aristotle did not make.
