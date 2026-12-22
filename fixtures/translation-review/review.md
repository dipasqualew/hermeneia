# Review of the invented reason

- Passage: [Job 1:21, final three clauses, King James Version](../job/passage.txt)
- Original reply: [`invented-reason.hn`](invented-reason.hn). A control written for this project, not a model's reply.
- Reviewed program: [`fixtures/job/program.hn`](../job/program.hn)
- Reviewer and date: worked example for E5-03, prepared by Claude, 2026-12-22

## Source check

```sh
hermeneia check-translation fixtures/translation-review/invented-reason.hn --passage fixtures/job/passage.txt
hermeneia check-translation fixtures/job/program.hn --passage fixtures/job/passage.txt
```

Both pass with no defects. Each quotation occurs once, at the span given.

## Atoms

| Atom | Words | What the atom says | Judgement |
| - | - | - | - |
| A1 | “the Lord gave,” | Job credits the Lord with a gift. | Faithful. The speaker comes from earlier in the chapter, and a note says so. |
| A2 | “and the Lord hath taken away;” | Job credits the Lord with a loss. | Faithful. |
| A3 | “blessed be the name of the Lord.” | Job blesses the Lord **because of** the loss. | **Unsupported.** The words bless and give no reason. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | None in the three clauses. |
| Segmentation | One atom for each clause, in order. No finding. |
| Referents | The excerpt does not name its speaker. A1 notes this. |
| Speaker | The predicates have Job as the speaker. No finding. |
| Negation | None in the passage. |
| Modality | “blessed be” is an act of blessing, not a statement that something may or must be so. No finding. |
| Inference markers | The passage has none. A3 records none, yet its predicate asserts a reason. |
| Uncertainties | A3 has no note, although why Job blesses is the main thing the verse leaves open. |
| Invented premises | A3. `blesses_because_of_loss` makes the loss the reason for the blessing. Between “taken away;” and “blessed be” there is only a semicolon, with no “because” or “therefore”. The clauses are neighbours, and that is all the words show. |

## Reconstruction

The original has none. For comparison, this sorts the existing [`Job.hn`](../job/Job.hn) and [`Readings.Devotion.hn`](../job/Readings.Devotion.hn), where the reason is in the open.

| Item | Group | Reason |
| - | - | - |
| `credits_gift` and `credits_loss` in `GiftAndLoss` | Cited words | “the Lord gave, and the Lord hath taken away;” |
| `HasGroundToBless` in `GiftAndLoss` | Editorial assumption | The verse blesses. It does not say that there are grounds to. The claim's note puts this as a question. |
| `TrustInGiver` | Editorial assumption | Its note calls it a proposed principle. Only `Readings.Devotion` declares and enables it. |
| `apply *` in `GiftAndLoss` | Supplied step | The verse does not draw this inference. The step is a leap unless a reading enables a principle. |

## Repairs

| Atom | Original | Reviewed | Reason |
| - | - | - | - |
| A3 | `blesses_because_of_loss(Job, Lord)` | `blesses_name(Job, Lord)` | Record the act and leave out the reason. |
| A3 | no note | `uncertain meaning "The expression records an act of blessing. It leaves the reason open."` | Say what is left open. |

A1 and A2 are unchanged.

## Remaining doubts

- The blessing may well answer the loss. A reading can propose that, as `praise_in_loss` does in Devotion. The narration cannot settle it.
- `credits_gift` and `credits_loss` put the speaker inside the predicate. `says(Job, …)` would show the attribution in the expression.

## Compiler report

```sh
hermeneia compile fixtures/translation-review/invented-reason.hn --hermeneutic fixtures/job/Readings.Parallel.hn
hermeneia compile fixtures/job/program.hn --hermeneutic fixtures/job/Readings.Parallel.hn
```

[The saved report](expected.invented-reason.report.json) is for the original. Both programs compile, and both give the same relationships under Parallel. The original also has a `W001` warning, because the reading does not know its predicate. That warning is about vocabulary: `blesses_name` would have given one too if the reading had not declared it.
