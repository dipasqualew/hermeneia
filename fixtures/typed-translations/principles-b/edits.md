# Edits to `principles-b`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `no_sensible_objects` `accepted` |
| `WithSensibleObject` | `passed` | `resolved` | `opinion_is_contradictory` | `verified` | `by_reduction` `accepted` |

There were no diagnostics, although the model had counted the spans by hand and asked for them to be checked. No evidence was rejected and no claim was left open. The claim is a leap from the three premises, and `verified` once `some_sensible_object` is added.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `opinion_is_contradictory` | `unwarranted_in_scope` | `no_sensible_objects` `accepted` |
| `WithSensibleObject` | `passed` | `resolved` | `opinion_is_contradictory` | `verified` | `by_reduction` `accepted` |

The same as the first attempt: no diagnostics, no rejected evidence and no open claims.

## Changes

There were none. The review found no fault, and its other readings are under **Remaining doubts** in [`review.md`](review.md#remaining-doubts).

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
| Senses | 5 | 0 | 0 | 0 |
| Premises | 3 | 0 | 0 | 0 |
| Claims | 1 | 0 | 0 | 0 |
| Commitments | 1 | 0 | 0 | 0 |
| Derivations | 1 | 0 | 0 | 0 |
| Proof steps | 16 | 0 | 0 | 0 |
| Countermodels | 1 | 0 | 0 | 0 |
| Countermodel facts | 0 | 0 | 0 | 0 |
| Entry settings | 25 | 0 | 0 | 0 |

- **Commitments, by the model:** `some_sensible_object`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `all_sensed`, `all_ideas`, `all_perceived`, `exists`, `opinion`, `there`, `if_sensible`, `sensed`, `if_sensed`, `idea`, `if_idea`, `cannot`, `if_opinion`, `can`, `refuted`, `result` in `WithSensibleObject.by_reduction`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/principles-b
hermeneia check-sources $d/original/Berkeley.AsWritten.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Berkeley.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Berkeley.WithSensibleObject.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/original/WithSensibleObject.check.json -
hermeneia verify $d/original/Berkeley.WithSensibleObject.hn -I library | diff $d/original/WithSensibleObject.report.json -
hermeneia check-sources $d/reviewed/Berkeley.AsWritten.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Berkeley.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Berkeley.WithSensibleObject.hn -I library --edition Principles=fixtures/blind-trial/principles/passage.txt | diff $d/reviewed/WithSensibleObject.check.json -
hermeneia verify $d/reviewed/Berkeley.WithSensibleObject.hn -I library | diff $d/reviewed/WithSensibleObject.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
