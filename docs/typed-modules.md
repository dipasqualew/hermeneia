# Typed modules

A typed module is a `.hn` file for reconstructing an argument whose moves are to be checked in Lean, under a calculus that you name ([decision 002](decisions/002-lean-derivability.md)). It has quantifiers, types, and separate declarations for what the text says, what the editor adds and what is claimed to follow. You never write Lean.

```sh
hermeneia resolve ENTRY.hn [-I LIBRARY] [-o RESOLVED.json]
hermeneia check-sources ENTRY.hn --edition NAME=PASSAGE.txt... [-I LIBRARY] [-o CHECK.json]
hermeneia verify ENTRY.hn [-I LIBRARY] [-o REPORT.json] [--text REPORT.txt] [--html PAGE.html] [--obligations DIR]
hermeneia replay ENTRY.hn... -o DIR [-I LIBRARY]
hermeneia vocabulary [WORDS]... -I DIR [-I DIR]... [--json] [-o FILE]
hermeneia packet --typed --hermeneutic classical [-I LIBRARY] [--disable-rule NAME]...
```

`resolve` settles every name, type, permission and ground, and prints the result as JSON. **It judges no claim.** The status `resolved` means that the reconstruction is well formed. [`verify`](#verifying) does the same, then has Lean judge each claim by the evidence offered for it. [`check-sources`](translation-review.md#4-reviewing-typed-modules) compares its quotations with your copies of the editions. [`vocabulary`](#looking-up-a-sense) finds senses to reuse, and [`packet --typed`](#asking-a-model-for-one) asks a model to write the modules.

Typed modules are separate from the [modules](modules.md) that `compile` and `check` read, whose syntax is unchanged. The first line tells them apart, `typed module NAME` or `module NAME`, and neither kind can import the other. No existing file needs to change.

## An example

[`fixtures/aristotle/`](../fixtures/aristotle/README.md) has one argument in two runs, and three more arguments. The vocabulary and the argument are shared modules:

```hn
type Thing
  note "Whatever the terms can be true of. There is always at least one thing, but it need not be A or B."
```

```hn
premise every_B_is_A: every x: Thing, B(x) implies A(x)
  source "every B is A" at 1069..1081 in Jenkinson "I.2 25a17"
```

```hn
commitment some_B_exists: some x: Thing, B(x)
```

An entry module selects the calculus, its rules and the grounds, and can offer evidence. The run without the commitment ends like this:

```hn
assume every_B_is_A

countermodel nothing_is_B of some_A_is_B
```

The run with it also has `assume some_B_exists`, and a derivation instead:

```hn
  step if_b: B(b) implies A(b) by everyElim every_one with b
  step b_is_A: A(b) by impliesElim if_b, b_is_B
```

## Selecting

| Line | Meaning |
| - | - |
| `typed module NAME` | Must come first, and match the file name of an imported module. |
| `import NAME` | Makes the declarations of a typed module visible here. Looked up as for [other modules](modules.md#declarations). |
| `hermeneutic classical` | The calculus. The entry module must select one, and `classical` is the only one so far. |
| `enable RULE` | Permits an [inference rule](decisions/002-lean-derivability.md#the-fragment-as-implemented) of the calculus. |
| `assume NAME` | Makes a premise or commitment available as a ground. |

**Importing selects nothing.** Only the selections of the entry module count. Those of an imported module have no effect.

## Declarations

| Line | Meaning |
| - | - |
| `edition NAME` | A text that sources quote. Takes `work`, `translator`, `url` and `passage` lines, each with a string. `passage` names the saved text. |
| `type T` | A type of thing. It always has at least one, so a class that might be empty must be a predicate. |
| `subject s: T` | A particular thing. |
| `primitive P(x: T, y: U)` | A predicate sense with no definition. |
| `define P(x: T) := FORMULA` | A predicate sense with a definition. |
| `premise NAME: FORMULA` | Something that the text asserts. It needs a `source`. |
| `commitment NAME: FORMULA` | Something that the editor adds. It cannot have a `source`. |
| `claim NAME: FORMULA` | A move that the text makes. It needs no evidence: without any it is listed as unproved. |
| `derivation NAME of CLAIM` | Proposed steps to the claim. |
| `countermodel NAME of CLAIM` | A proposed model in which the grounds are true and the claim false. |

The full name of a declaration, such as `Aristotle.Conversion.some_A_is_B`, is its ID. Indented lines belong to the declaration above them:

| Line | Where | Meaning |
| - | - | - |
| `note "…"` | Any | An explanation or interpretive choice. |
| `source "WORDS" at START..END in EDITION "LOCATOR"` | All but editions, commitments and evidence | The words and their place. Offsets count as in a [narration](language.md#source-spans). A declaration can have several. |
| `only_under NAME, NAME` | `primitive`, `define` | The only hermeneutics that may use this sense. |
| `from NAME, NAME` | `claim` | The grounds that the text gives: premises, commitments and earlier claims. |
| `adds NAME, NAME` | Evidence | Grounds that the evidence needs and the text does not give. |
| `witness w: T` | `derivation` | A name for an unknown thing. |
| `step ID: FORMULA by REASON` | `derivation` | One step, with what it concludes. |
| `thing a: T` | `countermodel` | A thing in the model. |
| `denotes SUBJECT, THING` | `countermodel` | Which thing a declared subject is. |
| `fact P(a, b)` | `countermodel` | A primitive that is true of these things. What is not listed is false. |

A reason is one of these. It names earlier steps of the same derivation, and `with` names a subject or witness.

| Reason | Meaning |
| - | - |
| `ground NAME` | Repeats a ground in `from` or `adds`. |
| `suppose` | Supposes something, for a later `someElim` or `notIntro`. |
| `andIntro left, right` | Joins two steps. |
| `impliesElim conditional, condition` | Draws the result of a conditional. |
| `everyElim universal with s` | Says of `s` what holds of everything. |
| `someIntro instance with s` | Says of something what holds of `s`. |
| `someElim existential, supposition, conclusion with w` | Keeps the conclusion and drops the supposition about `w`. |
| `andElimLeft conjunction`, `andElimRight conjunction` | Takes the first or the second half of an `and`. |
| `notIntro supposition, affirmation, denial` | Denies the supposition and drops it, because the other two steps contradict each other: `denial` is `not` followed by what `affirmation` says. |

## Shared vocabulary

Senses that belong to no single work are typed modules in [`library/`](../library). Pass `-I library` and import them:

| Module | Declares |
| - | - |
| `Std.Kinds` | The type `Creature`, for people and other animals |
| `Std.Ownership` | `Owns(owner, owned)` |
| `Std.Kinship` | `FatherOf(father, child)`, and `IsAFather(x)`, defined from it |
| `Std.Things` | The type `Thing`, for anything that can be spoken of, and `Other(x, y)`: x is other than y |
| `Std.Causation` | `CauseOf(cause, effect)`, and `CausedFromOutside(x)`: something other than x is a cause of it |
| `Std.Parts` | `PartOf(part, whole)`, and `Divisible(x)`: x has a part that it is other than |

These modules have no premises, quotations or selections. Premises, subjects and the words quoted stay with the work, as in [`fixtures/euthydemus/`](../fixtures/euthydemus/README.md). An import is not passed on, so a module that names `Creature` imports `Std.Kinds` itself.

To use one, import its module and the one with its types, then run the command with `-I library`. [`Ethics.I.Propositions`](../fixtures/ethics-lean/Ethics.I.Propositions.hn) says `CausedFromOutside(s)` of a substance after these lines:

```hn
import Std.Things
import Std.Causation
```

To add a sense, declare it in a module of your own, as a `primitive` or built from others with `define`. If two imported modules have a sense with the same name, use the full name. [`fixtures/vocabulary/`](../fixtures/vocabulary/README.md) does both.

### Looking up a sense

```sh
hermeneia vocabulary possessive -I library -I fixtures/euthydemus
```

This searches the typed modules directly inside each directory, and lists types, subjects, primitives and definitions. A full name finds that one alone. Otherwise a sense is found if its name, note and quotations contain every word given, in upper or lower case, and one with exactly that name comes first. Without words, everything is listed.

| Line | Field with `--json` | Meaning |
| - | - | - |
| The first | `id`, `role`, `signature` | The full name, and the types of the arguments. `primitive` means that there is no definition. |
| Stands for | `definition` | The formula of a definition. |
| Note, Source | `note`, `sources` | As declared. |
| Declared at | `module`, `span` | The place in the `.hn` file. |
| Depends on | `depends_on` | The types, subjects and senses that it names itself. |
| Permitted under | `permitted_under`, `restricted_by` | The hermeneutics that may use it, counting every restriction it inherits, and the senses that restrict it. `null` means any. |
| Used by | `uses` | Each declaration that uses it, with the words that it quotes. `through` names the definition that brings the sense in, if it is not named directly. For a type, only direct uses are listed. |

Only the directories given are searched, for uses and for imports. A module that is faulty, or imports a faulty one, is left out: `status` is then `incomplete`, the fault goes to stderr, and the exit code is `1`, or `2` if a file cannot be read. No match is not an error.

The lookup selects no hermeneutic, so it shows restrictions without enforcing them. `resolve` and `verify` do.

## Asking a model for one

`packet --typed` prints Markdown instructions for a language model. Paste them into a separate chat with your passage, and save each file of the reply under its name. Hermeneia never contacts a model.

```sh
hermeneia packet --typed --hermeneutic classical -I library --disable-rule notIntro > packet.md
```

- **You choose the logic first.** Every rule of the calculus is enabled except those given to `--disable-rule`. The packet names no disabled rule, and tells the model to leave a claim open if it would need another one.
- **`-I LIBRARY`** offers the types, subjects and predicate senses of the typed modules in one directory, with their notes. Give the same directory to `resolve` and `verify`. Senses that the calculus may not use are left out. So are premises, claims, quotations and uses, but a note is printed as it is, so check that none gives an answer away.
- **The packet has no path.** If a module in the directory is faulty, there is no packet, and the exit code is as for `vocabulary`.
- **The worked example** is two runs of a small argument written for the packet, with a claim left open. [The recorded packet](../fixtures/translation-packet/README.md) shows it.

The reply is a proposal. `resolve` and `verify` do not compare its quotations with the passage. `check-sources` does, and [the review guide](translation-review.md#4-reviewing-typed-modules) covers what no command can check.

## Grammar of formulas

```ebnf
formula     = conjunction [ "implies" formula ] ;
conjunction = operand { "and" operand } ;
operand     = "not" operand
            | ( "every" | "some" ) ident ":" name "," formula
            | "(" formula ")"
            | name "(" [ name { "," name } ] ")" ;
```

- `not` binds tighter than `and`, and `and` tighter than `implies`. A quantifier reaches as far right as it can, so use parentheses to end it sooner.
- An argument is the nearest thing with that name: a bound variable, then a witness, then a subject. A variable cannot take the name of another variable or witness around it.
- `and`, `by`, `every`, `implies`, `not`, `of`, `some` and `with` cannot be names.
- Nesting is limited to 32.
- Each instruction is one line. Comments, strings, names and visibility work as in [other modules](modules.md#grammar).

## What is enforced

- **Permission.** A sense with `only_under` can be imported and defined upon, but no proposition or evidence can use it under another hermeneutic. A definition passes on the restrictions of everything it is built from, so an alias frees nothing.
- **Order.** A claim, with its evidence, cannot rest on itself, or on a premise or claim that comes later: further down the same module, or in a module that imports the claim's. Commitments have no place in the text, so they can be anywhere.
- **Grounds.** `from` and `adds` only cite. A premise or commitment that the entry does not assume is reported as `not_assumed`, and no evidence can use it.
- **Left to Lean.** Whether a step follows, whether its rule is enabled, whether it uses only cited grounds, and whether a countermodel does what it says. `resolve` accepts all of these.
- **Left to the source check.** Whether a quotation is in the edition, at that span. `resolve` and `verify` read no passage, and [`check-sources`](translation-review.md#4-reviewing-typed-modules) reads nothing else. Neither affects the other.
- **Left to you.** Whether a formula says what its quotation says.

## The result

| Field | Meaning |
| - | - |
| `status` | `resolved`, or a failure as for [`check`](modules.md#errors): `syntax_error`, `declaration_error` or `read_error`, with `diagnostics` and nothing else. The first fault stops the run. |
| `entry`, `hermeneutic`, `enabled_rules`, `assumed` | The selection, with full names. |
| `modules` | Every module after those it imports, with its declarations. Each name in a formula is a full name, and each argument says whether it is a `variable`, `witness` or `subject`. Definitions are not expanded. |
| `moves` | Each claim with its grounds in `from` and the `evidence` offered for it, or an empty list. |

A ground has a `role`, and a `standing`: `assumed`, `not_assumed`, or `claimed` for an earlier claim, which stands or falls with its own evidence. The exit codes are those of `check`.

## Verifying

`verify` turns each piece of evidence into a Lean file, has the [checker](decisions/002-lean-derivability.md#obligations-and-the-audit) judge it, and reports the outcome of each claim. It needs the pinned Lean ([setup](../README.md#setup)), and no network. [The walkthrough](demo/E13.md) shows two complete reports.

| Outcome | Meaning |
| - | - |
| `verified` | A derivation checked, under the enabled rules and from the grounds in its scope. |
| `unwarranted_in_scope` | A countermodel checked, so no derivation leads from the grounds in its scope to the claim. This is a hermeneutical leap, relative to those grounds. |
| `rejected_step` | The derivation has a step that does not hold, and nothing else settles the claim. This does not show a leap. |
| `unresolved` | Nothing settles the claim: there is no evidence, the countermodel is not one, or the evidence needs an earlier claim that is not verified. |
| `not_judged` | Lean could not be run or failed. The `status` is then `backend_error` and the exit code `3`. |

If a claim has several pieces of evidence, each is judged, and one accepted derivation is enough. A countermodel can be accepted beside it, because its scope can be smaller.

- **Scope.** Evidence is judged on the grounds in `from` and `adds`, without any that the entry does not assume. Other assumed grounds are listed in `not_considered`.
- **Earlier claims.** A derivation can use one only once it is verified. A countermodel has to make it true, whether or not it is verified, and the report says which ones it grants.
- **Broken steps.** A claim that needs an unverified one is `unresolved`, or `not_judged` if Lean failed there. Its `held_up_by` names the claims where the trouble starts, however many files away. Only what the last step depends on counts, not the order of the text. Claims that do not need the broken step are judged as usual, and so is another derivation of the same claim. [`fixtures/broken-steps/`](../fixtures/broken-steps/README.md) shows each case.
- **Definitions are abbreviations.** Each is replaced by its formula before anything is checked, so no step has to unfold one. Evidence that becomes too large is reported as `too_large` and the claim is `unresolved`.

The JSON report has the fields of [`resolve`](#the-result), with the `status` `checked` or `backend_error`, the pinned toolchain in `lean`, and more in `moves`:

| Field | Meaning |
| - | - |
| `outcome`, `settled_by`, `reason` | The outcome, the evidence that settles it, and why. |
| `held_up_by` | For a claim whose evidence waits, the claims where the trouble starts. |
| `rests_on` | The premises and commitments behind a verified claim, through earlier claims. |
| `open_target` | For a claim that no evidence has a Lean file for, the `file` that states it and a `map` as below. `--obligations` saves the file. It has no proof, Lean is not run on it, and it is no verdict. |
| `evidence[].result` | `accepted`, `rejected`, `waiting` (`for` lists the open claims), `too_large` or `backend_error`. |
| `evidence[].used`, `rules` | Each ground that a derivation uses, with the steps that cite it and the steps that consume those. The rules it applies. |
| `evidence[].problem` | The first thing wrong: a `code`, a `message`, the `step`, what was `expected` and found (`actual`), and the place. Bound variables are called `_1`, `_2` and so on, from the outermost. |
| `evidence[].scope`, `not_assumed`, `not_verified`, `restate_target`, `definitions` | The scope, the cited grounds left out of it, the earlier claims in it that are not verified, those that say the same as the claim, and the definitions replaced. |
| `evidence[].obligation` | The name of the Lean file, and a `map` from its lines to IDs, places in `.hn` files and quoted words. |

`--html` writes this report as a page too, and `hermeneia view` turns a saved one into [a page](../README.md#usage). It starts with the dependencies between the claims and the steps that apply each rule. Give `view` two of them to [compare the same claims](../README.md#usage). `compare` reads only reports from `check`.

### Several entries at once

`replay` verifies each entry on its own, and one that fails does not stop the others. `-o` names a new or empty directory. Each entry gets a folder there, named after its file, with `report.json`, `report.txt`, `report.html` and `obligations/`. [The corpus review](demo/E14.md) shows a complete run.

`summary.txt`, which is also printed, and `summary.json` repeat what the reports say:

| Field | Meaning |
| - | - |
| `outcomes` | How many claims have each outcome. |
| `failed` | How many entries have a `status` other than `checked`. |
| `runs` | Each entry's `name`, `status` and `moves`: the `claim`, `outcome`, `settled_by`, `held_up_by`, and the words that it quotes in `sources`. |

## Errors

These codes are for typed modules. Those for imports, names, arity and circular imports are as in [other modules](modules.md#errors).

| Code | Meaning |
| - | - |
| `syntax_error` | The line does not fit the grammar. |
| `unbound_name` | A name matches nothing visible here, such as an undeclared definition or one whose module is not imported. |
| `ambiguous_name` | Several visible declarations have the name. The message lists their full names. |
| `duplicate_module` | From `vocabulary`: two files declare a module with the same name. |
| `type_mismatch` | An argument, or the thing that a subject denotes, has the wrong type. |
| `restricted_sense` | A sense is used under a hermeneutic that `only_under` excludes. |
| `circular_justification`, `forward_reference` | A definition, claim or step rests on itself, or on something later. |
| `missing_hermeneutic`, `unknown_hermeneutic` | The entry selects none, or one that does not exist. |
| `unknown_rule`, `wrong_application` | No such rule, or a step gives it the wrong number of steps or subjects. |
| `invalid_selection`, `duplicate_selection` | `assume` names something other than a premise or commitment, or something is selected twice. |
| `missing_source` | A premise has no `source`. |
| `duplicate_variable` | A variable, parameter, witness or thing takes a name already in use there. |
| `invalid_ground`, `expected_claim`, `expected_edition`, `expected_predicate`, `expected_primitive`, `expected_subject`, `expected_type` | A name means the wrong kind of declaration. |
