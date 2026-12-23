# Protocol of the blind trial

Registered on 23 December 2026, before any translation, by the commit that adds this file. **It is not edited afterwards.** Anything done differently is recorded in [`deviations.md`](deviations.md).

**Question:** how far do the existing rules settle the inferences of unfamiliar passages, and how much does the result depend on who reconstructed them?

Four passages, each reconstructed twice, make eight attempts. This is a small pilot. It cannot show how the method does on texts in general, and it does not rank models.

## 1. What is frozen

The base is commit `5780580502580c2c50585be97466385516d1fbc81f8478fe22d8b1b9a492d535`. These Git object IDs identify the same contents if the commit is rebased:

| Path | Object | What it fixes |
| - | - | - |
| `src` | `832eac2389edb3ca3c72c7bbccf8190560d749f2d5c39e030ddfde5d7516fd0a` | The calculus, the packet and the commands |
| `lean` | `4d4ccfaada9f569831239cb2192dd46e649339889fa432eee3da239684835ac1` | The Lean side of the checker |
| `library` | `09d16dc00fa2ac98c219d510aac2a1c56febe49be164f0b794b7c086cabdae7b` | The shared definitions |
| `lean-toolchain` | `bc9de6ae5977056822267c05a763ea0f15a0ee1a5cc55e7dc0c7941547be77c9` | `leanprover/lean4:v4.37.1` |
| `Cargo.lock` | `13f5cacab0db64b5f08224110aaaafb00550857aae294127142fdb26600ed18f` | The Rust dependencies |
| `docs/translation-review.md` | `45301d40543d295e68df9d1a70fa6b2286002704debdd0c1a0e49cde00cee029` | The review procedure |

Before each stage, run `git rev-parse HEAD:src`, and the same for the other paths, and compare. A difference is a deviation.

- **Calculus:** `classical`, with all eight rules enabled: `andIntro`, `impliesElim`, `everyElim`, `someIntro`, `someElim`, `andElimLeft`, `andElimRight` and `notIntro`. No rule is added, removed or changed during the trial.
- **Shared definitions:** the typed modules `Std.Kinds`, `Std.Kinship` and `Std.Ownership`, as the packet lists them. They are not changed. Their notes say nothing about the passages.
- **Packet:** [`packet.md`](packet.md), the output of `hermeneia packet --typed --hermeneutic classical -I library`. It is the same, byte for byte, as the one used in [E15](../typed-translations/encheiridion/packet.md).

