# Review of the second attempt at Marcus Aurelius, *Thoughts* IV.4

- Passage: [`passage.txt`](../../blind-trial/thoughts/passage.txt), Marcus Aurelius, *Thoughts*, book IV, section 4, tr. George Long ([source](../../blind-trial/thoughts/source.md))
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given [`message.md`](../../blind-trial/thoughts/message.md)
- Reviewed program: [`reviewed/`](reviewed), the same as the original ([edits](edits.md))
- Reviewer and date: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

**Finding:** no faults. The chain of conditionals gives a world state only if our intellectual part is common, which the passage puts under an “if”. The later claim, that our faculties come from that state, needs additions about sources. Its proof does not use the chain at all.

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/thoughts-b/reviewed/Marcus.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-b/reviewed/Marcus.SeparateFaculties.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-b/reviewed/Marcus.WithAdditions.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
```

No defects in any entry, in the original or the reviewed version. Five short quotations occur more than once: “we”, “common”, “law”, “members” and “political community”. Each span selects a suitable occurrence.

## Declarations

Every quotation passed the source check. The verdicts are in [`edits.md`](edits.md).

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `reason_common_if_intellect` | “If our intellectual part is common, the reason also, in respect of which we are rational beings, is common” | If the intellect is common, reason is common. | Faithful. |
| `command_common_if_reason` | “if this is so, common also is the reason which commands us what to do, and what not to do” | If reason is common, the commanding reason is common. | Faithful. “this” is the statement just before. |
| `law_if_command` | “if this is so, there is a common law also” | If the commanding reason is common, something is a law and is common. | Faithful. |
| `citizens_if_law` | “if this is so, we are fellow-citizens” | If something is a law and is common, mankind is a body of fellow-citizens. | Faithful. |
| `members_if_citizens` | “if this is so, we are members of some political community” | If mankind is a body of fellow-citizens, there is a political community of which mankind is a member. | Faithful, with mankind taken as one body. See [Remaining doubts](#remaining-doubts). |
| `no_other_community` | “For of what other common political community will any one say that the whole human race are members?” | Every political community of which mankind is a member is the world. | Faithful to the denial that the question implies. A note says that it is a question. |
| `world_if_members` | “if this is so, the world is in a manner a state” | If mankind is a member of some political community, something is the world and is a political community. | Faithful, except for “in a manner”. |
| `world_is_state` | “the world is in a manner a state” | Something is the world and is a political community. | The quoted words stand under an “if”, and the formula does not. The note says so. The passage does rely on it outright, in “from this common political community”. |
| `earthly_from_earth` | “my earthly part is a portion given to me from certain earth” | The earthly part comes from something that is earth. | Faithful. “a portion given to me” is reduced to coming from. |
| `watery_from_element` | “that which is watery from another element” | The watery part comes from something that is an element. | Faithful, but “another” is lost. |
| `nothing_from_nothing` | “nothing comes out of that which is nothing” | Whatever arises comes from something. | Faithful. It does not say that any given thing arises, and a note says so. |
| `nothing_to_nothing` | “nothing also returns to non-existence” | There is nothing that returns to nothing. | Faithful. No claim uses it. |
| `fiery_has_source` | “that which is hot and fiery from some peculiar source” | The fiery part comes from something. | Faithful, but “peculiar” is lost. |
| `intellect_has_source` | “so also the intellectual part comes from some source” | The intellect comes from something. | Faithful. |
| `no_other_source` | “or whence do they come?” | Whatever the intellect, reason or the capacity for law comes from is the world and a political community. | A strong but fair reading of the question. The note says that it is nearly as strong as the claim. |
| `faculties_from_state` | “And from thence, from this common political community, comes also our very intellectual faculty and reasoning faculty and our capacity for law” | One thing is the world and a political community, and the intellect, reason and the capacity for law all come from it. | Faithful. |
| `Arises` | “comes out of” | Something comes to be. | The quoted words name an origin, and the predicate leaves it out. That is needed to state the principle, and the note is clear. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | No statement is missing. The chain as a whole, from a common intellect to a world state, is not declared as a claim. The reply says so and why. |
| Segmentation | One premise for each link of the chain, and one for each bodily part, except that the fiery part is a claim. No fault. |
| Referents | “this” is right in each link. “we” and “the whole human race” are read as the same, with a note. “they” is the three faculties. |
| Speaker | Marcus throughout. Both questions are premises, and their notes say that they are rhetorical. The opening supposition is not a premise. |
| Direction of relations | Right in `MemberOf(member, community)` and `ComesFrom(x, origin)`. Each conditional goes the way of its words. |
| Direction of support | Right. “For of what other” supports the last link. “For as my earthly part” supports the origin of the faculties, through the claim that the intellect has a source. |
| Negation | Both uses of “nothing” are kept, with the right scope. The denials in the questions are written as universal conditionals. |
| Modality | “in a manner” is left out, and the note on `world_is_state` says so. That the faculties can come from nowhere else becomes a fact about where they do come from, as the reply says. Each “if” is a material `implies`. |
| Inference markers | “if this is so”, both uses of “For”, “for” in the parenthesis and “so also” are all recorded. |
| Competing senses | “common” has one sense throughout, shared by all of us. “state” and “political community” are one predicate, with a note. The two kinds of reason are kept apart, as the passage needs. |
| Uncertainties | The notes describe real doubts: the “if”, the questions, the parenthesis and the likeness. |
| Editorial assumptions | Four, all in `Marcus.Additions`, with notes that say how much each does. None is hidden in a premise, sense or type. |
| Additions to the cited grounds | Each derivation adds one commitment, and [needs it](#changed-assumptions). The countermodel `reason_unsourced` adds other premises and commitments, so that it shows a gap even with them. |
| Invented premises | None. |

## Reconstruction

The model supplied everything. The reviewer supplied nothing.

| Item | Group | Reason |
| - | - | - |
| The five links, `reason_common_if_intellect` to `members_if_citizens` | Cited words | The passage states each one. |
| `no_other_community`, `no_other_source` | Cited words | What the two questions imply. |
| `earthly_from_earth`, `watery_from_element`, `nothing_from_nothing`, `nothing_to_nothing` | Cited words | The passage states each one. |
| `intellect_is_common` | **Editorial assumption**, by the translator | The passage only supposes it. |
| `fiery_arises`, `intellect_arises` | **Editorial assumptions**, by the translator | The principle speaks only of what comes to be. |
| `faculties_share_source` | **Editorial assumption**, by the translator | The passage argues for a source of the intellect only. |
| Steps of `by_chain` | Supplied steps, by the translator | They follow the links in order, then use `no_other_community`. |
| Steps of `fire_by_principle` and `mind_by_principle` | Supplied steps, by the translator | They apply the principle to one part. The second does not use the bodily parts. |
| Steps of `by_common_source` | Supplied steps, by the translator | They follow from a source of the intellect, `no_other_source` and the shared source. They do not use `world_is_state`. |

**The first half of the passage does no work in the second.** `world_is_state` is a cited ground of `faculties_from_state`, but `no_other_source` already says that any source is the world community. So the verified claim does not rest on the chain, or on `intellect_is_common`. The reply says that the derivation does not use this ground. The modules do not.

## Was the first attempt faithful?

Yes. Each formula says what its words say, or a note or this review names a loss that changes no verdict. What the passage does not state is declared as a commitment.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 1 | `Thing` |
| Subjects | 8 | `mankind`, `intellect`, `reason`, `command_reason`, `law_capacity`, `earthly_part`, `watery_part`, `fiery_part` |
| Primitives | 11 | `Common`, `Law`, `FellowCitizens`, `MemberOf`, `PoliticalCommunity`, `IsTheWorld`, `ComesFrom`, `Arises`, `ReturnsToNothing`, `Earth`, `Element` |
| Definitions | 0 | none |
| Library senses used | 0 | none |

The original has the same.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `intellect_is_common` | The translator | `world_is_state` | No. It needs all five links and `no_other_community`. |
| `fiery_arises` | The translator | `fiery_has_source` | Not alone. With the cited principle it gives the claim at once. |
| `intellect_arises` | The translator | `intellect_has_source`, and through it `faculties_from_state` | Not alone. With the cited principle it gives the claim at once, so the likeness is not needed. |
| `faculties_share_source` | The translator | `faculties_from_state` | No. It supplies the parts about reason and the capacity for law, but not that there is a source or that it is the world. |

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “the world” | That a community **is** the world. It becomes a predicate. | identity | the translator |
| “the world” | That there is only one. | number | the translator |
| “or whence do they come?” | That they could come from nowhere else. | possibility or necessity | the translator |
| “in a manner a state” | The qualification. | other: a hedge | the translator |
| “For as my earthly part … so also the intellectual part” | The likeness as a reason. The bodily parts are cited, but nothing can use them. | other: argument from likeness | the translator |
| “if this is so” | The connection between condition and result. `nothing_shared` makes every link true only because its condition is false. | hypothetical | the reviewer |
| “another element” | That it is not the earth. | identity | the reviewer |
| “some peculiar source” | That the source is special to the fiery part. | other: a qualification | the reviewer |
| “a portion given to me” | That the part is a share, and that it was given. | other: detail of a relation | the reviewer |

## Missing rules

- **Conditional proof**, for `world_if_members`. The translator says so, and the review agrees. The claim follows from its ground in ordinary classical logic, so there is no countermodel either. The translator left out a claim for the whole chain for the same reason.
- **Argument from likeness**, for `intellect_has_source`. The translator says that “as … so also” has no rule of its own. This is not a rule of classical logic.

## Repairs

None.

## Remaining doubts

- **Is the world state claimed outright?** `world_is_state` quotes words that stand under “if this is so”. “from this common political community” would support the formula better. The note already points to those words, so the quotation stays.
- **Do “we” belong as one body?** The formula has one community for all of mankind. “we are members of some political community” could also mean that each of us belongs to one or another. Then the step to a single community would need a reason of its own. The note on `mankind` declares the collective reading, but not this effect.
- **Whose intellect?** The first half speaks of our common intellectual part, and the second compares “the intellectual part” with “my earthly part”. One subject stands for both.
- **What does the parenthesis support?** It is cited for the fiery part and for the intellect. It could support all the bodily parts. If the fiery clause were only a premise, `fiery_has_source` would be no gap. The reply gives the first of these doubts.
- **How much does “or whence do they come?” say?** If it is only a challenge, `no_other_source` is not a ground, and `faculties_from_state` has no proof here. The reply says this too.
- **The reviewer.** The translator and the reviewer are both Claude models and may share a blind spot.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/thoughts-b/reviewed/Marcus.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-b/reviewed/Marcus.SeparateFaculties.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-b/reviewed/Marcus.WithAdditions.hn -I library
```

The output is saved in `reviewed/` as `AsWritten.report.json`, `SeparateFaculties.report.json` and `WithAdditions.report.json`.
