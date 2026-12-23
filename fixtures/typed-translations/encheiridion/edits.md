# Edits to the typed *Encheiridion* reconstruction

[`original/`](original) has the five modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `death_not_terrible` | `unwarranted_in_scope` | `socrates_afraid` `accepted` |
| `AsWritten` | `passed` | `resolved` | `disturbed_by_opinions` | `unwarranted_in_scope` | `disturbed_by_death` `accepted` |
| `WithSocrates` | `passed` | `resolved` | `death_not_terrible` | `verified` | `by_socrates` `accepted` |
| `WithSocrates` | `passed` | `resolved` | `disturbed_by_opinions` | `unwarranted_in_scope` | `still_disturbed_by_death` `accepted` |

There were no diagnostics, although the model had counted the spans by hand and asked for them to be checked. So there is no rejected or unresolved evidence here.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `death_not_terrible` | `unwarranted_in_scope` | `socrates_afraid` `accepted` |
| `AsWritten` | `passed` | `resolved` | `disturbed_by_opinions` | `unwarranted_in_scope` | `disturbed_by_death` `accepted` |
| `WithSocrates` | `passed` | `resolved` | `death_not_terrible` | `verified` | `by_socrates` `accepted` |
| `WithSocrates` | `passed` | `resolved` | `disturbed_by_opinions` | `unwarranted_in_scope` | `still_disturbed_by_death` `accepted` |

## Changes

One decision, which changes two declarations. `Terms`, `Additions` and `WithSocrates` are unchanged.

| Declaration | Kind | Fault | Original | Reviewed | Reason |
| - | - | - | - | - | - |
| `Argument.death_not_terrible` | grounds | no | `from socrates_would_see, opinion_is_terrible` | `from socrates_would_see`, and a note that says why | The experiment asks what the conditional gives by itself. It is doubtful whether the last clause supports this claim, and no evidence uses it. |
| `AsWritten.socrates_afraid` | evidence | no | Also has the opinion, with three facts about it | Has only death and Socrates, with two facts | Follows from the first change. The opinion is no longer in the scope. |

| Kind | Changes | Faults |
| - | - | - |
| quotation | 0 | 0 |
| syntax | 0 | 0 |
| meaning | 0 | 0 |
| grounds | 1 | 0 |
| evidence | 1 | 0 |
| commitment | 0 | 0 |
| settings | 0 | 0 |
| note | 0 | 0 |

**This narrows the question. It does not correct a fault.** The original countermodel already makes the conditional true, so it shows the same gap. No verdict changed.

## Who supplied what

| Item | Kept from the model | Changed by the reviewer | Added by the reviewer | Removed by the reviewer |
| - | - | - | - | - |
| Senses | 11 | 0 | 0 | 0 |
| Premises | 2 | 0 | 0 | 0 |
| Claims | 1 | 1 | 0 | 0 |
| Commitments | 1 | 0 | 0 | 0 |
| Derivations | 1 | 0 | 0 | 0 |
| Proof steps | 5 | 0 | 0 | 0 |
| Countermodels | 2 | 1 | 0 | 0 |
| Countermodel facts | 15 | 0 | 0 | 3 |
| Entry settings | 23 | 0 | 0 | 0 |

- **Commitment, by the model:** `socrates_unafraid`.
- **Proof steps, by the model:** `if_terrible`, `supposed`, `seems`, `seems_not` and `not_terrible` in `by_socrates`.
- **By the reviewer:** none of either.

The time that the review took was not recorded.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/encheiridion
hermeneia check-sources $d/original/Encheiridion5.AsWritten.hn -I library --edition Long=fixtures/translations/encheiridion/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia check-sources $d/original/Encheiridion5.WithSocrates.hn -I library --edition Long=fixtures/translations/encheiridion/passage.txt | diff $d/original/WithSocrates.check.json -
hermeneia verify $d/original/Encheiridion5.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia verify $d/original/Encheiridion5.WithSocrates.hn -I library | diff $d/original/WithSocrates.report.json -
hermeneia check-sources $d/reviewed/Encheiridion5.AsWritten.hn -I library --edition Long=fixtures/translations/encheiridion/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia check-sources $d/reviewed/Encheiridion5.WithSocrates.hn -I library --edition Long=fixtures/translations/encheiridion/passage.txt | diff $d/reviewed/WithSocrates.check.json -
hermeneia verify $d/reviewed/Encheiridion5.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia verify $d/reviewed/Encheiridion5.WithSocrates.hn -I library | diff $d/reviewed/WithSocrates.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files. [The walkthrough](../../../docs/demo/E15.md) has the two runs side by side.
