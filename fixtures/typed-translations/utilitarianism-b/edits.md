# Edits to `utilitarianism-b`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `desire_only_evidence` | `unwarranted_in_scope` | `analogy_does_not_carry` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_desirable` | `unwarranted_in_scope` | `only_own_desired` `accepted` |
| `AsWritten` | `passed` | `resolved` | `own_good` | `unwarranted_in_scope` | `desired_not_good` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `each_but_not_all` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_an_end` | `unwarranted_in_scope` | `good_but_no_end` `accepted` |
| `AsWritten` | `passed` | `resolved` | `criterion_of_morality` | `unwarranted_in_scope` | `end_but_no_criterion` `accepted` |
| `DesireWithoutBelief` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `own_good` | `unwarranted_in_scope` | `thinks_it_out_of_reach` `accepted` |
| `DesireWithoutBelief` | `passed` | `resolved` | `general_good` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `happiness_an_end` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `criterion_of_morality` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `own_good` | `verified` | `granted` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `general_good` | `verified` | `by_adding_up` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_an_end` | `verified` | `good_is_end` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `criterion_of_morality` | `verified` | `end_is_criterion` `accepted` |
| `WithDesireBridge` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `own_good` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `still_each_but_not_all` `accepted` |
| `WithDesireBridge` | `passed` | `resolved` | `happiness_an_end` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `criterion_of_morality` | `unresolved` | none |

There were no diagnostics, although the model had counted the spans by hand and asked for them to be checked. No evidence was rejected. These claims are left open, because the entry offers no evidence for them:

- **`DesireWithoutBelief`:** `desire_only_evidence`, `general_desirable`, `general_good`, `happiness_an_end` and `criterion_of_morality`.
- **`OwnGoodGranted`:** `desire_only_evidence` and `general_desirable`.
- **`WithDesireBridge`:** `desire_only_evidence`, `general_desirable`, `own_good`, `happiness_an_end` and `criterion_of_morality`.

Only `own_good` in `WithDesireBridge` is open because of the logic. It would need rules that prove an `every` and an `implies`. The others have a countermodel in `AsWritten`, which the later entries do not repeat.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `desire_only_evidence` | `unwarranted_in_scope` | `analogy_does_not_carry` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_desirable` | `unwarranted_in_scope` | `only_own_desired` `accepted` |
| `AsWritten` | `passed` | `resolved` | `own_good` | `unwarranted_in_scope` | `desired_not_good` `accepted` |
| `AsWritten` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `each_but_not_all` `accepted` |
| `AsWritten` | `passed` | `resolved` | `happiness_an_end` | `unwarranted_in_scope` | `good_but_no_end` `accepted` |
| `AsWritten` | `passed` | `resolved` | `criterion_of_morality` | `unwarranted_in_scope` | `end_but_no_criterion` `accepted` |
| `DesireWithoutBelief` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `own_good` | `unwarranted_in_scope` | `thinks_it_out_of_reach` `accepted` |
| `DesireWithoutBelief` | `passed` | `resolved` | `general_good` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `happiness_an_end` | `unresolved` | none |
| `DesireWithoutBelief` | `passed` | `resolved` | `criterion_of_morality` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `OwnGoodGranted` | `passed` | `resolved` | `own_good` | `verified` | `granted` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `general_good` | `verified` | `by_adding_up` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `happiness_an_end` | `verified` | `good_is_end` `accepted` |
| `OwnGoodGranted` | `passed` | `resolved` | `criterion_of_morality` | `verified` | `end_is_criterion` `accepted` |
| `WithDesireBridge` | `passed` | `resolved` | `desire_only_evidence` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `general_desirable` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `own_good` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `general_good` | `unwarranted_in_scope` | `still_each_but_not_all` `accepted` |
| `WithDesireBridge` | `passed` | `resolved` | `happiness_an_end` | `unresolved` | none |
| `WithDesireBridge` | `passed` | `resolved` | `criterion_of_morality` | `unresolved` | none |

Nothing changed, so the diagnostics (none), the rejected evidence (none) and the open claims are those of the first attempt. The reviewer added no evidence. `own_good` in `WithDesireBridge` cannot be derived with the eight rules, and the other open claims are settled in `AsWritten`.

## Changes

There were none. The review found no fault. Its preferences are under [Remaining doubts](review.md#remaining-doubts).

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
| Senses | 20 | 0 | 0 | 0 |
| Premises | 4 | 0 | 0 | 0 |
| Claims | 6 | 0 | 0 | 0 |
| Commitments | 6 | 0 | 0 | 0 |
| Derivations | 4 | 0 | 0 | 0 |
| Proof steps | 12 | 0 | 0 | 0 |
| Countermodels | 8 | 0 | 0 | 0 |
| Countermodel facts | 42 | 0 | 0 | 0 |
| Entry settings | 59 | 0 | 0 | 0 |

- **Commitments, by the model:** `attainable_believed`, `desired_is_good`, `own_good_granted`, `goods_add_up`, `goods_are_ends`, `ends_are_criteria`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `own` in `OwnGoodGranted.granted`; `own`, `sum`, `good` in `OwnGoodGranted.by_adding_up`; `good`, `all`, `this`, `end` in `OwnGoodGranted.good_is_end`; `end`, `all`, `this`, `criterion` in `OwnGoodGranted.end_is_criterion`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/utilitarianism-b
hermeneia check-sources $d/original/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Mill.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Mill.DesireWithoutBelief.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/DesireWithoutBelief.check.json -
hermeneia verify $d/original/Mill.DesireWithoutBelief.hn -I library | diff $d/original/DesireWithoutBelief.report.json -
hermeneia check-sources $d/original/Mill.OwnGoodGranted.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/OwnGoodGranted.check.json -
hermeneia verify $d/original/Mill.OwnGoodGranted.hn -I library | diff $d/original/OwnGoodGranted.report.json -
hermeneia check-sources $d/original/Mill.WithDesireBridge.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/original/WithDesireBridge.check.json -
hermeneia verify $d/original/Mill.WithDesireBridge.hn -I library | diff $d/original/WithDesireBridge.report.json -
hermeneia check-sources $d/reviewed/Mill.AsWritten.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Mill.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Mill.DesireWithoutBelief.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/DesireWithoutBelief.check.json -
hermeneia verify $d/reviewed/Mill.DesireWithoutBelief.hn -I library | diff $d/reviewed/DesireWithoutBelief.report.json -
hermeneia check-sources $d/reviewed/Mill.OwnGoodGranted.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/OwnGoodGranted.check.json -
hermeneia verify $d/reviewed/Mill.OwnGoodGranted.hn -I library | diff $d/reviewed/OwnGoodGranted.report.json -
hermeneia check-sources $d/reviewed/Mill.WithDesireBridge.hn -I library --edition Utilitarianism=fixtures/blind-trial/utilitarianism/passage.txt | diff $d/reviewed/WithDesireBridge.check.json -
hermeneia verify $d/reviewed/Mill.WithDesireBridge.hn -I library | diff $d/reviewed/WithDesireBridge.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
