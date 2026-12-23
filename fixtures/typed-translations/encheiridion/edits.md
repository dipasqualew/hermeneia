# Edits to the typed *Encheiridion* reconstruction

[`original/`](original) has the five modules of [`raw_response.txt`](raw_response.txt), character for character. [`reviewed/`](reviewed) has the version to read. There were no follow-up turns.

## First attempt

| Command | `AsWritten` | `WithSocrates` |
| - | - | - |
| `check-sources` | `passed` | `passed` |
| `resolve` | `resolved` | `resolved` |
| `verify`, `death_not_terrible` | `unwarranted_in_scope` | `verified` |
| `verify`, `disturbed_by_opinions` | `unwarranted_in_scope` | `unwarranted_in_scope` |

There were no diagnostics, although the model had counted the spans by hand and asked for them to be checked. The results are saved in `original/` as `*.check.json` and `*.report.json`.

## Changes

One decision, which changes two files. `Terms`, `Additions` and `WithSocrates` are unchanged.

| Declaration | Original | Reviewed | Reason |
| - | - | - | - |
| `death_not_terrible` in `Argument` | `from socrates_would_see, opinion_is_terrible` | `from socrates_would_see`, and a note that says why | The experiment asks what the conditional gives by itself. It is doubtful whether the last clause supports this claim, and no evidence uses it. |
| `socrates_afraid` in `AsWritten` | Also has the opinion, with three facts about it | Has only death and Socrates, with two facts | Follows from the first change. The opinion is no longer in the scope. |

**This narrows the question. It does not correct a fault.** The original countermodel already makes the conditional true, so it shows the same gap. No verdict changed, and the reviewer added no premise, commitment, step or fact.

## Replay

From the root of the repository:

```sh
d=fixtures/typed-translations/encheiridion/reviewed
hermeneia check-sources $d/Encheiridion5.AsWritten.hn -I library --edition Long=fixtures/translations/encheiridion/passage.txt
hermeneia verify $d/Encheiridion5.AsWritten.hn -I library | diff $d/AsWritten.report.json -
hermeneia verify $d/Encheiridion5.WithSocrates.hn -I library | diff $d/WithSocrates.report.json -
hermeneia view $d/AsWritten.report.json $d/WithSocrates.report.json -o comparison.html
```

`diff` prints nothing. The same commands work for `original/`. `cargo test --test typed_translation` replays both.
