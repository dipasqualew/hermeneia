# Typed modules

A typed module is a `.hn` file for reconstructing an argument whose moves are to be checked in Lean, under a calculus that you name ([decision 002](decisions/002-lean-derivability.md)). It has quantifiers, types, and separate declarations for what the text says, what the editor adds and what is claimed to follow. You never write Lean.

```sh
hermeneia resolve ENTRY.hn [-I LIBRARY] [-o RESOLVED.json]
```

`resolve` settles every name, type, permission and ground, and prints the result as JSON. **It judges no claim.** The status `resolved` means that the reconstruction is well formed. Running the evidence through Lean is [E13-04](issues/pending/E13-04-paired-runs.md).

Typed modules are separate from the [modules](modules.md) that `compile` and `check` read, whose syntax is unchanged. The first line tells them apart, `typed module NAME` or `module NAME`, and neither kind can import the other. No existing file needs to change.

## An example

[`fixtures/aristotle/`](../fixtures/aristotle/README.md) has one argument in two runs. The vocabulary and the argument are shared modules:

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
| `suppose` | Supposes something, for a later `someElim`. |
| `andIntro left, right` | Joins two steps. |
| `impliesElim conditional, condition` | Draws the result of a conditional. |
| `everyElim universal with s` | Says of `s` what holds of everything. |
| `someIntro instance with s` | Says of something what holds of `s`. |
| `someElim existential, supposition, conclusion with w` | Keeps the conclusion and drops the supposition about `w`. |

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
- **Left to you.** Whether a quotation is in the passage. `resolve` does not read the passage.

## The result

| Field | Meaning |
| - | - |
| `status` | `resolved`, or a failure as for [`check`](modules.md#errors): `syntax_error`, `declaration_error` or `read_error`, with `diagnostics` and nothing else. The first fault stops the run. |
| `entry`, `hermeneutic`, `enabled_rules`, `assumed` | The selection, with full names. |
| `modules` | Every module after those it imports, with its declarations. Each name in a formula is a full name, and each argument says whether it is a `variable`, `witness` or `subject`. Definitions are not expanded. |
| `moves` | Each claim with its grounds in `from` and the `evidence` offered for it, or an empty list. |

A ground has a `role`, and a `standing`: `assumed`, `not_assumed`, or `claimed` for an earlier claim, which stands or falls with its own evidence. The exit codes are those of `check`.

## Errors

These codes are for typed modules. Those for imports, names, arity and circular imports are as in [other modules](modules.md#errors).

| Code | Meaning |
| - | - |
| `syntax_error` | The line does not fit the grammar. |
| `unbound_name` | A name matches nothing visible here, such as an undeclared definition or one whose module is not imported. |
| `type_mismatch` | An argument, or the thing that a subject denotes, has the wrong type. |
| `restricted_sense` | A sense is used under a hermeneutic that `only_under` excludes. |
| `circular_justification`, `forward_reference` | A definition, claim or step rests on itself, or on something later. |
| `missing_hermeneutic`, `unknown_hermeneutic` | The entry selects none, or one that does not exist. |
| `unknown_rule`, `wrong_application` | No such rule, or a step gives it the wrong number of steps or subjects. |
| `invalid_selection`, `duplicate_selection` | `assume` names something other than a premise or commitment, or something is selected twice. |
| `missing_source` | A premise has no `source`. |
| `duplicate_variable` | A variable, parameter, witness or thing takes a name already in use there. |
| `invalid_ground`, `expected_claim`, `expected_edition`, `expected_predicate`, `expected_primitive`, `expected_subject`, `expected_type` | A name means the wrong kind of declaration. |
