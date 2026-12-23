# Edits to `utilitarianism-a`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `desire_is_evidence` | `unwarranted_in_scope` | `desire_differs` `accepted` |
| `AsWritten` | `passed` | `resolved` | `each_own_good` | `unwarranted_in_scope` | `desired_not_good` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `each_but_not_all` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_is_end` | `unwarranted_in_scope` | `good_but_no_end` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_is_criterion` | `unwarranted_in_scope` | `end_but_no_criterion` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `desire_is_evidence` | `verified` | `by_analogy` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `each_own_good` | `verified` | `by_desire` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `still_not_all` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_is_end` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_is_criterion` | `unresolved` | none |
| `WithAllAdditions` | `passed` | `resolved` | `desire_is_evidence` | `verified` | `by_analogy` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `each_own_good` | `verified` | `by_desire` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `general_good` | `verified` | `by_adding_up` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `happiness_is_end` | `verified` | `by_title` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `happiness_is_criterion` | `verified` | `by_rule` `accepted` |

There were no diagnostics and no rejected evidence. `happiness_is_end` and `happiness_is_criterion` are `unresolved` in `OwnGoodGranted`, because that entry offers no evidence for them. The translator expected this.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `desire_is_evidence` | `unwarranted_in_scope` | `desire_differs` `accepted` |
| `AsWritten` | `passed` | `resolved` | `each_own_good` | `unwarranted_in_scope` | `desired_not_good` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `each_but_not_all` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_is_end` | `unwarranted_in_scope` | `good_but_no_end` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_is_criterion` | `unwarranted_in_scope` | `end_but_no_criterion` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `desire_is_evidence` | `verified` | `by_analogy` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `each_own_good` | `verified` | `by_desire` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `still_not_all` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_is_end` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_is_criterion` | `unresolved` | none |
| `WithAllAdditions` | `passed` | `resolved` | `desire_is_evidence` | `verified` | `by_analogy` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `each_own_good` | `verified` | `by_desire` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `general_good` | `verified` | `by_adding_up` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `happiness_is_end` | `verified` | `by_title` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `happiness_is_criterion` | `verified` | `by_rule` `accepted` |

The same, because nothing was changed. There are no diagnostics and no rejected evidence. `happiness_is_end` and `happiness_is_criterion` are still `unresolved` in `OwnGoodGranted`.

## Changes

There were none. The review found no fault. Other faithful readings are under [Remaining doubts](review.md#remaining-doubts).

| Declaration | Kind | Fault | Original | Reviewed | Reason |
| - | - | - | - | - | - |

| Kind | Changes | Faults |
| - | - | - |
| quotation | 0 | 0 |
| syntax | 0 | 0 |
| meaning | 0 | 0 |
| grounds | 0 | 0 |
| evidence | 0 | 0 |
| commitment | 0 | 0 |
| settings | 0 | 0 |
| note | 0 | 0 |

## Who supplied what

| Item | Kept from the model | Changed by the reviewer | Added by the reviewer | Removed by the reviewer |
| - | - | - | - | - |
| Senses | 26 | 0 | 0 | 0 |
| Premises | 5 | 0 | 0 | 0 |
| Claims | 5 | 0 | 0 | 0 |
| Commitments | 5 | 0 | 0 | 0 |
| Derivations | 7 | 0 | 0 | 0 |
| Proof steps | 32 | 0 | 0 | 0 |
| Countermodels | 6 | 0 | 0 | 0 |
| Countermodel facts | 27 | 0 | 0 | 0 |
| Entry settings | 49 | 0 | 0 | 0 |

- **Commitments, by the model:** `analogy_carries`, `desire_yields_good`, `goods_add_up`, `goods_give_title`, `ends_are_criteria`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `seen`, `heard`, `both`, `carries`, `desired` in `OwnGoodGranted.by_analogy`; `principle`, `wanted`, `both`, `yields`, `own` in `OwnGoodGranted.by_desire`; `seen`, `heard`, `both`, `carries`, `desired` in `WithAllAdditions.by_analogy`; `principle`, `wanted`, `both`, `yields`, `own` in `WithAllAdditions.by_desire`; `own`, `adding`, `all` in `WithAllAdditions.by_adding_up`; `own`, `all`, `both`, `title`, `is_end` in `WithAllAdditions.by_title`; `rule`, `if_end`, `is_end`, `is_criterion` in `WithAllAdditions.by_rule`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/utilitarianism-a
hermeneia check-sources $d/original/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Mill.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Mill.OwnGoodGranted.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/OwnGoodGranted.check.json -
hermeneia verify $d/original/Mill.OwnGoodGranted.hn -I library | diff $d/original/OwnGoodGranted.report.json -
hermeneia check-sources $d/original/Mill.WithAllAdditions.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/WithAllAdditions.check.json -
hermeneia verify $d/original/Mill.WithAllAdditions.hn -I library | diff $d/original/WithAllAdditions.report.json -
hermeneia check-sources $d/reviewed/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Mill.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Mill.OwnGoodGranted.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/OwnGoodGranted.check.json -
hermeneia verify $d/reviewed/Mill.OwnGoodGranted.hn -I library | diff $d/reviewed/OwnGoodGranted.report.json -
hermeneia check-sources $d/reviewed/Mill.WithAllAdditions.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/WithAllAdditions.check.json -
hermeneia verify $d/reviewed/Mill.WithAllAdditions.hn -I library | diff $d/reviewed/WithAllAdditions.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
