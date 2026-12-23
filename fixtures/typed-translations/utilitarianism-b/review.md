# Review of `utilitarianism-b`

- Passage: [`passage.txt`](../../blind-trial/utilitarianism/passage.txt), John Stuart Mill, *Utilitarianism*, seventh edition, chapter IV, third paragraph
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given [`message.md`](../../blind-trial/utilitarianism/message.md)
- Reviewed program: [`reviewed/`](reviewed), with no [changes](edits.md)
- Reviewer and date: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

**Finding:** the reconstruction follows the passage. With only the passage's premises, each of the six claims is a leap. The entry that verifies four of them does so by granting the claim about each person's own good, word for word, and three more additions. The translator says this openly.

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/utilitarianism-b/reviewed/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt
```

The same command was run for `Mill.DesireWithoutBelief.hn`, `Mill.OwnGoodGranted.hn` and `Mill.WithDesireBridge.hn`. No defects in any entry. The original and the reviewed version are the same.

## Declarations

Every row passed the source check. The verdicts are those of `AsWritten`.

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `sight_only_proof` | “The only proof capable of being given that an object is visible, is that people actually see it.” | A thing is proved visible if, and only if, it is seen. | Faithful. A note explains both directions. |
| `hearing_only_proof` | “The only proof that a sound is audible, is that people hear it” | A thing is proved audible if, and only if, it is heard. | Faithful. It covers all things, not only sounds, which changes nothing here. |
| `desire_only_evidence` | “In like manner, I apprehend, the sole evidence it is possible to produce that anything is desirable, is that people do actually desire it.” | There is evidence that a thing is desirable if, and only if, some person desires it. | Faithful. `unwarranted_in_scope`. Whether it is a claim or a premise is [in doubt](#remaining-doubts). |
| `end_must_be_acknowledged` | “If the end … were not … acknowledged to be an end, nothing could ever convince any person that it was so.” | If the general happiness is not acknowledged as an end, no person could be convinced that it is one. | Faithful in direction and denials. The hypothetical is weakened. |
| `each_desires_own` | “each person, so far as he believes it to be attainable, desires his own happiness” and “This, however, being a fact” | Every person desires whatever is their happiness, if they believe it attainable. | Faithful. A note names the other reading, a matter of degree. |
| `general_desirable` | “No reason can be given why the general happiness is desirable” | The general happiness is desirable. | Faithful to the whole sentence. The quotation stops before “except”, and alone it says something else. The note explains this. `unwarranted_in_scope`. |
| `own_good` | “that happiness is a good” and “that each person's happiness is a good to that person” | Whatever is a person's happiness is a good to that person. | Faithful. Mill says that there is proof of this, and the note says that the claim records only what is proved. `unwarranted_in_scope`. |
| `general_good` | “and the general happiness, therefore, a good to the aggregate of all persons.” | The general happiness is a good to the aggregate. | Faithful. `unwarranted_in_scope`. |
| `happiness_an_end` | “Happiness has made out its title as one of the ends of conduct” | The general happiness is an end of conduct. | Faithful if “Happiness” is the general happiness, as the note says. `unwarranted_in_scope`. |
| `criterion_of_morality` | “and consequently one of the criteria of morality.” | The general happiness is a criterion of morality. | Faithful. `unwarranted_in_scope`. |
| `ProvedDesirable`, `Desirable` | “is desirable” for the first, none for the second | There is evidence that a thing is desirable. A thing is desirable. | Rightly kept apart, as are the similar pairs for sight and hearing. The note gives both senses of “desirable”. |
| `Desired` | “people do actually desire it” | Some person desires the thing. | Faithful. “People” becomes at least one, and a note says so. |
| `GoodTo` | “is a good to that person” | A thing is a good to someone. | Faithful. A note says why it is not the same as `Desirable`. |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | “and so of the other sources of our experience”, “No reason … except” and “all the proof which the case admits of” have no formula. The translator lists all three. |
| Segmentation | Four premises and six claims, in the order of the passage. The three claims of sentences 6 and 7 are separate moves in the text too. |
| Referents | “it” in “believes it to be attainable” is the person's own happiness, which is right. “The end which the utilitarian doctrine proposes to itself” and the last “Happiness” are read as the general happiness, and a note says that this is a choice. The span for “the general happiness” selects the first of two occurrences, which is suitable. |
| Speaker | Mill throughout. A note records “I apprehend”. |
| Direction of relations | Correct. The person comes first in `Desires` and `BelievesAttainable`, and second in `HappinessOf` and `GoodTo`. All uses agree. |
| Direction of support | Correct. The reason after “except that” is a ground of `general_desirable`. “Therefore” and “consequently” each lead from the statement before. |
| Negation | “were not acknowledged” and “nothing could ever convince any person” are kept, with the right scope. |
| Modality | “capable of being given”, “possible to produce” and “could” are folded into the names of predicates. The translator says so. “Were not … could” becomes a material `implies`. |
| Inference markers | “In like manner”, “except that”, “This, however, being a fact”, “therefore” and “consequently” are all recorded, in `from` or in a source. |
| Competing senses | The two senses of “desirable” are named. `Desirable` occurs only in `general_desirable`, and no ground mentions it, so the other sense would not change that verdict. |
| Uncertainties | The notes describe real doubts. None presents a doubtful choice as certain. |
| Editorial assumptions | Six, all in `Mill.Additions` and all declared as commitments. None is hidden in a premise, definition or type. `own_good_granted` is the claim itself, and its note says so. |
| Additions to the cited grounds | Each derivation adds one commitment, and needs it. The two countermodels with `adds` show that a gap remains after the additions. |
| Invented premises | None found. |

## Reconstruction

The model supplied everything here. The reviewer supplied nothing.

| Item | Group | Reason |
| - | - | - |
| `sight_only_proof`, `hearing_only_proof` | Cited words | The two cases that “In like manner” refers to. |
| `end_must_be_acknowledged` | Cited words | A premise that no claim cites. The passage does not say what it supports. |
| `each_desires_own` | Cited words | The fact offered as the reason. |
| `attainable_believed` | **Editorial assumption**, by the translator | Removes the condition “so far as he believes it to be attainable”. |
| `desired_is_good` | **Editorial assumption**, by the translator | Leads from desire to a good. It passes over Mill's own principle about evidence. |
| `own_good_granted` | **Editorial assumption**, by the translator | Repeats `own_good`, so that the later moves can be tried. |
| `goods_add_up` | **Editorial assumption**, by the translator | Leads from the good of each to the good of the aggregate. |
| `goods_are_ends` | **Editorial assumption**, by the translator | Leads from a good to the aggregate to an end of conduct. |
| `ends_are_criteria` | **Editorial assumption**, by the translator | Leads from an end of conduct to a criterion of morality. |
| Step of `granted` | Supplied step | Repeats `own_good_granted`. |
| Steps of `by_adding_up` | Supplied steps | Follow from `own_good` and `goods_add_up`. |
| Steps of `good_is_end` | Supplied steps | Follow from `general_good` and `goods_are_ends`. |
| Steps of `end_is_criterion` | Supplied steps | Follow from `happiness_an_end` and `ends_are_criteria`. |

The eight countermodels are the model's too. Each does what its note says.

## Repairs

None. See [`edits.md`](edits.md).

## Was the first attempt faithful?

Yes. Each formula says what its words say in their sentence, the grounds point the right way, and every addition is labelled. The main choices of reading are stated in notes.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 2 | `Thing`, `Someone` |
| Subjects | 2 | `general_happiness`, `aggregate` |
| Primitives | 15 | `IsPerson`, `ProvedVisible`, `Seen`, `ProvedAudible`, `Heard`, `ProvedDesirable`, `Desirable`, `Desires`, `HappinessOf`, `BelievesAttainable`, `GoodTo`, `AcknowledgedAsEnd`, `CouldBeConvincedIsEnd`, `EndOfConduct`, `CriterionOfMorality` |
| Definitions | 1 | `Desired` |
| Library senses used | 0 | none |

The original has the same vocabulary.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `attainable_believed` | The translator | none | No |
| `desired_is_good` | The translator | none | No. It gives `own_good` only together with `attainable_believed` and `each_desires_own`. |
| `own_good_granted` | The translator | `own_good` | Yes, it is the same formula. |
| `goods_add_up` | The translator | `general_good` | Yes, once `own_good` is granted. |
| `goods_are_ends` | The translator | `happiness_an_end` | Not by itself. Once `general_good` is granted, it gives the claim at once, and it covers every good to the aggregate. |
| `ends_are_criteria` | The translator | `criterion_of_morality` | Not by itself. Once `happiness_an_end` is granted, it gives the claim at once, and it covers every end of conduct. |

The later claims also rest on the commitments of the earlier ones. `criterion_of_morality` rests on the last four.

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “capable of being given”, “it is possible to produce”, “could ever convince” | What can be proved or brought about is hidden in the names of predicates. | possibility or necessity | the translator |
| “all the proof which the case admits of, but all which it is possible to require” | That the proof is complete, and that no more can be asked. The formula states only what is proved. | possibility or necessity | the translator |
| “If the end … were not … acknowledged to be an end, nothing could ever convince any person” | The formula is true whenever the end is acknowledged, whatever would have happened otherwise. | hypothetical | the reviewer |
| “No reason can be given why …, except that” | That there is no other reason. The formulas cannot speak about reasons. | other: a statement about reasons | the translator |
| “and so of the other sources of our experience” | A generalisation over senses, and over what each one proves. | other: generalising over predicates | the translator |
| “In like manner” | The comparison. `from` cites the two cases, but no formula says that desire is like sight. | other: analogy | the translator |
| “so far as he believes it to be attainable” | A possible matter of degree. | other: degree | the translator |
| “people actually see it”, “people do actually desire it” | The plural. One person is enough for `Desired`, and `Seen` and `Heard` name nobody. | number | the translator, for `Desired` |
| “his own happiness” | That each person has a happiness, and only one. `HappinessOf` allows none or several. | identity | the reviewer |
| “the general happiness”, “the aggregate of all persons” | That the first has to do with the happiness of each, and that the second consists of all persons. No formula links them, except the condition in `goods_add_up`. | other: whole and parts | the reviewer |

## Missing rules

- **Proving an “every” and proving an “implies”.** The translator says that `own_good` needs both in `WithDesireBridge`. This is right: the claim follows in ordinary first-order logic from `each_desires_own`, `attainable_believed` and `desired_is_good`, but none of the eight rules can end in a new `every` or `implies`.

## Remaining doubts

- **Is `desire_only_evidence` a claim?** “In like manner” may give a reason or only introduce a third case. If it is a premise, its leap is no criticism of Mill. The note gives both readings.
- **The quotation of `general_desirable`.** It ends before “except that”, so the quoted words alone seem to deny that there is a reason. The words are exact and the note completes them, so nothing was changed. The whole sentence, or only “the general happiness is desirable”, would be clearer.
- **Should `general_desirable` cite the principle about evidence?** It is cited for `own_good` and not here, although sentence 5 seems to apply it. Citing it would not close the gap, because evidence is not connected with `Desirable`.
- **Grounds of `general_good`.** “Therefore” points to `own_good`. That `each_desires_own` is cited too rests on “This, however, being a fact”, which may cover both halves of the sentence. The note does not explain it. The countermodel makes both true, so the verdict does not depend on it.
- **What is `general_desirable` for?** No later claim cites it. Mill may mean “desirable” and “a good” as one idea, and a note leaves that open.
- **“Happiness” in the last sentence.** It may be happiness of any kind. Then the last two claims would need other formulas.
- **The bridge from desire.** `desired_is_good` goes from desire to a good without using the principle about evidence. The translator says so. A bridge from evidence of desirability to a good would stay closer to Mill's route.
- **The reviewer.** The translator and the reviewer are both Claude models and may share a blind spot. This passage is famous, and the reviewer already knew objections to it.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/utilitarianism-b/reviewed/Mill.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/utilitarianism-b/reviewed/Mill.DesireWithoutBelief.hn -I library
hermeneia verify fixtures/typed-translations/utilitarianism-b/reviewed/Mill.OwnGoodGranted.hn -I library
hermeneia verify fixtures/typed-translations/utilitarianism-b/reviewed/Mill.WithDesireBridge.hn -I library
```

The output is saved in `reviewed/`, as `AsWritten.report.json` and so on.
