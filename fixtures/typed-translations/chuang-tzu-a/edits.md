# Edits to `chuang-tzu-a`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knower_who_is_no_fish` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_cannot_know_that` | `unwarranted_in_scope` | `knower_of_another` `accepted` |
| `AsWritten` | `passed` | `resolved` | `same_holds_for_fish` | `unwarranted_in_scope` | `men_closed_fish_open` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_knew_he_knew` | `unwarranted_in_scope` | `asked_without_knowing` `accepted` |
| `WithFishStandard` | `passed` | `resolved` | `chuang_cannot_know` | `verified` | `by_fish_standard` `accepted` |
| `WithFishStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `unresolved` | none |
| `WithFishStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithFishStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `chuang_cannot_know` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `verified` | `by_the_question` `accepted` |
| `WithSelfStandard` | `passed` | `resolved` | `chuang_cannot_know` | `unresolved` | none |
| `WithSelfStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `verified` | `by_self_standard` `accepted` |
| `WithSelfStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithSelfStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `unresolved` | none |

There were no diagnostics, and no evidence was rejected. The model had counted the spans by hand, and all of them are right.

Nine results are `unresolved`, all because the entry offers no evidence for the claim:

- **`WithFishStandard`:** `hui_cannot_know_that`, `same_holds_for_fish` and `hui_knew_he_knew`. With the commitment of this entry, `same_holds_for_fish` follows in full classical logic, but no enabled rule introduces `implies`.
- **`WithSelfStandard`:** `chuang_cannot_know`, `same_holds_for_fish` and `hui_knew_he_knew`.
- **`WithQuestionStandard`:** `chuang_cannot_know`, `hui_cannot_know_that` and `same_holds_for_fish`.

`AsWritten` settles all four claims from the cited grounds alone.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knower_who_is_no_fish` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_cannot_know_that` | `unwarranted_in_scope` | `knower_of_another` `accepted` |
| `AsWritten` | `passed` | `resolved` | `same_holds_for_fish` | `unwarranted_in_scope` | `men_closed_fish_open` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_knew_he_knew` | `unwarranted_in_scope` | `asked_without_knowing` `accepted` |
| `WithFishStandard` | `passed` | `resolved` | `chuang_cannot_know` | `verified` | `by_fish_standard` `accepted` |
| `WithFishStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `unresolved` | none |
| `WithFishStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithFishStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `chuang_cannot_know` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithQuestionStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `verified` | `by_the_question` `accepted` |
| `WithSelfStandard` | `passed` | `resolved` | `chuang_cannot_know` | `unresolved` | none |
| `WithSelfStandard` | `passed` | `resolved` | `hui_cannot_know_that` | `verified` | `by_self_standard` `accepted` |
| `WithSelfStandard` | `passed` | `resolved` | `same_holds_for_fish` | `unresolved` | none |
| `WithSelfStandard` | `passed` | `resolved` | `hui_knew_he_knew` | `unresolved` | none |

The same as the first attempt: no diagnostics, no rejected evidence, and the same nine `unresolved` results. The reviewer added no evidence, because `AsWritten` already has a countermodel for each claim.

## Changes

There were no changes. The reviewer found no fault. Other faithful readings are listed in [the review](review.md#remaining-doubts).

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
| Senses | 14 | 0 | 0 | 0 |
| Premises | 7 | 0 | 0 | 0 |
| Claims | 4 | 0 | 0 | 0 |
| Commitments | 3 | 0 | 0 | 0 |
| Derivations | 3 | 0 | 0 | 0 |
| Proof steps | 14 | 0 | 0 | 0 |
| Countermodels | 4 | 0 | 0 | 0 |
| Countermodel facts | 8 | 0 | 0 | 0 |
| Entry settings | 67 | 0 | 0 | 0 |

- **Commitments, by the model:** `only_fish_can_know`, `only_oneself_can_know`, `asking_how_grants_knowledge`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `standard`, `for_chuang`, `no_fish`, `cannot_know` in `WithFishStandard.by_fish_standard`; `standard`, `for_hui`, `for_both`, `asked`, `knew` in `WithQuestionStandard.by_the_question`; `standard`, `for_hui`, `for_both`, `not_same`, `cannot_know` in `WithSelfStandard.by_self_standard`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/chuang-tzu-a
hermeneia check-sources $d/original/Hao.AsWritten.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Hao.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Hao.WithFishStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/WithFishStandard.check.json -
hermeneia verify $d/original/Hao.WithFishStandard.hn -I library | diff $d/original/WithFishStandard.report.json -
hermeneia check-sources $d/original/Hao.WithQuestionStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/WithQuestionStandard.check.json -
hermeneia verify $d/original/Hao.WithQuestionStandard.hn -I library | diff $d/original/WithQuestionStandard.report.json -
hermeneia check-sources $d/original/Hao.WithSelfStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/WithSelfStandard.check.json -
hermeneia verify $d/original/Hao.WithSelfStandard.hn -I library | diff $d/original/WithSelfStandard.report.json -
hermeneia check-sources $d/reviewed/Hao.AsWritten.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Hao.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Hao.WithFishStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/WithFishStandard.check.json -
hermeneia verify $d/reviewed/Hao.WithFishStandard.hn -I library | diff $d/reviewed/WithFishStandard.report.json -
hermeneia check-sources $d/reviewed/Hao.WithQuestionStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/WithQuestionStandard.check.json -
hermeneia verify $d/reviewed/Hao.WithQuestionStandard.hn -I library | diff $d/reviewed/WithQuestionStandard.report.json -
hermeneia check-sources $d/reviewed/Hao.WithSelfStandard.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/WithSelfStandard.check.json -
hermeneia verify $d/reviewed/Hao.WithSelfStandard.hn -I library | diff $d/reviewed/WithSelfStandard.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
