# Review of the typed *Principles* reconstruction, attempt B

- Passage: [`passage.txt`](../../blind-trial/principles/passage.txt), George Berkeley, *A Treatise Concerning the Principles of Human Knowledge*, part I, section 4, Project Gutenberg 4723
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given [`message.md`](../../blind-trial/principles/message.md)
- Reviewed program: [`reviewed/`](reviewed), the same as the original ([edits](edits.md))
- Reviewer: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

**Finding:** three questions, read as assertions, are the grounds against a common opinion. They do not refute the opinion as formalised, because it is true if there are no sensible objects. With the added premise that there is one, they do. The gap depends on how the conclusion is put ([below](#remaining-doubts)).

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/principles-b/reviewed/Berkeley.AsWritten.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt
hermeneia check-sources fixtures/typed-translations/principles-b/reviewed/Berkeley.WithSensibleObject.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt
```

No defects in either entry, in the original or the reviewed version. The model counted the spans by hand.

## Declarations

The source check passed for every quotation here. The verdict on the claim is `unwarranted_in_scope` in `AsWritten` and `verified` in `WithSensibleObject`.

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `objects_are_sensed` | “what are the fore-mentioned objects but the things we perceive by sense?” | Every sensible object is perceived by sense. | Faithful. “What are X but Y” gives this direction, and a note says that only it is recorded. |
| `only_ideas_sensed` | “what do we PERCEIVE BESIDES OUR OWN IDEAS OR SENSATIONS?” | Everything perceived by sense is one of our ideas or sensations, or a combination of them. | Faithful for this argument. It is narrower than “perceive”, and a note says so. Combinations come from the next question ([doubt](#remaining-doubts)). |
| `ideas_not_unperceived` | “is it not plainly repugnant that any one of these, or any combination of them, should exist unperceived?” | None of these can exist unperceived. | Faithful. “Plainly repugnant” is kept only inside the predicate's name. |
| `opinion_is_contradictory` | “perceive it to involve a manifest contradiction”, and the opinion itself | Not every sensible object can exist unperceived. | Faithful as a denial of the opinion, but weaker than the words. The name says “contradictory” and the formula says “false”. The note says so. |
| `CanExistUnperceived` | “distinct from their being perceived”, “exist unperceived” | A thing can exist without being perceived. | An interpretation that joins two phrases. The note says so and gives the other reading. |
| `OurIdeas` | “OUR OWN IDEAS OR SENSATIONS”, “any combination of them” | A thing is an idea or sensation of ours, or a combination of them. | Acceptable. The note says that combinations are included and why. |
| `some_sensible_object` | none | There is a sensible object. | An addition, declared as one. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | “natural or real” is quoted but not in a formula, and no note says so. The translator lists the hedge “if I mistake not”, “our own” and how widely the opinion is held. None of them affects the verdict. |
| Segmentation | Three questions give three premises, and the opinion with its rejection gives one claim. No finding. |
| Referents | “it” is the opinion, as the note says. “these” is read as ideas or sensations. It could also be the objects, which no note mentions. |
| Speaker | The opinion belongs to “men” and is not a premise. The three questions are Berkeley's, and notes say that they are read as assertions. |
| Direction of relations | Right in all three premises: from object to thing sensed, to idea, to what cannot exist unperceived. |
| Direction of support | “For” introduces the questions after the conclusion. `from` makes them grounds of the claim, which is right. |
| Negation | “but” and “besides” become `implies`, and “unperceived” is inside the predicate. The denial covers the whole opinion and not each object. |
| Modality | “repugnant” and “should exist” go into `CanExistUnperceived`. “involve a manifest contradiction” becomes a plain `not`. The notes say both. “may … perceive” is not recorded. |
| Inference markers | “For” is explained in the note on the claim. No inference is added. |
| Competing senses | “perceive” is by the understanding, by sense, or neither, in turn. Notes name this and choose by sense. The two senses of “distinct” are named too. With a separate predicate for the weaker sense, the claim would need another premise. |
| Uncertainties | The notes describe real doubts, except that the referent of “these” is not raised. |
| Editorial assumptions | One, in a module of its own and assumed by one entry. It is weaker than the claim, which entails it. |
| Additions to the cited grounds | `by_reduction` adds `some_sensible_object`, because the opinion as formalised is true if there are no sensible objects. The model added it. |
| Invented premises | None. The two readings that carry weight, of “distinct” and of combinations, are in notes and not hidden. |

## Reconstruction

The model supplied everything. The reviewer supplied nothing.

| Item | Group | Reason |
| - | - | - |
| `objects_are_sensed` | Cited words | The first question. |
| `only_ideas_sensed` | Cited words | The second question. |
| `ideas_not_unperceived` | Cited words | The third question. |
| `some_sensible_object` | **Editorial assumption**, added by the translator | The opinion is about “all sensible objects”. Without one, the opinion as formalised is true. |
| Steps of `by_reduction` | Supplied steps, by the translator | Take a sensible object. By the premises it cannot exist unperceived, and by the opinion it can. |
| `no_sensible_objects` | Countermodel, by the translator | One thing, which is not a sensible object. |

## Repairs

None. See [`edits.md`](edits.md).

## Was the first attempt faithful?

Yes. The premises, the speaker and the direction of support match the passage, and the notes give the main choices. The conclusion is weaker than “a manifest contradiction”, which the logic cannot express and the notes say.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 1 | `Thing` |
| Subjects | 0 | none |
| Primitives | 4 | `SensibleObject`, `PerceivedBySense`, `OurIdeas`, `CanExistUnperceived` |
| Definitions | 0 | none |
| Library senses used | 0 | none |

The original has the same.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `some_sensible_object` | The translator | `opinion_is_contradictory` | No. The claim entails it, but it does not entail the claim. |

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “involve a manifest contradiction” | The opinion is only denied. That it contradicts itself is not said. | possibility or necessity | the translator |
| “plainly repugnant that any one of these … should exist unperceived” | The impossibility is inside one predicate, with no link to whether a thing is in fact perceived. | possibility or necessity | the translator |
| “OUR OWN IDEAS OR SENSATIONS” | One predicate stands for both. | alternatives | the translator |
| “any one of these, or any combination of them” | A combination is not told apart from its parts, so nothing says why what holds of ideas holds of combinations. | other: parts and wholes | the translator for the single predicate, the reviewer for the missing link |
| “OUR OWN” | Whose ideas they are. | other: possession | the translator |

## Missing rules

The translator says that no rule introduces `every`. It names a stronger conclusion that it left out for this reason: no sensible object can exist unperceived. The claim as recorded needs no other rule.

The reviewer adds that the same thought can be written without `every`, as `not (some x: Thing, SensibleObject(x) and CanExistUnperceived(x))`. In a trial that is not saved, `verify` accepted a derivation of this from the three premises alone, by the enabled rules.

## Remaining doubts

- **Which conclusion?** The formula denies that all sensible objects can exist unperceived. The third question speaks of “any one of these”, so the passage may mean that none can. Then the claim follows without the commitment, as [above](#missing-rules). Both readings are faithful to “it”, the opinion, so nothing was changed. The leap in `AsWritten` is relative to the first reading.
- **Is a sensible object presupposed?** “the fore-mentioned objects” are “the things we perceive by sense” in Berkeley's own voice. That suggests that there are some. He does not assert it, so it stays a commitment.
- **“Distinct from their being perceived”.** This is read as being able to exist unperceived. If it means only that existing and being perceived are two things, a further premise is needed.
- **“these”.** It is read as our ideas or sensations. If it means the objects, the third question speaks about them directly, and the second may be its reason.
- **Combinations.** The second question speaks of ideas or sensations, and only the third of combinations. The predicate allows both in `only_ideas_sensed`. That a house is a combination of ideas is not said.
- **The reviewer.** The translator and the reviewer are both Claude models and may share a blind spot.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/principles-b/reviewed/Berkeley.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/principles-b/reviewed/Berkeley.WithSensibleObject.hn -I library
```

The output is saved in `reviewed/` as `AsWritten.report.json` and `WithSensibleObject.report.json`.
