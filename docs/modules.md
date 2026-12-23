# Modules

A module is a `.hn` file that declares vocabulary, principles, narrative rules or claims. A new story or system needs only modules: no Rust, and no rebuild. [Narration programs](language.md) are a separate kind of `.hn` file with their own grammar, and so are [typed modules](typed-modules.md), for arguments to be checked in Lean.

| Command | What it does with the entry module |
| - | - |
| `hermeneia compile PROGRAM.hn --hermeneutic ENTRY.hn` | Uses it as a **reading**: its enabled rules assess the narration. |
| `hermeneia check ENTRY.hn` | Checks the **claims** in it and in everything it imports, under its enabled assumptions. |

`hermeneia compare BEFORE.json AFTER.json` [compares](#comparing-two-readings) two reports from `check`. `hermeneia hermeneutics list` [finds readings](#finding-a-reading) to compile with, and `hermeneia hermeneutics show` [describes one](#inspecting-a-reading).

[`demo/E8.md`](demo/E8.md) shows both with their results.

## A reading

```text
module Readings.Icarus
import Stories.Icarus

reading icarus 1
  note "Reads the fall by what heat and height do to the wings."
enable melting
enable falling
```

The story it imports declares the vocabulary and the rules:

```text
module Stories.Icarus

primitive flies_close_to_sun(flyer)
  note "The flyer comes close to the sun on wings held together by wax."
primitive loses_wings(flyer)

rule narrative_consequence melting(x): flies_close_to_sun(x) => loses_wings(x)
  note "The heat of the sun melts the wax."
```

**Importing a module enables nothing.** Only the `enable` lines of the entry module count. Those of an imported module are ignored.

## Declarations

| Line | Meaning |
| - | - |
| `module NAME` | Must come first. The name must match the file name of an imported module: `Stories.Icarus` is in `Stories.Icarus.hn`. |
| `import NAME` | Makes the declarations of a module visible here. It is looked up next to the entry module, then in the `-I` directory. |
| `reading ID VERSION` | The ID and whole-number version that reports give when this module is used as a reading. At most one. |
| `enable NAME` | Selects a rule or an assumption. |
| `primitive P(a, b)` | A predicate with no definition. The parameters name its roles. |
| `define [LABEL] P(a) := Q(a) and not R(a)` | A predicate with a definition. A label such as `D3` is another name for it, for citations. |
| `rule KIND NAME(x): P(x) => Q(x)` | A narrative rule. It licenses a relationship of that kind. |
| `assumption NAME(x): P(x) and Q(x) => R(x)` | A formal principle, which claims can apply when it is enabled. |
| `claim NAME(x): P(x) => Q(x)` | A formal claim, with its steps on the lines below. |
| `claim NAME` | A claim whose statement could not be translated. It needs an `opaque` or `unsupported` line that says why. |
| `proposition NAME` | A statement of the work, to which its [demonstrations](#propositions-and-their-demonstrations) are linked. It has no formula and proves nothing. |

Indented lines belong to the declaration above them:

| Line | Where | Meaning |
| - | - | - |
| `note "…"` | Any declaration, `reading` | An explanation. |
| `source "…"` | Any declaration | The words of the work. |
| `cited_grounds D3, D5` | Any declaration | What the text itself appeals to. It is recorded, and grants no step. |
| `demonstrates P1` | Claim | The proposition that this claim is a demonstration of. It grants no step. |
| `unfold P(x)` | Claim | Replaces a definition with its parts. |
| `apply NAME from P(x) and Q(x)` | Claim | Applies an enabled assumption or an earlier claim. `apply *` tries every enabled assumption. |
| `opaque "…"`, `unsupported "…"` | Claim | A step that could not be translated, or a method the checker does not have. |

A rule can only license moves in a narration, and an assumption can only support claims. A module may enable both. Each command uses the kind that concerns it.

## Grammar

```ebnf
module      = "module" ws name newline { line } ;
line        = blank | comment | import | enable | reading | declaration ;
import      = "import" ws name newline ;
enable      = "enable" ws name newline ;
reading     = "reading" ws ident ws digit { digit } newline [ indent "note" ws string newline ] ;
declaration = ( primitive | define | rule | assumption | claim | proposition ) newline { indent annotation newline } ;
primitive   = "primitive" ws signature ;
define      = "define" ws [ ident ws ] signature ":=" literals ;
rule        = "rule" ws ident ws signature ":" literals "=>" literal ;
assumption  = "assumption" ws signature ":" literals "=>" literal ;
claim       = "claim" ws ( signature ":" literals "=>" literal | ident ) ;
proposition = "proposition" ws ident ;
annotation  = ( "note" | "source" | "opaque" | "unsupported" ) ws string
            | "cited_grounds" ws name { "," name }
            | "demonstrates" ws name
            | "unfold" ws literal
            | "apply" ws ( name | "*" ) " from " literals ;
literals    = literal { " and " literal } ;
literal     = [ "not " ] name "(" [ ident { "," ident } ] ")" ;
signature   = ident "(" [ ident { "," ident } ] ")" ;
name        = ident { "." ident } ;
ident       = letter { letter | digit | "_" } ;
```

- Each declaration, annotation or step is one line. Comments start with `#` and take a whole line. Unlike in a narration, blank and comment lines do not end a declaration.
- Strings are JSON strings.
- A name is looked up in this module and its direct imports. When several match, qualify it: `Stories.Icarus.melting`.
- Arguments are always variables, and each must be a parameter of the declaration. In a rule, assumption or claim, every parameter must occur in a premise.
- Imports, definitions and claims cannot be [circular](#circular-evidence). Citations can.

## Propositions and their demonstrations

A work may argue for one proposition in several ways. Declare the statement once as a `proposition`, and write a `claim` for each demonstration:

```text
proposition P2
  source "P2 — Whatever burns can be seen."
claim P2_dem1(x): Burns(x) and HasFlame(x) => CanBeSeen(x)
  demonstrates P2
  source "P2 dem 1 — For it has a flame"
  cited_grounds A3
  note "The flame is a hypothesis here, because no axiom gives one to whatever burns."
  apply A3 from HasFlame(x)
claim P2_dem2(x): Burns(x) => CanBeSeen(x)
  demonstrates P2
  ...
```

This is from [`fixtures/demonstrations/`](../fixtures/demonstrations/README.md), which has every case below.

- **Names.** Name a claim after its locator: `P11_dem2` for `I P11 dem 2`, `P6_C_dem1` for `I P6 C dem 1`. Start `source` with the locator itself, then ` — ` and the words quoted.
- **Citations.** `cited_grounds` can name a proposition, as the text does when it does not say which demonstration it means.
- **Axioms.** Declare an axiom of the work as an `assumption`, which the entry module must enable. If it has no formula in this language, declare it as a `proposition`, so that it can be cited.
- **Editorial principles.** Keep them in a reading module. In the work, write a step that needs one as `apply * from …`, and say in the `note` what is missing.
- **Separate results.** Each claim has its own hypotheses, steps and outcome. Two incomplete demonstrations never complete each other. The checker does not compare their formulas, so differences in their hypotheses stay visible.
- **Reuse.** `apply` names a claim, never a proposition. The application needs the premises of that claim, and is conditional if that claim is not verified, even when another demonstration is.
- **What cannot be expressed.** If only the method is missing, write the formula and an `unsupported` step. If the statement has no faithful formula, write `claim NAME` alone with its `source` and an `opaque` line. Do not invent a hypothesis or a target for it. Its outcome is `indeterminate`, and no claim can apply it.
- **Parts of a demonstration.** A claim can check one case, or what follows from a supposition, with that case as a hypothesis. Give it a `source` but no `demonstrates` line, because it does not prove the proposition.
- **Compound statements.** A claim has one conclusion. If a proposition says several things, check each as a part, and write the demonstration itself as a claim with no formula and an `opaque` line. Checking every part still leaves it `indeterminate`.
- **One claim is enough** when a proposition has one demonstration and nothing needs to refer to the statement on its own.

Several steps can also reach the same result within one claim. They are alternatives inside one demonstration, and `warrants` lists each of them.

In the `check` report, `propositions` lists each proposition with the names of its `demonstrations`, or an empty list. It is left out when no module declares one. It gives no outcome for the proposition as a whole. Look up each name in `claims` for its `facts`, `warrants`, `diagnostics` and `outcome`, and in the `declarations` of its module for its `source`, `note`, `cited_grounds`, `steps` and `demonstrates`. In a claim with no formula, `target` and `conclusion` are `null`. The next section explains how to read `facts` and `warrants`.

## Following a proof path

Each claim in the `check` report has a list of `facts`: its hypotheses, then what each step yields, in order. The `warrants` are the IDs of the facts that equal the `target`. An ID is the position in the `facts` of the same claim, so it means nothing in another claim.

| Field of a fact | Meaning |
| - | - |
| `id`, `result` | Its number in this claim, and the formula it gives. |
| `line` | The line of the step, in the module that declares the claim. It is the `span.line` of one of the `steps` of the claim's declaration. For a hypothesis, it is the line of the claim. |
| `via` | `hypothesis`, `definition`, `assumption` or `claim`. |
| `declaration` | The full name of the definition, assumption or claim that was used, or `null` for a hypothesis. |
| `bindings` | What each parameter of that declaration stands for here. |
| `inputs` | One group of fact IDs for each required premise, in the order of the premises. The IDs in a group are alternatives. |
| `verified` | Whether every group has a verified fact and, in an application of a claim, that claim is verified. |
| `rests_on` | What the routes behind this fact lead to, through any number of earlier claims. `assumptions` lists the enabled assumptions they use. `unresolved` lists the claims without any warrant where a route ends. |

To follow a path by hand (`hermeneia view` makes the same links on a page):

1. Start from an ID in `warrants` and look it up in the `facts` of the same claim.
2. Every group in `inputs` is needed. Choose one ID from each, and repeat until you reach hypotheses.
3. When `via` is `claim`, find `declaration` in `claims` and start again from its `warrants`. Group *i* of `inputs` supports hypothesis *i* there, counting from 0, and `bindings` translates its variables into yours.
4. If that claim has no `warrants`, the route ends there. Its `reason` and `diagnostics` say why.

For example, in [`fixtures/proof-paths/`](../fixtures/proof-paths/README.md) the warrant of `Joint` is fact 6. Its `inputs` are `[[2, 3], [4, 5]]`:

| Fact | `declaration` | `verified` | `rests_on.assumptions` | `rests_on.unresolved` |
| - | - | - | - | - |
| 2 | `Grows` | `true` | `Grows` | |
| 3 | `Gap` | `false` | | `Gap` |
| 4 | `Tall` | `true` | `Grows`, `Rises` | `Gap` |
| 5 | `Pending` | `false` | `Rises` | `Gap` |

Facts 2 and 4 are enough to verify `Joint`. Fact 4 shows that a verified result can also have a route that is not: `Tall` applies `Shared`, which has one support in `Grows` and another in `Gap`.

- `rests_on` pools the alternatives behind a fact. To tell them apart, compare the `rests_on` of the facts in each group.
- A conditional claim is not listed in `unresolved`. The claims that it waits for are.
- A step can only use facts from earlier steps, so a support written later is not among its `inputs`.
- Imports, citations, enabled assumptions that no step uses and steps that do not lead to the target are not on any path from `warrants`. The facts of an unused step still appear in `facts`.
- Each claim appears once in `claims`, however many routes lead to it.

## Circular evidence

A claim cannot support itself, directly or through others. When imports, definitions or claims form a cycle, `check` rejects every link in it, checks the rest and gives a partial report. The exit code is `1`, the `status` is `declaration_error`, and the diagnostics also go to stderr:

```text
$ hermeneia check fixtures/circular-evidence/MutualClaims.hn
MutualClaims:7:3: circular_justification: MutualClaims.Baker -> MutualClaims.Miller -> MutualClaims.Baker
MutualClaims:16:3: circular_justification: MutualClaims.Guard -> MutualClaims.Porter -> MutualClaims.Guard
```

The report has a top-level `diagnostics` list, which is left out when there are no cycles. Each cycle has one entry there. Its `message` names a shortest loop, and `rejected` lists every rejected link with `from`, `to`, `module` and `span`. Loops that share a member are one entry.

| Cycle | Code | What is rejected |
| - | - | - |
| Claims that apply each other, or one that applies itself | `circular_justification` | Each `apply` line in the cycle. |
| Definitions that expand to each other | `circular_justification` | Those predicates, and every definition, principle, claim or step whose formula uses one. |
| Modules that import each other | `circular_import` | Every use of a name from another module of the cycle, except in `cited_grounds` and `demonstrates`. |

Wherever something needs rejected evidence, a `rejected_evidence` diagnostic gives the place and the reason. It is among the claim's own `diagnostics` for a step or the statement of a claim, and at the top level for a definition, a principle or an `enable` line of the entry module.

- **Rejected evidence supports nothing.** The step yields no fact. A claim with no other support is `indeterminate`, never a leap. If the statement itself needs rejected evidence, no step is tried and `facts` is empty.
- **Other support still counts.** `Guard` above has a second step that applies an enabled principle, so it is `verified` and keeps the diagnostic for its first. A second demonstration of the same proposition is unaffected.
- **All links of a cycle are rejected**, not only the last one. `Porter` cannot apply `Guard`, even though `Guard` is verified on other grounds. A claim outside the cycle can.
- **Later uses** of an `indeterminate` claim are `conditional`, and `rests_on.unresolved` names it.
- **Independent claims** have the same facts, warrants and outcomes as they would without the cycle, whatever the order of imports.
- **A principle that needs rejected evidence** is not active and is left out of `enabled_assumptions`, even if the entry module enables it.
- **Citations** are not evidence, so claims can cite each other. That gives no error and no support.
- **Other errors** still stop the run, with an empty `claims` list. A claim that applies a later one outside any cycle is a `forward_reference`. The diagnostics for cycles found by then come first.

`compile` and `hermeneutics` refuse a reading with a cycle anywhere in its modules, and `compare` refuses a partial report. [`fixtures/circular-evidence/`](../fixtures/circular-evidence/README.md) has an example of each kind.

## Comparing two readings

`hermeneia compare BEFORE.json AFTER.json` shows which proof paths differ between two saved reports from `check`. To compare two readings of one work, check an entry module for each and compare the reports:

```sh
hermeneia check fixtures/ethics/WithPriority.hn -I library -o before.json
hermeneia check fixtures/ethics/ReplacePriority.hn -I library -o after.json
hermeneia compare before.json after.json
```

The [result](../fixtures/ethics/expected.replace-priority.comparison.json) has one claim, P1. It is `verified` in both, but the support by `Priority` is lost and one by `OnlyModes` is added, which also requires `Substance(s)`. [`fixtures/reading-comparison/`](../fixtures/reading-comparison/README.md) follows a change through several claims.

| Field | Meaning |
| - | - |
| `before`, `after` | The `entry` module of each report and its `enabled_assumptions`. |
| `commitments` | The assumptions that only one reading enables: `lost` for those only in the first, `added` for those only in the second. |
| `claims` | The claims with a difference, by module and then in the order of the text. A claim that is not listed is supported in the same way in both. |

Each claim has its `outcome` before and after, the changed commitments behind its differences in `because`, and two lists. `changes` has every support that differs on a route to the target. `unchanged_warrants` has the warrants that stand as they did. A support has these fields:

| Field | Meaning |
| - | - |
| `change` | `lost` or `added` when only one report has the support. `changed` when both have it, but something behind it differs. Left out in `unchanged_warrants`. |
| `result`, `via`, `declaration`, `bindings` | As in a [fact](#following-a-proof-path), with the formula as text. |
| `requires` | The formula for each required premise, in the order of `inputs`. |
| `because` | The changed commitments that lead to this difference. |
| `before`, `after` | The support in each report, or `null`. `fact` is its ID among the `facts` of this claim in that report. `line`, `inputs`, `verified` and `rests_on` are copied from there. |

To trace a `changed` support back to its cause by hand (`hermeneia view BEFORE.json AFTER.json` makes the same links on a page), look in the same claim for a change to one of its `inputs`. If its `via` is `claim`, look also for that claim in `claims`. Repeat until you reach a support that is `lost` or `added` and whose `declaration` is one of the `commitments`.

- A change counts even when the outcome stays the same. A `verified` claim can lose one of its routes, and a `conditional` claim can change its grounds and still wait for the same claim.
- Supports are matched by step, declaration and result. Fact numbers, line numbers and the order of modules make no difference.
- A support that both reports have in the same form is not a change, even if only one of them uses it. The support that uses it is listed.
- Citations, unused steps and unused assumptions cause no differences. A commitment that no `because` names had no effect on a path or an outcome.
- A claim without a route in either report is listed when its outcome differs, for example from `indeterminate` to `hermeneutical_leap`. Its `changes` are empty, and `because` names what changed the steps that were reached.
- Both reports must check the same claims with the same steps, and whatever they both declare must have the same formula. Otherwise a difference could come from the work, so the comparison is refused with exit code `2`. To change a principle, give the new version its own name.
- The exit code is `0` whether or not there are differences.

## Readings and narrations

- A narration names predicates without their module. It can use those that the entry module declares or imports directly. Two of them with the same name are an error.
- An atom with any other predicate, or with the wrong number of arguments, gives a [warning](language.md#vocabulary-warnings). It still compiles, but no rule can match it. The same mistake in a rule is an [error](#errors).
- A predicate in a narration starts with a lowercase letter and is not a reserved word such as `not`. Others can be declared, but an enabled rule cannot use them.
- An enabled rule has exactly one premise, and neither side can be negated. The scope compares neighbouring atoms only.
- Relationships from several rules are listed in declaration order, whatever the order of the `enable` lines. The order gives no priority (AS-17).
- `hermeneutical_leap`, `indeterminate` and `unassessed` cannot be the kind of a rule.
- A definition is not expanded in a narration. Rules match the predicate as it is written.

## The reading in a report

A successful report from `compile` describes the reading it used under `hermeneutic`, so a relationship can be traced to its rule even if the module changes later. These are the fields, in order:

| Field | Meaning |
| - | - |
| `id`, `version` | From the `reading` line. |
| `description` | The note under the `reading` line, or `null`. |
| `module` | The name of the entry module. It is never a path, so a built-in name and the path of the same module give the same report. |
| `imports` | The modules that the entry imports directly, in the order written. |
| `vocabulary` | The predicates that a narration can use. Each has its `name`, the `module` that declares it, its `arity`, its `roles` in argument order, and its note as `gloss`, or `null`. |
| `rules` | The narrative rules that the entry enables. A rule that is only imported is not listed, and neither is an assumption. |
| `shared_conditions` | Groups of active rules with the [same condition](#rules-with-the-same-condition), as lists of rule names. Left out when there are none. |
| `disabled_rules` | The names of the rules switched off with `--disable-rule`, sorted. Left out when there are none. |

`vocabulary` and `rules` follow dependency order: a module comes after those it imports. Within a module they are in declaration order.

Each rule has these fields:

| Field | Meaning |
| - | - |
| `name`, `module` | The name that relationships give as `rule`, and the module that declares it. |
| `active` | Whether the rule was in use. It is `false` for a rule in `disabled_rules`, which keeps its definition here but licenses nothing. |
| `kind` | The kind of relationship it licenses. |
| `premise`, `conclusion` | A `predicate` and its `args` in order. An argument is `{"variable": "x"}`, and the relationship's `bindings` say what `x` stands for. |
| `gloss` | The rule's note, or `null`. |

[`demo/E1.md`](demo/E1.md) has a full example, with and without its rule. A report with the status `syntax_error` or `hermeneutic_mismatch` made no judgement, so it has only `id`, `version` and `disabled_rules`. One with `hermeneutic_error` or `internal_error` has no `hermeneutic`.

## Finding a reading

`hermeneia hermeneutics list` prints the built-in readings. With `-I DIR` it adds those among the `.hn` files directly inside `DIR`:

```text
$ hermeneia hermeneutics list -I fixtures/icarus
orpheus 1
  Reads the story of Orpheus and Eurydice by the myth's internal rules.
  --hermeneutic orpheus
excess 1
  Reads the loss of the wings as the price of going too far. Leaves the fall itself unexplained.
  --hermeneutic fixtures/icarus/Readings.Excess.hn
icarus 1
  Reads the fall by what heat and height do to the wings.
  --hermeneutic fixtures/icarus/Readings.Icarus.hn
```

Each entry has the ID and version, the note under the `reading` line if there is one, and the option that selects the reading in `compile`. The path starts with `DIR` as you wrote it, and is quoted when a shell needs it. Built-in readings come first, then files in order of file name.

- **What is listed.** Any module with a `reading` line, whatever its file name. Narrations and modules without that line are left out silently, even when they have errors. Subdirectories are not searched.
- **Imports.** A listed reading must find its imports in `DIR`. One that needs a second directory is reported with `missing_import`, but `compile` can still use it with its own `-I`.
- **Same ID.** Readings that share an ID, or an ID and version, are all listed. The path tells them apart. `--hermeneutic orpheus` is always the built-in reading, whatever `DIR` contains.
- **Faults.** A reading with an [error](#errors) is not listed. Its path and diagnostic go to stderr, the valid ones are still printed, and the exit code is `1`. A `.hn` file that cannot be read might be a reading, so it is reported in the same way with exit code `2`. If `DIR` itself cannot be read, nothing is listed and the exit code is `2`.

## Inspecting a reading

`hermeneia hermeneutics show ID|READING.hn` describes a reading before you compile with it. It takes the same ID or path as `--hermeneutic`, and `-I` and `--disable-rule` work as they do in `compile`:

```text
$ hermeneia hermeneutics show orpheus --disable-rule return_condition
orpheus 1
  Reads the story of Orpheus and Eurydice by the myth's internal rules.
  module: Readings.Orpheus
  imports: Stories.BackwardGlance
  disabled rules: return_condition

vocabulary:
  looks_back_before_daylight(rescuer, rescued)
    The rescuer looks back at the person being rescued before reaching daylight.
    from Stories.BackwardGlance
  loses_again(rescuer, rescued)
    The rescuer loses the person being rescued again.
    from Stories.BackwardGlance
  universal_claim(text)
    A claim, given as text, that is said to hold in every case.
    from Stories.BackwardGlance

selected rules:
  return_condition (disabled)
    looks_back_before_daylight(x, y) => loses_again(x, y)
    kind: narrative_consequence
    Looking back at the person being rescued before reaching daylight causes the rescuer to lose that person again.
    from Stories.BackwardGlance
```

A predicate is shown with its roles in order. Under each predicate or rule are its note, if it has one, and the module that declares it. Line breaks in a note are printed as spaces.

`--json` prints the same description as JSON. It equals the `hermeneutic` object that `compile` [reports](#the-reading-in-a-report) with the same options:

```sh
hermeneia hermeneutics show fixtures/three-readings/Readings.Motive.hn --json
```

If the reading has an [error](#errors), its diagnostic goes to stderr and the exit code is `1`. An unknown ID or rule name, or an entry file that cannot be read, gives `2`. Nothing goes to stdout in either case, even with `--json`.

`hermeneia packet --hermeneutic ID|READING.hn` puts the same description in a set of instructions for a model, which can then write a narration for the reading. It takes `-I` and `--disable-rule` too, and fails in the same way. The [saved packet](../fixtures/translation-packet/expected.orpheus.md) shows the result for `orpheus`.

### Rules with the same condition

Two rules have the same condition when their premises and conclusions are identical apart from the names of the variables. They license exactly the same moves. `p(x, y) => q(x)` and `p(a, b) => q(a)` are the same condition. `p(x, y) => q(y)` and `p(x, x) => q(x)` are two others.

`show` lists such rules together at the end. For `Readings.Motive`:

```text
rules with the same condition:
  fear_of_loss, need_to_see
```

They are two explanations of one condition, not two pieces of evidence. The kinds and notes can differ, and each rule still gives its own relationship. Disabled rules are not grouped.

## Limits

- A rule cannot name a particular person, or conclude something about someone its premise does not mention. [`demo/E7.md`](demo/E7.md) works through this and other limits.
- Rules with several premises work in claims only.
- The checker follows the steps as written. It does not search for a proof, and it has no built-in laws of equality.

## Errors

The first error stops the run, except that `check` goes on after a [cycle](#circular-evidence). The diagnostic names the module and the place in it. `compile` reports it with the status `hermeneutic_error`, and never as a leap.

| Code | Meaning |
| - | - |
| `syntax_error` | The line does not fit the grammar, or uses a reserved kind. |
| `missing_reading` | The entry module has no `reading` line. |
| `unsupported_rule` | An enabled rule that narrations cannot match: several premises, a negation, or a predicate that a narration cannot write. |
| `missing_import`, `wrong_module`, `circular_import` | An import cannot be read, declares another name, or leads back to itself. |
| `unbound_name`, `ambiguous_name`, `duplicate_name` | A name matches nothing visible, several things, or an earlier declaration. |
| `invalid_selection`, `duplicate_selection` | `enable` names something other than a rule or assumption, or names it twice. |
| `expected_predicate`, `arity` | Something else is used as a predicate, or it has the wrong number of arguments. |
| `unbound_variable`, `duplicate_variable`, `unbound_premise_variable` | A variable is not a parameter, is one twice, or occurs in no premise. |
| `expected_proposition` | `demonstrates` names something other than a proposition. |
| `missing_reason` | A claim with no formula has no `opaque` or `unsupported` line. |
| `rejected_evidence` | Something needs evidence that a cycle takes away. |
| `circular_justification`, `forward_reference`, `unsupported_inference` | A definition or claim relies on itself or on a later claim, or a step uses something that cannot support it, such as a narrative rule, a proposition or a claim with no formula. |
