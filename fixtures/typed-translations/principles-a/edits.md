# Edits to `principles-a`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `house_behind_ideas` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `opinion_is_contradictory` | `verified` | `by_any_object` `accepted` |
| `WithoutObjects` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `no_sensible_objects` `accepted` |
| `WithoutSensingLink` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `house_not_immediate` `accepted` |
| `WithoutSeparability` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `distinct_but_inseparable` `accepted` |

There were no diagnostics, although the model had counted the spans by hand and asked for them to be checked. No evidence was rejected and no claim was left open. The claim is a leap from the cited words alone, and also when any one of the three commitments is missing.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `house_behind_ideas` `accepted` |
| `WithAllAdditions` | `passed` | `resolved` | `opinion_is_contradictory` | `verified` | `by_any_object` `accepted` |
| `WithoutObjects` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `no_sensible_objects` `accepted` |
| `WithoutSensingLink` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `house_not_immediate` `accepted` |
| `WithoutSeparability` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `distinct_but_inseparable` `accepted` |

The same as the first attempt. There were no diagnostics, no rejected evidence and no open claims.

## Changes

There were none. The review found no fault in the modules. Its doubts are about other faithful readings.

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
| Senses | 8 | 0 | 0 | 0 |
| Premises | 4 | 0 | 0 | 0 |
| Claims | 1 | 0 | 0 | 0 |
| Commitments | 3 | 0 | 0 | 0 |
| Derivations | 1 | 0 | 0 | 0 |
| Proof steps | 22 | 0 | 0 | 0 |
| Countermodels | 4 | 0 | 0 | 0 |
| Countermodel facts | 19 | 0 | 0 | 0 |
| Entry settings | 74 | 0 | 0 | 0 |

- **Commitments, by the model:** `sensing_is_perceiving`, `distinct_is_separable`, `some_sensible_object`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `exists_one`, `all_sensed`, `all_sensing`, `all_ideas`, `all_repugnant`, `all_separable`, `w_object`, `opinion`, `if_object_sensed`, `w_sensed`, `if_sensed_perceived`, `w_perceived`, `if_perceived_idea`, `w_idea`, `if_idea_cannot`, `w_cannot`, `if_object_distinct`, `w_distinct`, `if_distinct_can`, `w_can`, `denied`, `concluded` in `WithAllAdditions.by_any_object`.
- **Proof steps, by the reviewer:** none.

The review took 1 minute, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/principles-a
hermeneia check-sources $d/original/Berkeley.AsWritten.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Berkeley.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Berkeley.WithAllAdditions.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/WithAllAdditions.check.json -
hermeneia verify $d/original/Berkeley.WithAllAdditions.hn -I library | diff $d/original/WithAllAdditions.report.json -
hermeneia check-sources $d/original/Berkeley.WithoutObjects.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/WithoutObjects.check.json -
hermeneia verify $d/original/Berkeley.WithoutObjects.hn -I library | diff $d/original/WithoutObjects.report.json -
hermeneia check-sources $d/original/Berkeley.WithoutSensingLink.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/WithoutSensingLink.check.json -
hermeneia verify $d/original/Berkeley.WithoutSensingLink.hn -I library | diff $d/original/WithoutSensingLink.report.json -
hermeneia check-sources $d/original/Berkeley.WithoutSeparability.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/WithoutSeparability.check.json -
hermeneia verify $d/original/Berkeley.WithoutSeparability.hn -I library | diff $d/original/WithoutSeparability.report.json -
hermeneia check-sources $d/reviewed/Berkeley.AsWritten.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Berkeley.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Berkeley.WithAllAdditions.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/WithAllAdditions.check.json -
hermeneia verify $d/reviewed/Berkeley.WithAllAdditions.hn -I library | diff $d/reviewed/WithAllAdditions.report.json -
hermeneia check-sources $d/reviewed/Berkeley.WithoutObjects.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/WithoutObjects.check.json -
hermeneia verify $d/reviewed/Berkeley.WithoutObjects.hn -I library | diff $d/reviewed/WithoutObjects.report.json -
hermeneia check-sources $d/reviewed/Berkeley.WithoutSensingLink.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/WithoutSensingLink.check.json -
hermeneia verify $d/reviewed/Berkeley.WithoutSensingLink.hn -I library | diff $d/reviewed/WithoutSensingLink.report.json -
hermeneia check-sources $d/reviewed/Berkeley.WithoutSeparability.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/WithoutSeparability.check.json -
hermeneia verify $d/reviewed/Berkeley.WithoutSeparability.hn -I library | diff $d/reviewed/WithoutSeparability.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
