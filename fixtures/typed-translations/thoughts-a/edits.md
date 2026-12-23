# Edits to `thoughts-a`

[`original/`](original) has the modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read, and [`review.md`](review.md) the reasons. There were no follow-up turns. [The guide](../../../docs/translation-review.md#5-recording-the-work) explains these tables.

## First attempt

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `chain` | `unwarranted_in_scope` | `community_but_no_state` `accepted` |
| `AsWritten` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `nothing_common` `accepted` |
| `AsWritten` | `passed` | `resolved` | `intellect_has_source` | `unwarranted_in_scope` | `mind_without_source` `accepted` |
| `AsWritten` | `passed` | `resolved` | `faculties_from_community` | `unwarranted_in_scope` | `mind_from_elsewhere` `accepted` |
| `WithCommonIntellect` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithCommonIntellect` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `still_no_state` `accepted` |
| `WithCommonIntellect` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithCommonIntellect` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `world_is_state` | `verified` | `down_the_chain` `accepted` |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `world_is_state` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `intellect_has_source` | `verified` | `by_general_rule` `accepted` |
| `WithSources` | `passed` | `resolved` | `faculties_from_community` | `unwarranted_in_scope` | `all_from_elsewhere` `accepted` |
| `WithStateBridge` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithStateBridge` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `chain_never_starts` `accepted` |
| `WithStateBridge` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithStateBridge` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |

There were no diagnostics and no rejected evidence. These claims had no evidence and were left open (`unresolved`): `chain`, `intellect_has_source` and `faculties_from_community` in `WithCommonIntellect`, in `WithCommonIntellectAndState` and in `WithStateBridge`, and `chain` and `world_is_state` in `WithSources`. The translator said that they would be.

## After review

| Entry | Source check | Resolution | Claim | Outcome | Evidence |
| - | - | - | - | - | - |
| `AsWritten` | `passed` | `resolved` | `members_to_state` | `unwarranted_in_scope` | `community_but_no_state` `accepted` |
| `AsWritten` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `AsWritten` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `nothing_common` `accepted` |
| `AsWritten` | `passed` | `resolved` | `intellect_has_source` | `unwarranted_in_scope` | `mind_without_source` `accepted` |
| `AsWritten` | `passed` | `resolved` | `faculties_from_community` | `unwarranted_in_scope` | `mind_from_elsewhere` `accepted` |
| `WithCommonIntellect` | `passed` | `resolved` | `members_to_state` | `unwarranted_in_scope` | `still_no_state` `accepted` |
| `WithCommonIntellect` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithCommonIntellect` | `passed` | `resolved` | `world_is_state` | `unresolved` | `through_last_link` `waiting` |
| `WithCommonIntellect` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithCommonIntellect` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `members_to_state` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `world_is_state` | `verified` | `down_the_chain` `accepted` |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithCommonIntellectAndState` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `members_to_state` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `world_is_state` | `unresolved` | none |
| `WithSources` | `passed` | `resolved` | `intellect_has_source` | `verified` | `by_general_rule` `accepted` |
| `WithSources` | `passed` | `resolved` | `faculties_from_community` | `unwarranted_in_scope` | `all_from_elsewhere` `accepted` |
| `WithStateBridge` | `passed` | `resolved` | `members_to_state` | `unresolved` | none |
| `WithStateBridge` | `passed` | `resolved` | `chain` | `unresolved` | none |
| `WithStateBridge` | `passed` | `resolved` | `world_is_state` | `unwarranted_in_scope` | `chain_never_starts` `accepted` |
| `WithStateBridge` | `passed` | `resolved` | `intellect_has_source` | `unresolved` | none |
| `WithStateBridge` | `passed` | `resolved` | `faculties_from_community` | `unresolved` | none |

There are no diagnostics and no rejected evidence. One derivation is `waiting`: `through_last_link` in `WithCommonIntellect` needs `members_to_state`, which is not verified, so `world_is_state` is `unresolved` there. These claims have no evidence and are `unresolved`: `chain` in all five entries, because no rule concludes a conditional; `members_to_state` in `WithCommonIntellectAndState`, `WithSources` and `WithStateBridge`; `intellect_has_source` and `faculties_from_community` in `WithCommonIntellect`, `WithCommonIntellectAndState` and `WithStateBridge`; and `world_is_state` in `WithSources`.

## Changes

One fault, an omitted conditional, with its consequences. `Terms`, `Additions` and the other three entries are unchanged. **Two verdicts changed:** `chain` in `AsWritten` and `world_is_state` in `WithCommonIntellect` went from `unwarranted_in_scope` to `unresolved`. The leap is now shown at `members_to_state`.

| Declaration | Kind | Fault | Original | Reviewed | Reason |
| - | - | - | - | - | - |
| `Argument.members_to_state` | meaning | yes | none | A claim: if some political community has everyone as a member, the world is in a manner a state. `from no_other_community` | The passage states this conditional, and gives a reason for it with “For”. No declaration recorded it. |
| `Argument.chain` | grounds | yes | Cites five conditionals and `no_other_community`, and quotes “if this is so, the world is in a manner a state.” | Also cites `members_to_state`, and quotes only “the world is in a manner a state”. The note is adapted. The formula is the same | The sixth conditional is one of the grounds that the text gives. Its “this” is our membership, not the first condition. |
| `Argument.world_is_state` | grounds | yes | Cites five conditionals and `no_other_community` | Also cites `members_to_state` | The same ground was missing. |
| `AsWritten.community_but_no_state` | evidence | yes | Against `chain`. The note says that every step of the chain holds | Against `members_to_state`, with the same facts. The note says every earlier step | The last conditional is false in this model, so it cannot show that the chain of six fails. |
| `WithCommonIntellect.still_no_state` | evidence | no | Against `world_is_state` | Against `members_to_state`, with the same facts | Follows from the changed grounds. The model makes the last conditional false. |
| `WithCommonIntellect.through_last_link` | evidence | no | none | A derivation of `world_is_state` through all six conditionals | Replaces the countermodel that moved. It shows that only the last conditional is open. |

| Kind | Changes | Faults |
| - | - | - |
| quotation | 0 | 0 |
| syntax | 0 | 0 |
| meaning | 1 | 1 |
| grounds | 2 | 2 |
| evidence | 3 | 1 |
| commitment | 0 | 0 |
| settings | 0 | 0 |
| note | 0 | 0 |

## Who supplied what

| Item | Kept from the model | Changed by the reviewer | Added by the reviewer | Removed by the reviewer |
| - | - | - | - | - |
| Senses | 22 | 0 | 0 | 0 |
| Premises | 11 | 0 | 0 | 0 |
| Claims | 2 | 2 | 1 | 0 |
| Commitments | 3 | 0 | 0 | 0 |
| Derivations | 2 | 0 | 1 | 0 |
| Proof steps | 24 | 0 | 13 | 0 |
| Countermodels | 5 | 2 | 0 | 0 |
| Countermodel facts | 40 | 0 | 0 | 0 |
| Entry settings | 105 | 0 | 0 | 0 |

- **Commitments, by the model:** `intellect_is_common`, `community_is_state`, `everything_has_source`.
- **Commitments, by the reviewer:** none.
- **Proof steps, by the model:** `mind`, `to_reason`, `thinking`, `to_command`, `command`, `to_law`, `shared_law`, `to_citizens`, `citizens`, `to_members`, `members`, `here`, `only_world`, `if_here`, `is_world`, `political`, `as_state`, `if_political`, `is_state`, `both`, `found`, `world_state` in `WithCommonIntellectAndState.down_the_chain`; `all`, `mind` in `WithSources.by_general_rule`.
- **Proof steps, by the reviewer:** `mind`, `to_reason`, `thinking`, `to_command`, `command`, `to_law`, `shared_law`, `to_citizens`, `citizens`, `to_members`, `members`, `to_state`, `world_state` in `WithCommonIntellect.through_last_link`.

The review took 3 minutes, by the clock.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/thoughts-a
hermeneia check-sources $d/original/MarcusIV4.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/AsWritten.check.json -
hermeneia verify $d/original/MarcusIV4.AsWritten.hn -I library | diff $d/original/AsWritten.report.json -
hermeneia check-sources $d/original/MarcusIV4.WithCommonIntellect.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/WithCommonIntellect.check.json -
hermeneia verify $d/original/MarcusIV4.WithCommonIntellect.hn -I library | diff $d/original/WithCommonIntellect.report.json -
hermeneia check-sources $d/original/MarcusIV4.WithCommonIntellectAndState.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/WithCommonIntellectAndState.check.json -
hermeneia verify $d/original/MarcusIV4.WithCommonIntellectAndState.hn -I library | diff $d/original/WithCommonIntellectAndState.report.json -
hermeneia check-sources $d/original/MarcusIV4.WithSources.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/WithSources.check.json -
hermeneia verify $d/original/MarcusIV4.WithSources.hn -I library | diff $d/original/WithSources.report.json -
hermeneia check-sources $d/original/MarcusIV4.WithStateBridge.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/original/WithStateBridge.check.json -
hermeneia verify $d/original/MarcusIV4.WithStateBridge.hn -I library | diff $d/original/WithStateBridge.report.json -
hermeneia check-sources $d/reviewed/MarcusIV4.AsWritten.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/AsWritten.check.json -
hermeneia verify $d/reviewed/MarcusIV4.AsWritten.hn -I library | diff $d/reviewed/AsWritten.report.json -
hermeneia check-sources $d/reviewed/MarcusIV4.WithCommonIntellect.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/WithCommonIntellect.check.json -
hermeneia verify $d/reviewed/MarcusIV4.WithCommonIntellect.hn -I library | diff $d/reviewed/WithCommonIntellect.report.json -
hermeneia check-sources $d/reviewed/MarcusIV4.WithCommonIntellectAndState.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/WithCommonIntellectAndState.check.json -
hermeneia verify $d/reviewed/MarcusIV4.WithCommonIntellectAndState.hn -I library | diff $d/reviewed/WithCommonIntellectAndState.report.json -
hermeneia check-sources $d/reviewed/MarcusIV4.WithSources.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/WithSources.check.json -
hermeneia verify $d/reviewed/MarcusIV4.WithSources.hn -I library | diff $d/reviewed/WithSources.report.json -
hermeneia check-sources $d/reviewed/MarcusIV4.WithStateBridge.hn -I library --edition Long=fixtures/blind-trial/thoughts/passage.txt | diff $d/reviewed/WithStateBridge.check.json -
hermeneia verify $d/reviewed/MarcusIV4.WithStateBridge.hn -I library | diff $d/reviewed/WithStateBridge.report.json -
```

Each `diff` prints nothing. `cargo test --offline --test e15_acceptance` runs all of them and checks the tables above against the files.
