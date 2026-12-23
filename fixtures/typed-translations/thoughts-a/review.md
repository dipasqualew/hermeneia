# Review of the typed *Thoughts* IV.4 reconstruction, attempt A

- Passage: [`passage.txt`](../../blind-trial/thoughts/passage.txt), Marcus Aurelius, *Thoughts*, book IV, section 4, whole, tr. George Long
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given the packet in [`message.md`](../../blind-trial/thoughts/message.md)
- Reviewed program: [`reviewed/`](reviewed), with the changes in [`edits.md`](edits.md)
- Reviewer and date: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

This follows [the guide](../../../docs/translation-review.md).

**Finding:** every quotation was exact and every piece of evidence was accepted, but the last conditional of the chain was missing. Its words were quoted for another conditional. So the first attempt reported that the chain does not follow from what the text says, although the six conditionals of the text do give it. The gap is in the last conditional itself, and the reviewed version puts it there.

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithCommonIntellect.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithCommonIntellectAndState.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithSources.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
hermeneia check-sources fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithStateBridge.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt
```

No defects in the five entries, in the original or the reviewed version.

## Declarations

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `intellect_to_reason` | “If our intellectual part is common, the reason also … is common” | If the intellectual part is common, the reasoning faculty is common. | Faithful. Only the conditional is asserted. |
| `reason_to_command` | “if this is so, common also is the reason which commands us” | If the reasoning faculty is common, the commanding reason is common. | Faithful. |
| `command_to_law` | “if this is so, there is a common law also” | If the commanding reason is common, some law is common. | Faithful. |
| `law_to_citizens` | “if this is so, we are fellow-citizens” | If some law is common, everyone is a fellow-citizen of everyone. | Faithful. It includes each person with himself, and a note says so. |
| `citizens_to_members` | “if this is so, we are members of some political community” | If all are fellow-citizens, some one political community has everyone as a member. | A faithful reading. The note names the other one. |
| `no_other_community` | “For of what other common political community will any one say that the whole human race are members?” | Any political community that has everyone as a member is the world. | Faithful to the expected answer. It does not say that the world is such a community. |
| `members_to_state` | “if this is so, the world is in a manner a state” | If some political community has everyone as a member, the world is in a manner a state. | **Missing in the original.** Added by the reviewer. |
| `chain` | “If our intellectual part is common”; “the world is in a manner a state” | If the intellectual part is common, the world is in a manner a state. | The formula is a faithful summary of the whole chain. **The original quoted “if this is so” for it, where “this” is our membership, and did not cite the last conditional.** |
| `world_is_state` | “the world is in a manner a state” | The world is in a manner a state. | Faithful as a reading of what the third sentence takes for granted. **The original did not cite the last conditional.** |
| `earthly_from_earth` | “my earthly part is a portion given to me from certain earth” | The earthly part comes from some earth. | Faithful. “Portion” and “given” are lost, and a note says so. |
| `watery_from_element` | “that which is watery from another element” | The watery part comes from some element that is not earth. | Faithful. |
| `fiery_from_source` | “that which is hot and fiery from some peculiar source” | The fiery part comes from some source that is peculiar to it. | Faithful. |
| `nothing_from_nothing` | “nothing comes out of that which is nothing” | Nothing comes from a thing that is nothing. | Faithful to the wording. The note names the stronger sense. |
| `nothing_to_nothing` | “nothing also returns to non-existence” | Nothing returns to a thing that is nothing. | Faithful. No claim uses it. |
| `intellect_has_source` | “so also the intellectual part comes from some source.” | The intellectual part comes from something. | Faithful. |
| `faculties_from_community` | “from this common political community, comes also our very intellectual faculty and reasoning faculty and our capacity for law” | Some political community has everyone as a member, and all three faculties come from it. | Faithful. The formula does not say that this community is the world. |
| `Common` | “common” | One predicate for every use. | Faithful. A note names both senses. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | **The last conditional, “if this is so, the world is in a manner a state”, was not recorded.** The source check passed, because its words were quoted for `chain`. “Or whence do they come?” has no formula of its own, and a note explains why. |
| Segmentation | One premise for each of the first five conditionals. The sixth was merged into the summary of the whole chain. |
| Referents | A note says that “this” is the consequent of the step just before. `chain` broke that rule for the last “this”. “We” is read as the whole human race, with a note. |
| Speaker | Marcus throughout. The rhetorical question is declared as a premise, with its expected answer, because “For” offers it as a reason. A note says so. |
| Direction of relations | `MemberOf` and `ComesFrom` have their arguments in the right places. Every conditional goes the way of its words. |
| Direction of support | Each “For” points from the later sentence to the earlier claim, as it should. In the reviewed version the first one supports the last conditional, which is what it follows. |
| Negation | “Nothing comes” and “nothing returns” are kept. “Another” becomes `not Earth`. |
| Modality | “In a manner” is kept inside a predicate. “Will any one say” becomes what is so, and a note says that. |
| Inference markers | Both sentences with “For”, the “for” in the parenthesis and “as … so also” are explained in notes. |
| Competing senses | `Common` can mean shared as one thing or alike in each. One predicate is used, with a note. `PoliticalCommunity` and `InAMannerAState` are kept apart, and the notes say that the gap between them depends on it. |
| Uncertainties | The notes describe real doubts. One was wrong: the countermodel `community_but_no_state` said that every step of the chain holds, but the last conditional is false in it. |
| Editorial assumptions | Three, all declared as commitments in a module of their own. `everything_has_source` is stronger than the claim that it serves, and its note says so. |
| Additions to the cited grounds | `down_the_chain` adds `intellect_is_common`, to drop the first “if”, and `community_is_state`, to reach the word “state”. `by_general_rule` adds `everything_has_source`. All are by the translator. The reviewer's `through_last_link` adds `intellect_is_common`. |
| Invented premises | None. No premise, sense or note says more than the text without telling the reader. |

The omission changed a verdict. In the original, `chain` was `unwarranted_in_scope`, by a countermodel in which the omitted conditional is false.

## Reconstruction

| Item | Group | Reason |
| - | - | - |
| The five premises from `intellect_to_reason` to `citizens_to_members` | Cited words | The first five conditionals of the chain. |
| `no_other_community` | Cited words | The answer that the rhetorical question expects. |
| `members_to_state` | Cited words | The sixth conditional. A claim, because “For” gives a reason for it. Formula by the reviewer. |
| `earthly_from_earth`, `watery_from_element`, `fiery_from_source` | Cited words | The three comparisons. |
| `nothing_from_nothing`, `nothing_to_nothing` | Cited words | The parenthesis. |
| `intellect_is_common` | **Editorial assumption**, by the translator | The passage only supposes it. |
| `community_is_state` | **Editorial assumption**, by the translator | The passage never says why a community is a state. |
| `everything_has_source` | **Editorial assumption**, by the translator | A stronger reading of the parenthesis. |
| Steps of `down_the_chain` | Supplied steps, by the translator | They follow the first five conditionals to a community of all, which is the world, and then use `community_is_state`. |
| Steps of `by_general_rule` | Supplied steps, by the translator | They apply the general rule to the intellectual part. |
| Steps of `through_last_link` | Supplied steps, by the reviewer | They follow all six conditionals. The derivation waits, because the sixth is not verified. |

## Repairs

One fault, which touches three claims and their evidence. The full table is in [`edits.md`](edits.md).

| Declaration | Original | Reviewed | Reason |
| - | - | - | - |
| `Argument.members_to_state` | none | The last conditional, as a claim from `no_other_community` | The passage states it. |
| `Argument.chain` | Did not cite the last conditional, and quoted its “if this is so” | Cites it, and quotes only the result | The six conditionals are the grounds that the text gives for the whole. |
| `Argument.world_is_state` | Did not cite the last conditional | Cites it | The same. |
| `AsWritten.community_but_no_state` | Against `chain` | Against `members_to_state`, with the same facts | It makes the last conditional false, not the chain of six. |
| `WithCommonIntellect.still_no_state` | Against `world_is_state` | Against `members_to_state`, with the same facts | The same. |
| `WithCommonIntellect.through_last_link` | none | A derivation that waits for `members_to_state` | Shows that the last conditional is all that is open there. |

## Was the first attempt faithful?

In part. Every formula is a fair rendering of some words, but the last conditional of the chain was left out, and two claims were judged without it.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 2 | `Human`, `Thing` |
| Subjects | 7 | `intellectual_part`, `reasoning_faculty`, `commanding_reason`, `capacity_for_law`, `earthly_part`, `watery_part`, `fiery_part` |
| Primitives | 13 | `Common`, `Law`, `FellowCitizens`, `PoliticalCommunity`, `MemberOf`, `World`, `InAMannerAState`, `ComesFrom`, `Earth`, `Element`, `PeculiarTo`, `IsNothing`, `ReturnsTo` |
| Definitions | 0 | none |
| Library senses used | 0 | none |

The original has the same vocabulary.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `intellect_is_common` | The translator | `world_is_state` | No. |
| `community_is_state` | The translator | `world_is_state` | No. It needs a community of all, which the chain has to supply. |
| `everything_has_source` | The translator | `intellect_has_source` | Yes, stronger. The claim is one instance of it. |

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “if this is so” | The link between condition and result. `implies` is true whenever the condition is false, and `nothing_common` uses that. | hypothetical | the reviewer |
| “of what other common political community” | “Other” becomes the predicate `World`. | identity | the translator |
| “the world” | That there is only one. | number | the translator |
| “we are fellow-citizens” | That the two people are distinct. | identity | the translator |
| “will any one say” | What people would say becomes what is so. | other: speech | the translator |
| “a portion given to me from” | The ideas of a part and of a gift. | other: content of a relation | the translator |
| “For as … so also” | The force of the analogy. The likeness between the parts has no formula. | other: analogy | the translator |
| “or whence do they come?” | The challenge to name another source. | other: question | the translator |
| “which commands us what to do, and what not to do” | The commanding is only in the name of a subject, so nothing links it to law. | other: content of a name | the reviewer |

## Missing rules

- **A rule that concludes a conditional from a supposition.** The translator says that `chain` needs it. In the reviewed version `chain` follows in meaning from the six conditionals, and is `unresolved` in every entry for want of this rule. `members_to_state` needs it too, once `community_is_state` is assumed.
- **Double negation elimination.** The translator says that the form “there is no other” of `no_other_community` would need it. The form that was chosen does not.

## Remaining doubts

- **Is the last conditional a claim or a premise?** “For” gives a reason for it, so it is a claim here. As a premise it would verify `world_is_state` with `intellect_is_common` alone, and no gap between community and state would appear.
- **What does the first “For” support?** The last conditional is the nearest. It could also support the whole chain. `chain` and `world_is_state` therefore still cite `no_other_community`, as in the original, and `down_the_chain` uses it.
- **Are a political community and a state two things?** If they are one, the last conditional follows in meaning from its reason. The translator's choice to separate them is faithful to the two words.
- **Is the world as a state asserted?** The chain is conditional throughout. The third sentence speaks of “this common political community” as if it were settled, so `world_is_state` is a fair claim.
- **Which community?** `faculties_from_community` could also say that the community is the world. `no_other_community` gives that, but the claim does not cite it.
- **One community or several?** “Some political community” could be a different one for each of us. A note says so.
- **The reviewer.** The translator and the reviewer are the same model, and may share a blind spot.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithCommonIntellect.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithCommonIntellectAndState.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithSources.hn -I library
hermeneia verify fixtures/typed-translations/thoughts-a/reviewed/MarcusIV4.WithStateBridge.hn -I library
```

The output is saved in `reviewed/`, as `AsWritten.report.json` and so on. The verdicts are about the formulas, not about whether Marcus was right.
