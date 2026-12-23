# Review of the typed *Utilitarianism* reconstruction, attempt A

- Passage: [`passage.txt`](../../blind-trial/utilitarianism/passage.txt), John Stuart Mill, *Utilitarianism*, chapter IV, third paragraph, seventh edition, 1879
- Original reply: [`raw_response.txt`](raw_response.txt), from the model in [`model.txt`](model.txt), given [`message.md`](../../blind-trial/utilitarianism/message.md)
- Reviewed program: [`reviewed/`](reviewed), without [changes](edits.md)
- Reviewer and date: Claude (claude-opus-5-6, a separate session that saw only this attempt), 2026-12-23. **No person has confirmed this review yet.**

**Finding:** the reconstruction follows the argument and its words. From the premises alone, none of the five claims follows. Each follows once the translator's commitments are added, and four of those five say no more than that the grounds yield the claim.

## Source check

```sh
hermeneia check-sources fixtures/typed-translations/utilitarianism-a/reviewed/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt
hermeneia check-sources fixtures/typed-translations/utilitarianism-a/reviewed/Mill.OwnGoodGranted.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt
hermeneia check-sources fixtures/typed-translations/utilitarianism-a/reviewed/Mill.WithAllAdditions.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt
```

No defects in any entry, in the original or the reviewed version. Three quotations occur twice in the passage: “the general happiness”, “each person” and “happiness is a good”. Each span selects an occurrence that fits.

## Declarations

