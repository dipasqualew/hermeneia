# Edits to `chuang-tzu-b`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `defects_found` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knowing_without_being` `accepted` |
| `AsWritten` | `defects_found` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `other_mind_open` `accepted` |
| `AsWritten` | `defects_found` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `cases_come_apart` `accepted` |
| `AsWritten` | `defects_found` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `FishBound` | `defects_found` | `resolved` | `chuang_cannot_know` | `verified` | `by_kind` `accepted` |
| `FishBound` | `defects_found` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `fish_rule_is_not_person_rule` `accepted` |
| `FishBound` | `defects_found` | `resolved` | `hui_it_follows` | `unresolved` | none |
| `FishBound` | `defects_found` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `OtherBound` | `defects_found` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `person_rule_is_not_fish_rule` `accepted` |
| `OtherBound` | `defects_found` | `resolved` | `hui_cannot_know` | `verified` | `by_person` `accepted` |
| `OtherBound` | `defects_found` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `parity_not_carried` `accepted` |
| `OtherBound` | `defects_found` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `Presupposition` | `defects_found` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knowing_without_being` `accepted` |
| `Presupposition` | `defects_found` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `other_mind_open` `accepted` |
| `Presupposition` | `defects_found` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `cases_come_apart` `accepted` |
| `Presupposition` | `defects_found` | `resolved` | `hui_knew_chuang_knew` | `verified` | `by_question` `accepted` |

The source check gave one defect, `T003`, in all four entries because they share `Hao.Argument`: the second span of `hui_not_chuang`, `369..388`, selects “If I, not being you”, but the quotation “I, not being you” is at `372..388`. The other 24 quotations are where they say. Every entry resolves, and no evidence was rejected. One claim is left open: `hui_it_follows` is `unresolved` in `FishBound`, where the translator offered no evidence because no enabled rule introduces `implies`.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knowing_without_being` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `other_mind_open` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `cases_come_apart` `accepted` |
| `AsWritten` | `passed` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `FishBound` | `passed` | `resolved` | `chuang_cannot_know` | `verified` | `by_kind` `accepted` |
| `FishBound` | `passed` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `fish_rule_is_not_person_rule` `accepted` |
| `FishBound` | `passed` | `resolved` | `hui_it_follows` | `unresolved` | none |
| `FishBound` | `passed` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `OtherBound` | `passed` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `person_rule_is_not_fish_rule` `accepted` |
| `OtherBound` | `passed` | `resolved` | `hui_cannot_know` | `verified` | `by_person` `accepted` |
| `OtherBound` | `passed` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `parity_not_carried` `accepted` |
| `OtherBound` | `passed` | `resolved` | `hui_knew_chuang_knew` | `unwarranted_in_scope` | `question_without_concession` `accepted` |
| `Presupposition` | `passed` | `resolved` | `chuang_cannot_know` | `unwarranted_in_scope` | `knowing_without_being` `accepted` |
| `Presupposition` | `passed` | `resolved` | `hui_cannot_know` | `unwarranted_in_scope` | `other_mind_open` `accepted` |
| `Presupposition` | `passed` | `resolved` | `hui_it_follows` | `unwarranted_in_scope` | `cases_come_apart` `accepted` |
| `Presupposition` | `passed` | `resolved` | `hui_knew_chuang_knew` | `verified` | `by_question` `accepted` |

There are no diagnostics and no rejected evidence. `hui_it_follows` is still `unresolved` in `FishBound`. The added rule makes its conclusion true, so there is no countermodel, and the enabled rules cannot introduce the conditional.

## Changes

One wrong span was corrected. No formula, ground, commitment, evidence or verdict changed.

| Declaration | Kind | Fault | Original | Reviewed | Reason |
| - | - | - | - | - | - |
| `Argument.hui_not_chuang` | quotation | yes | `"I, not being you" at 369..388` | `"I, not being you" at 372..388` | The original span also selects “If ” before the quotation. The words, the formula and the note are unchanged. |

| Kind | Changes | Faults |
| - | - | - |
| quotation | 1 | 1 |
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
| Senses | 13 | 0 | 0 | 0 |
| Premises | 4 | 1 | 0 | 0 |
| Claims | 4 | 0 | 0 | 0 |
| Commitments | 3 | 0 | 0 | 0 |
| Derivations | 3 | 0 | 0 | 0 |
| Proof steps | 14 | 0 | 0 | 0 |
| Countermodels | 12 | 0 | 0 | 0 |
| Countermodel facts | 12 | 0 | 0 | 0 |
| Entry settings | 51 | 0 | 0 | 0 |

- **Commitments, by the model:** `non_fish_shut_out`, `others_shut_out`, `how_presupposes`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `all`, `for_chuang`, `no_fish`, `cannot` in `FishBound.by_kind`; `all`, `for_hui`, `pair`, `distinct`, `cannot` in `OtherBound.by_person`; `all`, `for_hui`, `pair`, `asked`, `knew` in `Presupposition.by_question`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/chuang-tzu-b
hermeneia check-sources $d/original/Hao.AsWritten.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Hao.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Hao.FishBound.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/FishBound.check.json -
hermeneia verify $d/original/Hao.FishBound.hn -I library | diff $d/original/FishBound.report.json -
hermeneia check-sources $d/original/Hao.OtherBound.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/OtherBound.check.json -
hermeneia verify $d/original/Hao.OtherBound.hn -I library | diff $d/original/OtherBound.report.json -
hermeneia check-sources $d/original/Hao.Presupposition.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/original/Presupposition.check.json -
hermeneia verify $d/original/Hao.Presupposition.hn -I library | diff $d/original/Presupposition.report.json -
hermeneia check-sources $d/reviewed/Hao.AsWritten.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Hao.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Hao.FishBound.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/FishBound.check.json -
hermeneia verify $d/reviewed/Hao.FishBound.hn -I library | diff $d/reviewed/FishBound.report.json -
hermeneia check-sources $d/reviewed/Hao.OtherBound.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/OtherBound.check.json -
hermeneia verify $d/reviewed/Hao.OtherBound.hn -I library | diff $d/reviewed/OtherBound.report.json -
hermeneia check-sources $d/reviewed/Hao.Presupposition.hn -I library --edition Giles=fixtures/blind-trial/chuang-tzu/passage.txt | diff $d/reviewed/Presupposition.check.json -
hermeneia verify $d/reviewed/Hao.Presupposition.hn -I library | diff $d/reviewed/Presupposition.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
