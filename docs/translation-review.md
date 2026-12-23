# Reviewing a translation

A narration can quote a passage accurately and still say something the passage does not. So a review has two parts. `check-translation` compares the quoted words with the passage. A person compares each atom with the words it quotes.

Neither part judges the argument. `compile` does that, and a review never changes its result.

[Typed modules](typed-modules.md) are reviewed in the same two parts, with `check-sources` for the words and more questions for the person. `verify` judges those arguments, and neither part changes a verdict. [Reviewing typed modules](#4-reviewing-typed-modules) has what differs.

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

## 4. Reviewing typed modules

**A verdict is about the formulas, not about the passage.** Lean can verify a claim whose quotation is false, or one that says the reverse of an accurate quotation. So review a typed reconstruction whatever `verify` found.

### Check the words

Give `check-sources` an entry module and the saved text of each edition that it cites:

```sh
hermeneia check-sources ENTRY.hn --edition NAME=PASSAGE.txt [-I LIBRARY] [-o CHECK.json]
```

It checks every `source` line in the entry and all its imports, by the rules in [part 1](#1-check-the-words). `NAME` is the edition's full name, or the last part if no other edition has it. Repeat `--edition` for each text. **Nothing is fetched**, and the `url` and `passage` lines of an edition are not followed. Each defect is one line on stderr, with the module, the line, the code and the declaration.

| Code | Defect |
| - | - |
| `T001` | A premise or claim has no `source` line. |
| `T002` | The edition does not have the quotation. If another edition that you supplied does, the message says where. |
| `T003`, `T004` | The span selects other characters, or goes past the end. |
| `T006` | Not checked: you gave no file for the edition. |
| `T007` | Not checked: the file you gave cannot be read. |

| `status` | Exit code | Meaning |
| - | - | - |
| `passed` | `0` | Every quotation is where it says, and no premise or claim lacks one. |
| `defects_found` | `1` | The text and a quotation disagree, or evidence is missing. The exit code is `2` if the text of an edition is missing too. |
| `incomplete` | `2` | Nothing is known to be wrong, but the text of an edition is missing. |
| `syntax_error`, `declaration_error`, `read_error` | `1`, or `2` for `read_error` | A module cannot be read or parsed, or a `source` cites something that is not an edition visible there. Nothing was checked. |

`editions` in the result says which texts were `read`, `not_supplied` or `unreadable`, and `quotations` has each `source` line with its `occurrences`.

- **It is separate from `resolve` and `verify`.** It works on modules that they refuse, unless the fault is in the syntax, the imports or an edition's name. It runs no Lean.
- **It cannot check a locator**, the text of an edition against the published book, or whether the words support the formula.
- **A missing quotation is reported only for premises and claims.** A type, subject or predicate can go without one, and a commitment must.

### Check the meaning

Put each formula into plain words without looking at its name or note, then compare that sentence with the quotation. A name such as `every_B_is_A` says what the formula was meant to be. Then answer the questions of [part 2](#2-check-the-meaning), and these:

| Check | Question |
| - | - |
| Speaker | Who says the words: the author, someone in the text, or an opponent? Is a question, a quoted opinion or a supposition declared as a premise? Did anyone grant it? |
| Direction of relations | Is each argument in the right place? Who is the father, and who is the child? Is “every B is A” `B(x) implies A(x)`, and not the reverse? |
| Direction of support | Which statement is the reason, and which rests on it? “A, for B” makes B a ground of A. Does `from` point the same way as the text's “for”, “so” and “because”? |
| Modality | What became of “must”, “may” and “would have”? Does a “must” mark a conclusion or state a necessity? A material `implies` is true whenever its condition is false, so what does it lose of a hypothetical? |
| Competing senses | Which other sense could the word have? Does a note name it? Is one predicate used where the text changes sense, or do two hide a shared one? Would the other sense change the verdict? |
| Editorial assumptions | Is everything that the text does not say a `commitment`? Look for additions inside premises, definitions, types and notes. Is one as strong as the claim? |
| Additions to the cited grounds | Does `from` list only what the text cites for this move? For each name in `adds`, why does the evidence need it, and who added it? |

Say for each finding whether the source check passed and what the verdict was, so that nobody takes either for a judgement of the interpretation.

### Record it

Use [the format above](#3-record-the-review), with these changes:

- Under **Source check**, give the `check-sources` command with every edition.
- Replace **Atoms** with **Declarations**, one row for each premise and claim, and for each sense whose meaning is in doubt:

  ```markdown
  | Declaration | Words | What the formula says | Judgement |
  | - | - | - | - |
  ```

- Under **Checks**, add the seven rows above. They replace the rows with the same names.
- Under **Reconstruction**, sort each ground and supplied step into the [three groups](#if-there-is-a-reconstruction). Label each `commitment` as an **editorial assumption**, and say whether the translator or the reviewer added it.
- Under **Compiler report**, give the `verify` command.

[The worked review of a reversed relation](../fixtures/typed-review/review.md) finds a premise that is quoted exactly, passes the source check, is `verified` and says the reverse of its words.

## 5. Recording the work

A saved exchange with a model has its own directory in `fixtures/typed-translations/`, with the files that [AS-63](assumptions/review.md#translation-and-review) lists. Its `edits.md` says how much of the result the model wrote and how much a person did. Copy [the one about Epictetus](../fixtures/typed-translations/encheiridion/edits.md), and use these sections:

| Section | Contents |
| - | - |
| First attempt | A row for each claim of each entry in `original/`, before any change |
| After review | The same for `reviewed/` |
| Changes | A row for each declaration that differs, then the totals by kind |
| Who supplied what | Items kept, changed, added and removed. Name each commitment and proof step, and who added it. Give the time that the review took, or say that it was not recorded. |
| Replay | One `sh` block, with a command for every saved `.json` file |

**Results.** *Source check* is the `status` of `check-sources`, *Resolution* that of `resolve`, and *Outcome* that of the claim in `verify`. *Evidence* lists each derivation or countermodel with its `result`, or `none`. If an entry does not resolve, it has one row with `-` in the last three columns. Say below the table what each diagnostic was, and list rejected evidence and open claims there too. **Never leave out a failure because the review repaired it.**

**Changes.** Name the declaration as `Module.name`, without the first part that all the modules share. For the lines of an entry that have no name, such as `enable`, write `Module.settings`. Give the one kind that says best why it changed:

| Kind | What changed |
| - | - |
| quotation | Words, a span, an edition or a locator |
| syntax | Grammar, a name, an import or a type, so that the module resolves |
| meaning | A formula or a sense |
| grounds | What a claim cites |
| evidence | A derivation or a countermodel |
| commitment | An extra premise, added, changed or removed |
| settings | A rule enabled or a ground assumed |
| note | Only an explanation |

*Fault* is `yes` if the original was wrong, and `no` if the reviewer preferred something else. **This is the reviewer's judgement.** The totals include the kinds with none.

**Who supplied what.** An item is *changed* if any line of its declaration differs, and *kept* if none does. A proof step has the name of its derivation, and a fact or setting is its own text, so an altered fact counts as one removed and one added. Imports and editions are not counted. The premises and claims are formulas that someone wrote for the author's words, so they are counted here too.

`cargo test --offline --test e15_acceptance` finds each exchange by itself, runs its replay and compares the results and the counts with the files. It cannot check a kind, a fault or a reason.

## Worked examples

[The worked review](../fixtures/translation-review/review.md) finds an invented reason that passes the source check. [Its controls](../fixtures/translation-review/README.md) show each defect. [Those for typed modules](../fixtures/typed-review/README.md) do the same for `check-sources`.

[The review of a sentence by Epictetus](../fixtures/typed-translations/encheiridion/review.md) is about a model's real reply. The passage leaves out a premise, and two runs show what depends on it.