| Declaration | Words | What the formula says | Judgement |
| - | - | - | - |
| `sight` | “The only proof capable of being given that an object is visible, is that people actually see it.” | For any object, proof can be given that it is visible if, and only if, someone sees it. | Faithful. A note explains the two directions. |
| `hearing` | “The only proof that a sound is audible, is that people hear it” | The same for sounds and hearing. | Faithful. The words after it are left out, and a note says so. |
| `desire_is_evidence` | “In like manner, I apprehend, the sole evidence it is possible to produce that anything is desirable, is that people do actually desire it.” | For anything, evidence can be produced that it is desirable if, and only if, someone desires it. | Faithful. Whether it is a claim or a premise is [in doubt](#remaining-doubts). |
| `unacknowledged_unconvincing` | “If the end which the utilitarian doctrine proposes to itself were not, in theory and in practice, acknowledged to be an end, nothing could ever convince any person that it was so.” | If that end is not acknowledged both in theory and in practice, nobody can be convinced that it is an end. | Faithful in direction and scope. The hypothetical is weakened, and a note says so. |
| `only_reason` | “No reason can be given why the general happiness is desirable, except that each person, so far as he believes it to be attainable, desires his own happiness.” | If evidence can be produced that the general happiness is desirable, then each person desires his own happiness when he believes it attainable. | Faithful but weaker than the words. They also offer the fact as a reason. A note says that this is not recorded. |
| `each_desires_own` | “each person, so far as he believes it to be attainable, desires his own happiness”, “This, however, being a fact” | Each person desires whatever is his happiness, if he believes it attainable. | Faithful. The second quotation is what makes it an assertion. |
| `each_own_good` | “each person's happiness is a good to that person”, “happiness is a good” | Whatever is a person's happiness is a good to that person. | Faithful. A note says that the condition about belief is gone. |
| `general_good` | “the general happiness, therefore, a good to the aggregate of all persons” | The general happiness is a good to the aggregate. | Faithful. |
| `happiness_is_end` | “Happiness has made out its title as one of the ends of conduct” | Happiness is an end of conduct. | Faithful. “One of” is only in a note. |
| `happiness_is_criterion` | “and consequently one of the criteria of morality” | Happiness is a criterion of morality. | Faithful. “One of” is only in a note. |
| `PeopleSee`, `PeopleHear`, `PeopleDesire` | “people actually see it”, “people hear it”, “people do actually desire it” | At least one person sees, hears or desires it. | A weak reading of “people”. Each note says so. |
| `ShownDesirable` | “the sole evidence it is possible to produce that anything is desirable” | Evidence can be produced that it is desirable. | Faithful. It is rightly kept apart from being desirable. The note names both senses of “desirable”. |
| `GoodTo` | “a good to that person”, “a good to the aggregate of all persons” | Something is a good to a person or to the aggregate. | Faithful to the wording. A note doubts that the sense is the same in both. |
| `happiness` | “Happiness” in the last sentence | One thing, not linked to the general happiness or to anyone's own. | Acceptable, and explained in a note. See [Remaining doubts](#remaining-doubts). |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | “and so of the other sources of our experience” has no formula, and a note says so. “we have not only all the proof which the case admits of, but all which it is possible to require” has none either. Only the text after the modules mentions it. |
| Segmentation | Five premises and five claims, in the order of the passage. “happiness is a good” is not a claim of its own. It is quoted for the first of the two parts that the colon introduces. |
| Referents | “it” in “believes it to be attainable” is read as his own happiness, and a note gives the other reading. “This” is the fact about desire. The repeated quotations are the right occurrences. |
| Speaker | Mill throughout. The clause about each person's desire is only mentioned in one sentence, and the next asserts it. The source lines show both. |
| Direction of relations | Right in all formulas. In `HappinessOf` the happiness comes first, and in `GoodTo` the good does. All uses agree. |
| Direction of support | `from` agrees with “In like manner”, “This, however, being a fact”, “therefore”, “has made out its title” and “consequently”. |
| Negation | “were not, in theory and in practice” denies the two together, not each. “nothing could ever convince any person” denies it of every person. Both are right. |
| Modality | “capable of being given”, “possible to produce” and “could” are inside predicates. The notes say so for most of them. The hypothetical in sentence 4 becomes a material `implies`, and a note says so. |
| Inference markers | All are recorded and explained in notes. No inference is presented that the words do not allow. |
| Competing senses | “Desirable” can mean worth desiring or able to be desired, and “people” some or most. Notes name these. The other senses would not close a gap, because no premise links evidence of being desirable with being a good. |
| Uncertainties | The notes describe real doubts. The reply said that the spans were counted by hand, and they are all right. |
| Editorial assumptions | Five commitments, in a module of their own. Four are as strong as their claims, given the grounds, and their notes say so. None is hidden in a premise, a definition or a type. |
| Additions to the cited grounds | Each derivation adds one commitment, needed because the conclusion has a predicate that its grounds do not connect. All are the translator's. |
| Invented premises | None. |

The source check passed for every declaration above. In `AsWritten` all five claims are `unwarranted_in_scope`. Neither fact decides the judgements in this review.

## Reconstruction

The model supplied everything here, and the reviewer nothing.

| Item | Group | Reason |
| - | - | - |
| `sight`, `hearing` | Cited words | What “In like manner” compares desire with. |
| `each_desires_own` | Cited words | The fact that “This” cites. |
| `unacknowledged_unconvincing`, `only_reason` | Cited words | Asserted in the passage. No claim cites them. |
| `analogy_carries` | **Editorial assumption**, by the translator | The comparison holds for desire. |
| `desire_yields_good` | **Editorial assumption**, by the translator | The principle and the fact about desire yield each person's good. |
| `goods_add_up` | **Editorial assumption**, by the translator | What holds of each yields a good to all together. |
| `goods_give_title` | **Editorial assumption**, by the translator | Being a good in both ways makes happiness an end of conduct. |
| `ends_are_criteria` | **Editorial assumption**, by the translator | Every end of conduct is a criterion of morality. |
| Steps of the derivations | Supplied steps, by the translator | They join the grounds and apply the commitment. `by_rule` first applies it to happiness. |
| The five countermodels in `AsWritten`, and `still_not_all` | Countermodels, by the translator | Each keeps the cited grounds true and the claim false. Their notes describe them correctly. |

## Repairs

None. See [`edits.md`](edits.md).

## Was the first attempt faithful?

Yes. Each formula says what its words say, or something weaker that a note declares, and each claim cites grounds that the text can be read as giving. The main thing missing from the modules is Mill's remark about how much proof can be required.

## New vocabulary

| Kind | Count | Names |
| - | - | - |
| Types | 2 | `Item`, `Party` |
| Subjects | 4 | `happiness`, `general_happiness`, `aggregate`, `utilitarian_end` |
| Primitives | 17 | `Person`, `Object`, `Sound`, `Sees`, `Hears`, `Desires`, `ShownVisible`, `ShownAudible`, `ShownDesirable`, `HappinessOf`, `BelievesAttainable`, `GoodTo`, `AcknowledgedInTheory`, `AcknowledgedInPractice`, `CanBeConvinced`, `EndOfConduct`, `CriterionOfMorality` |
| Definitions | 3 | `PeopleSee`, `PeopleHear`, `PeopleDesire` |
| Library senses used | 0 | none |

The original has the same.

## Changed assumptions

| Commitment | Added by | Needed by | As strong as the claim? |
| - | - | - | - |
| `analogy_carries` | The translator | `desire_is_evidence` | Yes, given its grounds |
| `desire_yields_good` | The translator | `each_own_good` | Yes, given its grounds |
| `goods_add_up` | The translator | `general_good` | Yes, given its ground |
| `goods_give_title` | The translator | `happiness_is_end` | Yes, given its grounds |
| `ends_are_criteria` | The translator | `happiness_is_criterion` | Stronger. It is about every end, not only happiness. |

A later claim also rests on the commitments behind the earlier claims that it cites.

## Limits of representation

| Quotation | What is lost | Sort | Noticed first by |
| - | - | - | - |
| “capable of being given”, “it is possible to produce” | The possibility is part of a predicate, so nothing can be inferred from it. | possibility or necessity | the reviewer |
| “nothing could ever convince any person” | The same. | possibility or necessity | the translator |
| “If the end … were not … acknowledged” | The formula is true whenever the end is acknowledged, whatever else would have happened. | hypothetical | the translator |
| “No reason can be given … except that” | That the fact is offered as a reason. The formula has only the exclusion. | other: giving a reason | the translator |
| “we have not only all the proof which the case admits of, but all which it is possible to require” | The standard of proof. Mill may not claim strict entailment. | other: strength of support | the translator |
| “and so of the other sources of our experience” | The extension to senses that are not named. | other: open list | the translator |
| “so far as he believes it to be attainable” | A possible degree. | other: degree | the translator |
| “people” | How many. The formula needs only one. | number | the translator |
| “one of the ends of conduct”, “one of the criteria of morality” | That there are others. | number | the translator |
| “his own happiness” | That each person has one happiness, and only one. The formula speaks of whatever is his happiness, and allows none or several. | number | the reviewer |
| “the general happiness”, “the aggregate of all persons” | How the whole is made up of the persons and their happiness. | other: parts and whole | the translator |

## Missing rules

- **Introducing `every` and `implies`**, for `each_own_good`. The translator says that `desire_yields_good` could then be divided into three separate thoughts. The reviewer agrees. The missing rules do not cause the gap: `desired_not_good` shows that the claim does not follow from its grounds.

The reviewer found no other.

## Remaining doubts

- **Is `desire_is_evidence` a claim?** “I apprehend” may only assert it, with sight and hearing as illustrations. It would then be a premise, and its leap would be no criticism of Mill. A note gives both readings, so the choice stays.
- **What supports the general good?** `general_good` cites only the clause before it, because of “therefore”. But “This, however, being a fact” may support both parts, so `each_desires_own`, `desire_is_evidence` and `only_reason` could be grounds too. In a trial copy of `each_but_not_all`, the general happiness was also shown desirable, desired by both persons and the happiness of the aggregate. The countermodel was still accepted with the grounds that the claim cites.
- **Is the fact a reason?** `only_reason` could also say that the desire of each shows the general happiness desirable. The two sentences together suggest it. This would still not reach a good, because no premise links the two.
- **What is “Happiness” in the last sentence?** It could be the general happiness. In a trial copy that made them one thing, `good_but_no_end` was still accepted.
- **“People” as one person.** One person's desire is then evidence that a thing is desirable. This is the reading that suits the step to each person's own good best. Most people desiring a thing would not follow from one person's desire for his own happiness.
- **Two open claims.** `OwnGoodGranted` has no evidence for its last two claims. The translator says so. The same claims are settled in the other two entries, so nothing was added.
- **The reviewer** is the same model as the translator, so the two may share a blind spot.

## Compiler report

```sh
hermeneia verify fixtures/typed-translations/utilitarianism-a/reviewed/Mill.AsWritten.hn -I library
hermeneia verify fixtures/typed-translations/utilitarianism-a/reviewed/Mill.OwnGoodGranted.hn -I library
hermeneia verify fixtures/typed-translations/utilitarianism-a/reviewed/Mill.WithAllAdditions.hn -I library
```

The output is saved in `reviewed/` as `AsWritten.report.json`, `OwnGoodGranted.report.json` and `WithAllAdditions.report.json`.
