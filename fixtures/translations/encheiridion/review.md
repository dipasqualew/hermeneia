# Review of the *Encheiridion* translation

- Passage: [`passage.txt`](passage.txt), Epictetus, *Encheiridion* V, first sentence, tr. George Long ([source and advance notes](source.md))
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt)
- Reviewed program: [`program.hn`](program.hn), unchanged from the reply
- Reviewer and date: William Di Pasquale, 2026-12-22. Claude drafted the review, and the translator was also a Claude model. William Di Pasquale confirmed the draft without changes.

## Source check

```sh
hermeneia check-translation fixtures/translations/encheiridion/program.hn --passage fixtures/translations/encheiridion/passage.txt
```

No defects. Each quotation occurs once. The reply gives no spans.

## Atoms

| Atom | Words | What the atom says | Judgement |
| - | - | - | - |
| A1 | “Men are disturbed not by the things which happen,” | Things that happen do not disturb men. | Faithful. The denial is kept. |
| A2 | “but by the opinions about the things;” | Opinions about the things disturb men. | Faithful. |
| A3 | “for example, death is nothing terrible,” | Death is not terrible. | Faithful. A note says that “for example” is not in the expression. |
| A4 | “for if it were it would have seemed so to Socrates;” | If death were terrible, it would have seemed so to Socrates. | Faithful. The condition is only in the predicate's name, so no rule could use its parts. |
| A5 | “for the opinion about death that it is terrible, is the terrible thing.” | The opinion that death is terrible is the terrible thing. | Faithful. The opinion stays inside a string and is not asserted. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | None. The five quotations cover the passage. |
| Segmentation | One atom for each clause, in order. A1 notes that A1 and A2 could be one contrast. |
| Referents | “it” is death and “so” is terrible. A4 notes both. |
| Speaker | Epictetus speaks throughout. The opinion that death is terrible is not stated as his, or as fact. |
| Negation | “not by the things” and “nothing terrible” are both kept. |
| Modality | “would have” is kept in the predicate's name. It is not a `possibly` or a `must`. |
| Inference markers | Both uses of “for” are recorded. “for example” is not. The advance notes listed it, but it introduces an instance and not an inference, so leaving it out is right. |
| Uncertainties | Four notes, each about a real doubt. A5's note is the most useful: its “for” could support A3 or return to A1 and A2. |
| Invented premises | None in the narration. The reply lists the unstated ones in its notes: that death did not seem terrible to Socrates, that his view is a reliable test, and that the case of death extends to everything that disturbs men. |

## Reconstruction

None requested.

## Repairs

None. See [`edits.md`](edits.md).

## One move, from words to assessment

1. The passage says “death is nothing terrible, for if it were it would have seemed so to Socrates”.
2. A3 is `not(terrible(Death))`. A4 is `would_have_seemed_terrible_if_it_were(Death, Socrates)`, with the marker “for”.
3. `compile` gives A3 → A4 as a leap. The one rule of `orpheus` is about looking back and losing, and matches neither atom.

The leap does not say that the argument fails. “for” gives the ground **after** the conclusion, so the support runs from A4 to A3. The compiler assesses forward moves only, so it never assesses that direction. Nothing was added to obtain another result.

## Remaining doubts

- A marker is described in the language as presenting its atom as an inference. Here “for” presents A4 and A5 as grounds. The program keeps the word but cannot show the difference.
- `terrible` and `is_the_terrible_thing` are unrelated predicates, so the program does not show that A3 and A5 share a term. The reply made this choice to keep the emphasis of “the terrible thing”.
- The language has no conditional. A4 keeps the words of the hypothetical, but not its structure.
- What the second “for” supports is left open, as A5's note says.

## Compiler report

```sh
hermeneia compile fixtures/translations/encheiridion/program.hn --hermeneutic orpheus
```

[`report.json`](report.json) has the output: four leaps and five vocabulary warnings.
