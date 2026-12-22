# Review of the backward-glance translation

- Passage: [`passage.txt`](passage.txt), written for this project
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt)
- Reviewed program: [`program.hn`](program.hn), unchanged from the reply
- Reviewer and date: William Di Pasquale, 2026-12-22. Claude drafted the review, and the translator was also a Claude model. William Di Pasquale confirmed the draft without changes.

## Source check

```sh
hermeneia check-translation fixtures/translations/backward-glance/program.hn --passage fixtures/translations/backward-glance/passage.txt
```

No defects. Each quotation occurs once. The reply gives no spans.

## Atoms

| Atom | Words | What the atom says | Judgement |
| - | - | - | - |
| A1 | “Orpheus looked back at Eurydice before they reached daylight.” | Orpheus looks back at Eurydice before daylight. | Faithful. |
| A2 | “He lost her again.” | Orpheus loses Eurydice again. | Faithful. |
| A3 | “Therefore love always destroys what it loves.” | The claim, kept as text. | Faithful. The marker keeps “Therefore”. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | None. The three quotations cover the passage. |
| Segmentation | One atom for each sentence, in order. No finding. |
| Referents | “He” is Orpheus and “her” is Eurydice. No one else is named. The reply explains this in its notes. |
| Speaker | The narrator speaks throughout. No finding. |
| Negation | None in the passage. |
| Modality | “always” is kept in the text of A3. No finding. |
| Inference markers | “Therefore” is recorded on A3. The passage has no other. |
| Uncertainties | None recorded, and none needed in the narration. |
| Invented premises | None in the narration. The notes list what the passage leaves unstated: that Orpheus loves Eurydice, that love caused the loss, that loss is destruction, and that one case shows every case. |

## Reconstruction

| Item | Group | Reason |
| - | - | - |
| Conclusion of `LoveAlwaysDestroys` | Cited words, paraphrased | “love always destroys what it loves” becomes: if x loves y, x's love destroys y. The passage makes love itself the one who loves. The reply says that this is lost. |
| `loses_again(a, b)` | Cited words | “He lost her again.” |
| `LossIsDestructionByLove` | Supplied step | Its note says so, and says what is missing. |
| `LossCountsAsDestruction` | Editorial assumption | Labelled `PROPOSED`. It says that any second loss is destruction by love, without requiring that `a` loves `b`. |
| `OneCaseShowsAll` | Editorial assumption | Labelled `PROPOSED`. It goes from one case to every case, so it carries the whole generalisation. |

| Claim | Without the proposal | With the proposal |
| - | - | - |
| `LossIsDestructionByLove` | leap | verified, resting on `LossCountsAsDestruction` |
| `LoveAlwaysDestroys` | leap | verified, resting on both assumptions |

Without the proposal, the first step of `LoveAlwaysDestroys` reaches `LoveDestroys(a, b)` only through the unresolved claim, and nothing leads from there to `x` and `y`. Each assumption closes one of these gaps. Only the entry module differs between the two checks.

“Verified” means that the conclusion follows once both principles are granted. It does not make either one plausible, or say that the author held it.

## Repairs

None. See [`edits.md`](edits.md).

## Remaining doubts

- `LossCountsAsDestruction` does not mention love in its premise. Adding `Loves(a, b)` would show a further unstated premise, that Orpheus loves Eurydice. The reply lists that premise in its notes and leaves it out of the modules.
- The reconstruction does not use the glance. That fits the request, which starts from the loss.

## Compiler report

```sh
hermeneia compile fixtures/translations/backward-glance/program.hn --hermeneutic orpheus
```

[`report.json`](report.json) has the output.