**What an attempt may add:** its own types, subjects, predicates and definitions. Each is counted separately ([part 5](#5-what-is-measured)). A definition that hides a premise is a fault for the review.

## 2. The sample

| Passage | Work | Words | Materials |
| - | - | - | - |
| `thoughts` | Marcus Aurelius, *Thoughts* IV.4 | 181 | [source](thoughts/source.md), [text](thoughts/passage.txt) |
| `principles` | Berkeley, *Principles of Human Knowledge* I.4 | 118 | [source](principles/source.md), [text](principles/passage.txt) |
| `utilitarianism` | Mill, *Utilitarianism* IV, third paragraph | 198 | [source](utilitarianism/source.md), [text](utilitarianism/passage.txt) |
| `chuang-tzu` | Chuang Tzŭ XVII, on the bridge | 142 | [source](chuang-tzu/source.md), [text](chuang-tzu/passage.txt) |

**A passage had to:**

- come from a work that no fixture, packet example or control in this repository uses
- argue for something, with at least one word that marks an inference, or a question used as a reason
- be a whole section, paragraph or exchange of at most 200 words, so that nobody chose where to cut the argument
- be in English, in a public-domain edition that can be named
- differ from the others in author and in the way it argues

**Whether the logic can express the argument was not a condition.** A passage that it cannot express is a result.

**Considered and left out:**

| Text | Reason |
| - | - |
| Epictetus, Plato's *Euthydemus* and *Euthyphro*, Aristotle's *Prior Analytics*, Spinoza's *Ethics*, Nietzsche's *Genealogy*, Job | Already used in this repository, which rules out every control of E5, E14 and E15 |
| Epicurus, *Letter to Menoeceus*, on death | The same subject as the E15 control |
| Lucretius, *On the Nature of Things* | Verse. Downloaded, but no passage was read |
| Mencius | The edition at hand is an anthology. A brief search found no passage, and it was not pursued |

**How far the choice was blind.** Claude chose the passages by hand and already knew these works and some of the published debate about them. No reconstruction, formula or verdict was attempted or written down before registration. A sense of how a passage would turn out may still have affected the choice.

No passage is replaced or dropped, whatever happens to it.

## 3. The translators

| | Translator A | Translator B |
| - | - | - |
| Model | `claude-opus-5-6` | `claude-sonnet-5-6` |
| Session | A new one for each passage | A new one for each passage |

Two models, so that the attempts differ by more than chance. They have the same maker and probably share training data, so **their agreement is weak evidence** that a reading is right. Either may have met these texts and commentaries on them. Blind means only that neither sees the other's answers or an expected verdict.

### What each receives

`PASSAGE/message.md`, and nothing else. Both translators get the same file. It is made from:

1. `packet.md`
2. an empty line, a line with `---` and an empty line
3. `PASSAGE/request.txt`, which names the work and place and says nothing about the argument
4. an empty line, the heading `## Passage` and an empty line
5. `PASSAGE/passage.txt`

`cargo test --offline --test blind_trial` rebuilds each message from its parts. The `source.md` files and this protocol are not sent.

### The run

With the client Claude Code 2.1.357, from a new empty directory outside the repository, once for each passage and model:

```sh
claude -p --model MODEL --effort high --safe-mode --tools "" --no-session-persistence --system-prompt "You are a helpful assistant." --output-format json < message.md
```

- **One reply counts, the first.** There is no follow-up turn. A refusal, an incomplete reply or one without modules is an attempt, and is saved.
- **Only a run that returns no reply** may be repeated, for example after a network error. Each one is logged as a deviation. If there is still no reply after three runs, the attempt is reported as missing and stays outstanding.
- **Any other model that took part**, according to `modelUsage`, is a deviation.
- Temperature and any context that the client adds are unknown.

Both commands were tried before registration with the message “Reply with the word ready.”, to see that the models and options are available. Neither model has been given the packet with any of these passages.

## 4. From reply to record

Attempts are saved in `fixtures/typed-translations/PASSAGE-a/` and `PASSAGE-b/`, in the format of [E15](../../docs/translation-review.md#5-recording-the-work).

1. **Save all eight replies** and their `model.txt` before opening any for review.
2. **Extract the modules** to `original/`. Each fenced `hn` block becomes the file that its heading names, unchanged. If there is no such name, use the one in its `typed module` line, and log it.
3. **Check the first attempts.** Every module with a `hermeneutic` line is an entry. Run `check-sources`, `resolve` and `verify` on each, and save the results, failures included. Commit before any review.
4. **Review** each attempt with [the guide](../../docs/translation-review.md#4-reviewing-typed-modules). The reviewer has the passage, the attempt and its results, and **does not open the other attempt at the passage until both reviews are saved**. Record who reviewed, when, and how long it took. If one reviewer has seen both, that is a deviation.
5. **Repair a copy** in `reviewed/`:
   - Correct only what is at fault. A preference for another faithful reading goes under **Remaining doubts** and changes nothing.
   - The reviewer may complete or replace evidence, and may add a commitment in a module of its own. Both are counted as the reviewer's.
   - Never change a premise or claim in order to change a verdict.
   - Stop after three rounds of repair and checking. What is then unsettled stays so.
6. **Compare** the two attempts only after that, as [part 6](#6-how-the-two-readings-are-compared) says.

A review by a model is labelled as one until a person confirms it.

## 5. What is measured

For every attempt, with the first attempt and the reviewed version apart. Totals are over all eight attempts, and a missing one is counted as missing.

| Measure | Definition |
| - | - |
| Source check | `passed` or not. Wrong spans (`T003`, `T004`) are counted apart from missing or false quotations (`T001`, `T002`), because the model has to count characters without tools. |
| Resolution | Entries that are `resolved`, of all entries |
| Evidence | Derivations and countermodels that are `accepted`, of all offered |
| **First-attempt success** | Every entry passes the source check and resolves, and all evidence is accepted. An attempt without an entry, or without evidence, does not succeed. Claims left open are listed and are not failures. |
| Reviewer repairs | The changes in `edits.md`, by kind and fault, and the proof steps, commitments and countermodels that the reviewer supplied |
| Rule reuse | For each of the eight rules, the accepted derivations that apply it and the attempts that these belong to. Rules that a translator or reviewer says are missing are listed with the claim. |
| New vocabulary | Types, subjects, primitives and definitions declared, each counted apart, and the library senses used |
| Changed assumptions | Each commitment: who added it, which claims need it, and whether it is as strong as the claim |
| Limits of representation | Each place where the review finds that the formula loses something of the words, with the quotation and who noticed it first. Sorted as: alternatives (“or”), identity, number, possibility or necessity, hypothetical, or other, with a description. |

The review also says whether the first attempt was faithful. The success rate does not: a false reading can pass every check.

## 6. How the two readings are compared

Compare the reviewed versions, then repeat the comparison on the first attempts and report both.

**Baseline entries** assume no commitment. Compare those first. If an attempt has several, use the one that assumes the most premises, and log the choice. Entries with commitments are compared only where the additions mean the same.

### Align the claims

1. **By source.** Take the characters of the passage that each claim's quotations cover. Two claims may pair if they share at least half of the characters of the shorter one. Pair the largest overlap first, then the next, with each claim in one pair at most. The earlier place in the passage breaks a tie.
2. **By meaning.** Put each formula into plain words without its name or note, and make a table of the predicates that correspond. Give each pair the first label that applies:

| Label | When |
| - | - |
| `different_claim` | The two sentences do not say the same, or one is stronger. Say which and how. |
| `different_direction` | They relate the same statements, but reason and conclusion are exchanged. |
| `different_grounds` | They say the same, but their `from` lists differ in meaning. A ground that one divides in two is not a difference. |
| `comparable` | They say the same and cite the same grounds. |

A claim without a partner is `only_in_a` or `only_in_b`. Say whether the other attempt has its words as a premise, inside another claim, or not at all.

An exchange of reason and conclusion often pairs the two claims with other words. So also look for a claim of one attempt that the other has as a ground, and label the pair `different_direction`.

### Count the disagreement

The denominator is the number of **aligned items**: the pairs and the claims without a partner. **Disagreement about the reading** is the share of these that are not `comparable`. Report it for each passage and in total, as a fraction with its two numbers.

**Verdicts are compared only for `comparable` pairs:**

| Verdicts | Result |
| - | - |
| Both `verified`, or both `unwarranted_in_scope` | Same verdict |
| One of each | Opposite verdicts. The formulas or grounds must differ somewhere, so look for the reason first. |
| Either is `unresolved`, `rejected_step` or `not_judged` | Not settled |

## 7. What counts as transfer

An inference **transfers** if its pair is `comparable` and both reviewed readings get the same settled verdict from the frozen rules. **A shared leap counts as much as a shared proof**, because the question is whether the rules judge the move, not whether the author was right.

For every other aligned item, give the first reason that applies:

| Reason | When |
| - | - |
| Reading | The pair is not `comparable`, or the claim has no partner. |
| Logic | A verdict is not settled, or the claim was left out, because the argument needs a rule or form that the calculus does not have. |
| Evidence | A verdict is not settled, but nothing suggests that the calculus is too weak. |

Report transferred items over all aligned items, for each passage and in total. **There is no pass mark.** Low transfer, or no disagreement at all, is a result to publish. Transfer that needed the reviewer's repairs or commitments is reported apart from the rest.

## 8. Reporting

- Every passage and attempt appears, with the failures and the missing ones.
- The first attempts stay as they are. A later run or a changed rule is a new experiment with records of its own.
- Findings that were not planned here are welcome, and are labelled as found afterwards.
