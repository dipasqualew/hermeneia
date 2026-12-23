# Review of `principles-a`

- Passage: [`passage.txt`](../../blind-trial/principles/passage.txt), George Berkeley, *A Treatise Concerning the Principles of Human Knowledge*, part I, section 4, Project Gutenberg 4723 ([source](../../blind-trial/principles/source.md))
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given [`message.md`](../../blind-trial/principles/message.md)
- Reviewed program: [`reviewed/`](reviewed), the same as [`original/`](original) ([record](edits.md))
- Reviewer and date: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

**Finding:** Berkeley's three questions, read as premises, do not by themselves refute the opinion he reports. They do with three additions, which the translator declares as commitments. The formulas state the denial of the opinion, which is weaker than the “manifest contradiction” of the words.

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/principles-a/reviewed/Berkeley.WithAllAdditions.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt
```

No defects in any of the five entries, in the original or the reviewed version. Every quotation occurs once in the passage. For the other entries, put `AsWritten`, `WithoutSensingLink`, `WithoutSeparability` or `WithoutObjects` in place of `WithAllAdditions`.

## Declarations

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `objects_are_sensed` | “what are the fore-mentioned objects but the things we perceive by sense?” | Every sensible object is perceived by sense. | Faithful in direction. The words may also say the converse, and a note says that it is left out. |
| `only_ideas_perceived` | “what do we PERCEIVE BESIDES OUR OWN IDEAS OR SENSATIONS?” | Whatever is perceived is an idea or sensation. | Faithful. A note gives the looser reading, which would admit combinations. |
| `no_idea_unperceived` | “is it not plainly repugnant that any one of these, or any combination of them, should exist unperceived?” | No idea or sensation can exist unperceived. | Faithful for “any one of these”. The impossibility is inside the predicate, and a note on the predicate says so. |
| `no_combination_unperceived` | The same question | No combination of ideas can exist unperceived. | Faithful for “any combination of them”. |
| `opinion_is_contradictory` | “may, if I mistake not, perceive it to involve a manifest contradiction”, and the words of the opinion | Not every sensible object has a distinct existence. | Faithful in direction, but weaker than the words. The name says “contradictory”, the formula only that the opinion is false. The note admits this. |
| `DistinctExistence` | “have an existence, natural or real, distinct from their being perceived by the understanding” | The thing's existing is something other than its being perceived. | A possible reading. The note names the other one. |
| `Perceived` | “we PERCEIVE” | The thing is perceived, in the sense of the second question. | Rightly kept apart from `PerceivedBySense`, with the reason in a note. |
| `CanExistUnperceived` | “exist unperceived” | The thing can exist without being perceived. | Faithful. “can” comes from “repugnant”, which the quotation leaves out and the note explains. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | That the opinion prevails “STRANGELY”, and is held with “assurance and acquiescence”, has no declaration and no note. Neither is a reason in the argument, so this is not a fault. |
| Segmentation | The third question is divided into two premises. Together they say the same as the question. |
| Referents | “it” is the opinion, “fore-mentioned objects” are the sensible objects, and “these” and “them” are the ideas or sensations. All are right. |
| Speaker | The opinion is reported and rejected, and appears only inside the claim. The three questions are Berkeley's own, and each note says that it is a rhetorical question and gives the expected answer or says that he expects it to be granted. |
| Negation | “but” and “BESIDES” become universal statements, and “repugnant” a denial. The scope is right in each. |
| Inference markers | “For” introduces the questions as reasons, and the note on the claim says so. No other inference is claimed. |
| Direction of relations | Each `implies` goes from the subject of the question to what is said of it. None is reversed. |
| Direction of support | The conclusion comes first in the text and its reasons after “For”. `from` points from the claim to the reasons, which is right. |
| Modality | “repugnant” is packed into `CanExistUnperceived`. “may, if I mistake not” is dropped, and the reply says so. “involve a manifest contradiction” becomes a plain denial. |
| Competing senses | `PerceivedBySense` and `Perceived`, and `DistinctExistence` and `CanExistUnperceived`, are kept apart, with notes. With one sense for each pair, two of the three commitments would not be needed. |
| Uncertainties | The notes describe real doubts. None presents a doubtful choice as certain. |
| Editorial assumptions | Three, all in `Additions` and declared as commitments. None is as strong as the claim. No premise, note or sense hides another. |
| Additions to the cited grounds | `by_any_object` adds all three, by the model. One joins the first question to the second, one joins the opinion to the third question, and one gives an instance. A countermodel shows the gap when any one is missing. |
| Invented premises | None. |

The source check passed for every declaration above. The claim is `verified` in `WithAllAdditions` and `unwarranted_in_scope` in the other four entries.

## Reconstruction

The model supplied everything here. The reviewer supplied nothing.

| Item | Group | Reason |
| - | - | - |
| `objects_are_sensed`, `only_ideas_perceived`, `no_idea_unperceived` | Cited words | The three questions. The derivation uses each. |
| `no_combination_unperceived` | Cited words | The rest of the third question. The text cites it, so it stays in `from`, but the derivation does not use it. |
| `sensing_is_perceiving` | **Editorial assumption**, by the model | What is perceived by sense is perceived in the sense of the second question. |
| `distinct_is_separable` | **Editorial assumption**, by the model | What has a distinct existence can exist unperceived. |
| `some_sensible_object` | **Editorial assumption**, by the model | There is a sensible object. |
| Steps of `by_any_object` | Supplied steps, by the model | Suppose the opinion and take a sensible object. By the premises it cannot exist unperceived, and by the opinion it can. |
| `house_behind_ideas` | Countermodel, by the model | A house is sensed, but only an idea is perceived in the second sense. |
| `house_not_immediate` | Countermodel, by the model | The same case, with the other two commitments true. |
| `distinct_but_inseparable` | Countermodel, by the model | A house is an idea, and its existence is distinct but not separable. |
| `no_sensible_objects` | Countermodel, by the model | Without sensible objects the opinion is true for want of instances. |

## Repairs

None. See [`edits.md`](edits.md).

## Was the first attempt faithful?

Yes. Each formula says what its words say, or something weaker that a note admits, and every addition is declared as a commitment. The largest loss is that the claim denies the opinion instead of calling it contradictory.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 1 | `Thing` |
| Subjects | 0 | none |
| Primitives | 7 | `SensibleObject`, `DistinctExistence`, `PerceivedBySense`, `Perceived`, `IdeaOrSensation`, `CombinationOfIdeas`, `CanExistUnperceived` |
| Definitions | 0 | none |
| Library senses used | 0 | none |

The original has the same.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `sensing_is_perceiving` | The model | `opinion_is_contradictory` | No |
| `distinct_is_separable` | The model | `opinion_is_contradictory` | No |
| `some_sensible_object` | The model | `opinion_is_contradictory` | No |

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “involve a manifest contradiction” | That the opinion cannot be true, and that this is manifest. The claim says only that it is false. | possibility or necessity | the translator, except “manifest” |
| “plainly repugnant that any one of these … should exist unperceived” | The impossibility is a part of the predicate's name, so the logic cannot use it. Nothing links it to actually existing unperceived. | possibility or necessity | the translator, except the missing link |
| “IDEAS OR SENSATIONS” | The two are one predicate. | alternatives | the translator |
| “any one of these, or any combination of them” | The “or” is divided into two premises, without loss of content. | alternatives | the translator |
| “any combination of them” | That a combination is made of ideas. `CombinationOfIdeas` has no formal link to `IdeaOrSensation`. | other: parts and wholes | the reviewer |
| “what are the fore-mentioned objects but the things we perceive by sense?” | That the two may be the same things. Only one direction is stated. | identity | the translator |
| “OUR OWN” | Whose ideas they are. | other: possession | the translator |
| “their being perceived by the understanding” | Being perceived is not related to the perceiver, and “by the understanding” is only quoted. | other: relation to a perceiver | the reviewer, though the translator says that who “we” are is left out |
| “may, if I mistake not” | The hedge. | other: the author's reservation | the translator |

## Missing rules

None. The claim is settled in every entry with the enabled rules. The translator says that the logic has no `or` and no operator for possibility. Those are forms of statement, listed above.

## Remaining doubts

- **How many gaps are Berkeley's?** Two commitments join words that he may use in one sense: “perceive by sense” with “PERCEIVE”, and “distinct” with “unperceived”. Another faithful reading uses one predicate for each pair. The claim would then need only `some_sensible_object`. So the leap in `AsWritten` depends partly on keeping the senses apart.
- **Would a stronger claim be better?** “No sensible object has a distinct existence” would not need `some_sensible_object`. The note names this reading and prefers the denial of the opinion as reported. Both are defensible.
- **Is a sensible object an idea or a combination?** The strict second premise makes every perceived house one idea or sensation. The third question suggests that houses are combinations. With a looser second premise, `no_combination_unperceived` would do some work. The translator says this too.
- **What does the proof show?** That the opinion conflicts with the premises and three commitments. It does not show that the opinion contradicts itself.
- **The reviewer.** The translator and the reviewer are the same model, so they may share a blind spot. The reviewer also knew the work before.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/principles-a/reviewed/Berkeley.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/principles-a/reviewed/Berkeley.WithAllAdditions.hn -I library
hermeneia verify fixtures/typed-translations/principles-a/reviewed/Berkeley.WithoutObjects.hn -I library
hermeneia verify fixtures/typed-translations/principles-a/reviewed/Berkeley.WithoutSensingLink.hn -I library
hermeneia verify fixtures/typed-translations/principles-a/reviewed/Berkeley.WithoutSeparability.hn -I library
```

The output is saved in `reviewed/` as `AsWritten.report.json`, `WithAllAdditions.report.json`, `WithoutObjects.report.json`, `WithoutSensingLink.report.json` and `WithoutSeparability.report.json`.
