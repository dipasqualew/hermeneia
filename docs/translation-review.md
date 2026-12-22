# Reviewing a translation

A narration can quote a passage accurately and still say something the passage does not. So a review has two parts. `check-translation` compares the quoted words with the passage. A person compares each atom with the words it quotes.

Neither part judges the argument. `compile` does that, and a review never changes its result.

## 1. Check the words

Keep the reply as it arrived before you change anything. Save its program and check it against the exact text that was translated:

```sh
hermeneia check-translation program.hn --passage passage.txt
```

stdout has a JSON result, or `-o CHECK.json` writes it to a file. Each defect is also one line on stderr, with its place in the program and its atom ID.

| Code | Defect |
| - | - |
| `T001` | The atom has no `source` line, or its quotation is blank. |
| `T002` | The passage does not have the quotation. |
| `T003` | The passage has the quotation, but the span given selects other characters. The message shows them and every place where the quotation does occur. |
| `T004` | The span goes past the end of the passage. |
| `T005` | The atom's quotation does not have the marker, or the marker is blank. |

`status` is `passed`, `defects_found` or `syntax_error`. The exit code is `0` when nothing is wrong, `1` for a defect or a syntax error, and `2` when a file cannot be read. The command takes no reading and does not look at the header.

- **The comparison is exact.** Case, spaces, line breaks, curly quotes and accents all count. Nothing is normalised.
- **Spans** count Unicode scalar values from 0, with an exclusive end ([Source spans](language.md#source-spans)). They are optional. Quotations can overlap, leave gaps and come in any order.
- **`occurrences`** lists every place where the passage has the quotation.

To repeat a span check by hand, select the characters `START..END` and compare them with the quotation:

```sh
python3 -c 'import sys; print(repr(open(sys.argv[1], encoding="utf-8", newline="").read()[int(sys.argv[2]):int(sys.argv[3])]))' passage.txt 45 77
```

The command cannot tell whether:

- a quotation with several `occurrences` stands for the right one, even when its span selects one of them exactly
- a match is a whole word: `so` is found in `also`
- the passage has words that no atom quotes
- the atom says what the quotation says

## 2. Check the meaning

Read the passage first, then each atom beside its quotation. Give each question an answer, even when it is “none found”.

| Check | Question |
| - | - |
| Omissions | Does the passage say something that no atom records? |
| Segmentation | Does each atom say one thing, in the order of the passage? Would another division change which atoms are neighbours? |
| Referents | Is each name and pronoun the right person or thing? Is one name used for each throughout? Is each repeated quotation the right occurrence? |
| Speaker | Is a reported claim, question or promise still attributed, and not stated as fact? |
| Negation | Is every denial kept, with the right scope? |
| Modality | Are “may”, “must” and “never” kept, and nested in the right order? |
| Inference markers | Is every “therefore” or “because” recorded? Does any marker present an inference that the passage does not? |
| Uncertainties | Does each note describe a real doubt? Is any doubtful choice presented as certain? |
| Invented premises | Does any atom give a reason, cause or generalisation that its words do not? Look inside predicate names and strings too. |

For a finding, name the atom, quote the words that matter and explain the difference between them. A vocabulary warning or a leap is not a finding. A new predicate can be faithful, and a familiar one can be wrong.

### If there is a reconstruction

Sort each definition, assumption and step of the [modules](modules.md) into one of these groups. A `source` or `cited_grounds` line records what the text appeals to and supports nothing by itself.

| Group | Meaning |
| - | - |
| Cited words | The text says this. Quote it and compare. |
| Editorial assumption | A premise that the text does not state. It must be labelled as proposed and be enabled only by its own entry module. |
| Supplied step | An intermediate step that the translator added. Say what it follows from. |

## 3. Record the review

Save the review as `review.md` beside the program. Copy this format:

```markdown
# Review of NAME

- Passage: file, edition and locator
- Original reply: file, and whether a model or a person wrote it
- Reviewed program: file
- Reviewer and date:

## Source check

The command, and each defect in the original and in the reviewed program.

## Atoms

| Atom | Words | What the atom says | Judgement |
| - | - | - | - |

## Checks

| Check | Finding in the original |
| - | - |
| Omissions | |
| Segmentation | |
| Referents | |
| Speaker | |
| Negation | |
| Modality | |
| Inference markers | |
| Uncertainties | |
| Invented premises | |

## Reconstruction

| Item | Group | Reason |
| - | - | - |

## Repairs

| Atom | Original | Reviewed | Reason |
| - | - | - | - |

## Remaining doubts

## Compiler report

The command that reproduces it. The report is a separate file, and the review does not restate its judgements as its own.
```

Write “none” where there is nothing to report. Never edit the original reply: put each repair in the reviewed program and list it. Then run `check-translation` again and `compile` the reviewed program.

[The worked review](../fixtures/translation-review/review.md) finds an invented reason that passes the source check. [Its controls](../fixtures/translation-review/README.md) show each defect.
