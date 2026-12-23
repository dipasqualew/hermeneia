# Edits to `thoughts-b`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `AsWritten` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `nothing_shared` `accepted` |
| `AsWritten` | `passed` | `resolved` | `fiery_has_source` | `unwarranted_in_scope` | `fire_never_arose` `accepted` |
| `AsWritten` | `passed` | `resolved` | `intellect_has_source` | `unwarranted_in_scope` | `mind_never_arose` `accepted` |
| `AsWritten` | `passed` | `resolved` | `faculties_from_state` | `unwarranted_in_scope` | `only_mind_from_city` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `SeparateFaculties` | `passed` | `resolved` | `world_is_state` | `verified` | `by_chain` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `fiery_has_source` | `verified` | `fire_by_principle` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `intellect_has_source` | `verified` | `mind_by_principle` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `faculties_from_state` | `unwarranted_in_scope` | `reason_unsourced` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `WithAdditions` | `passed` | `resolved` | `world_is_state` | `verified` | `by_chain` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `fiery_has_source` | `verified` | `fire_by_principle` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `intellect_has_source` | `verified` | `mind_by_principle` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `faculties_from_state` | `verified` | `by_common_source` `accepted` |

There were no diagnostics, although the model had counted the spans by hand. No evidence was rejected. `world_if_members` is `unresolved` in all three entries, `AsWritten`, `SeparateFaculties` and `WithAdditions`. No evidence is offered, because proving a conditional needs a rule that the calculus does not have.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `AsWritten` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `nothing_shared` `accepted` |
| `AsWritten` | `passed` | `resolved` | `fiery_has_source` | `unwarranted_in_scope` | `fire_never_arose` `accepted` |
| `AsWritten` | `passed` | `resolved` | `intellect_has_source` | `unwarranted_in_scope` | `mind_never_arose` `accepted` |
| `AsWritten` | `passed` | `resolved` | `faculties_from_state` | `unwarranted_in_scope` | `only_mind_from_city` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `SeparateFaculties` | `passed` | `resolved` | `world_is_state` | `verified` | `by_chain` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `fiery_has_source` | `verified` | `fire_by_principle` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `intellect_has_source` | `verified` | `mind_by_principle` `accepted` |
| `SeparateFaculties` | `passed` | `resolved` | `faculties_from_state` | `unwarranted_in_scope` | `reason_unsourced` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `world_if_members` | `unresolved` | none |
| `WithAdditions` | `passed` | `resolved` | `world_is_state` | `verified` | `by_chain` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `fiery_has_source` | `verified` | `fire_by_principle` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `intellect_has_source` | `verified` | `mind_by_principle` `accepted` |
| `WithAdditions` | `passed` | `resolved` | `faculties_from_state` | `verified` | `by_common_source` `accepted` |

The same as the first attempt: no diagnostics and no rejected evidence. `world_if_members` is `unresolved` in all three entries, `AsWritten`, `SeparateFaculties` and `WithAdditions`. No evidence is offered, because proving a conditional needs a rule that the calculus does not have.

## Changes

There were none. The review found no fault in the original.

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
| Premises | 11 | 0 | 0 | 0 |
| Claims | 5 | 0 | 0 | 0 |
| Commitments | 4 | 0 | 0 | 0 |
| Derivations | 7 | 0 | 0 | 0 |
| Proof steps | 71 | 0 | 0 | 0 |
| Countermodels | 5 | 0 | 0 | 0 |
| Countermodel facts | 30 | 0 | 0 | 0 |
| Entry settings | 67 | 0 | 0 | 0 |

- **Commitments, by the model:** `intellect_is_common`, `fiery_arises`, `intellect_arises`, `faculties_share_source`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `first`, `mind`, `reasoned`, `second`, `commanded`, `third`, `lawful`, `fourth`, `citizens`, `fifth`, `members`, `one`, `no_other`, `for_one`, `is_world`, `is_community`, `both`, `found`, `state` in `SeparateFaculties.by_chain`; `principle`, `arose`, `if_arose`, `sourced` in `SeparateFaculties.fire_by_principle`; `principle`, `arose`, `if_arose`, `sourced` in `SeparateFaculties.mind_by_principle`; `first`, `mind`, `reasoned`, `second`, `commanded`, `third`, `lawful`, `fourth`, `citizens`, `fifth`, `members`, `one`, `no_other`, `for_one`, `is_world`, `is_community`, `both`, `found`, `state` in `WithAdditions.by_chain`; `principle`, `arose`, `if_arose`, `sourced` in `WithAdditions.fire_by_principle`; `principle`, `arose`, `if_arose`, `sourced` in `WithAdditions.mind_by_principle`; `has`, `origin`, `only`, `only_here`, `first_two`, `for_mind`, `city`, `share`, `share_here`, `others`, `from_reason`, `from_law`, `join_mind`, `join_reason`, `join_law`, `found`, `all_from` in `WithAdditions.by_common_source`.
- **Proof steps, by the reviewer:** none.

The review took 2 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/thoughts-b
hermeneia check-sources $d/original/Marcus.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/Marcus.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/Marcus.SeparateFaculties.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/SeparateFaculties.check.json -
hermeneia verify $d/original/Marcus.SeparateFaculties.hn -I library | diff $d/original/SeparateFaculties.report.json -
hermeneia check-sources $d/original/Marcus.WithAdditions.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/WithAdditions.check.json -
hermeneia verify $d/original/Marcus.WithAdditions.hn -I library | diff $d/original/WithAdditions.report.json -
hermeneia check-sources $d/reviewed/Marcus.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/Marcus.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/Marcus.SeparateFaculties.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/SeparateFaculties.check.json -
hermeneia verify $d/reviewed/Marcus.SeparateFaculties.hn -I library | diff $d/reviewed/SeparateFaculties.report.json -
hermeneia check-sources $d/reviewed/Marcus.WithAdditions.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/WithAdditions.check.json -
hermeneia verify $d/reviewed/Marcus.WithAdditions.hn -I library | diff $d/reviewed/WithAdditions.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
