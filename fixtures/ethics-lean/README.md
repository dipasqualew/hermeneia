# Ethics I in Lean

All of Part I, from the definitions to P36 and the Appendix, of Spinoza's *Ethics* as [typed modules](../../docs/typed-modules.md), checked in Lean under `classical`. The text is [Elwes's translation](../ethics/source/README.md). [`fixtures/ethics/`](../ethics/README.md) is an earlier reading for the Rust checker. Neither uses the other's modules.

| File | Contents |
| - | - |
| `Ethics.I.Definitions.hn`, `Ethics.I.Axioms.hn` | The edition, D1–D8 and A1–A7 |
| `Ethics.I.Propositions.hn` | P1–P6 |
| `Ethics.I.Existence.hn` | P7–P11 |
| `Ethics.I.Unity.hn` | P12–P15 |
| `Ethics.I.Production.hn` | P16–P20 |
| `Ethics.I.Modes.hn` | P21–P29 |
| `Ethics.I.Necessity.hn` | P30–P36 |
| `Ethics.I.Appendix.hn` | The Appendix, in fourteen parts |
| `Readings.Commitments.hn` | The principles that the editor adds, each with the gap it closes |
| `Proofs.*.hn` | The proposed derivations and countermodels |
| `PartOne.hn` | The entry: the rules enabled and the grounds assumed |

`Thing`, `Other`, `CauseOf`, `CausedFromOutside`, `PartOf` and `Divisible` come from [the library](../../docs/typed-modules.md#shared-vocabulary). It assumes nothing about them. What only Spinoza means stays here.

## Results

`verified` means that the steps lead from these grounds to the formula. It does not show that the formula is the best reading of the words, or that an added principle is Spinoza's. **Most of these results need principles that the text does not state.** Several are close to what they help to prove, so read the third column first.

Open claims are expected: a claim without a proof stays on the page as `unresolved`, with a Lean file that states it.

### P1–P15

| Claim | Used from the text | Added by the editor | Result |
| - | - | - | - |
| `P1` | | `ground_is_prior` | `verified` |
| `P2` | | `nothing_else_shared` | `verified` |
| `P3` | A5, A4 | | `verified` |
| `P4_dem_what_exists` | A1 | `in_itself_is_substance`, `in_another_is_mode` | `verified` |
| `P4` | P4_dem_what_exists | `distinguished_by_something` | `verified` |
| `P5` | P1, P4 | `attributes_differ_entirely`, `modes_set_aside` | `verified` |
| `P6` | P5, P2, P3 | | `verified` |
| `P6_C_dem1` | P6, P4_dem_what_exists | | `verified` |
| `P6_C` | A4 | `other_both_ways` | `verified` |
| `P7` | P6_C | `uncaused_is_self_caused` | `verified` |
| `P8` | P5 | `same_nature_as_substance` | `verified` |
| `P8_n1` | P7 | `no_partial_negation` | `verified` |
| `P8_n2_eternal_truth` | | | `unresolved` |
| `P8_n2_several` | P8_n2_number, P8_n2_cause | | `verified` |
| `P8_n2_one` | P8_n2_number, P7 | | `verified` |
| `P9` | | | `unresolved` |
| `P10` | | `attribute_conceived_as_substance` | `verified` |
| `P10_n_two_substances` | | | `unwarranted_in_scope` |
| `P11` by `P11_dem1` | A7, P7 | `contingent_is_conceivable_as_not` | `verified` |
| `P11` by `P11_dem2` | P11_reason, P11_no_contradiction, P2 | `preventer_is_apart`, `no_power_without_common` | `verified` |
| `P11` by `P11_dem3` | P11_we_exist, P11_power, A7, P7, P4_dem_what_exists | `contingent_is_conceivable_as_not` | `verified` |
| `P11_n` | | | `unresolved` |
| `P12` | P6, A7, P7 | `part_formed_from_whole`, `dissolved_substance_can_cease` | `verified` |
| `P12_dem_nothing_in_common` | P5, P2 | | `verified` |
| `P13` | P5, P11 | `same_nature_as_substance`, `dissolved_god_can_cease` | `verified` |
| `P13_C` | P12 | | `verified` |
| `P13_n` | P8 | `part_is_finite_substance` | `verified` |
| `P14` | P10_n_some_attribute, D6_exp, P5 | | `verified` |
| `P14_conceived` | P14 | `conceived_as_existent` | `verified` |
| `P14_C1` | P14 | `something_is_god`, `not_other_than_both` | `verified` |
| `P14_C2` | | | `unresolved` |
| `P15` | P14, P4_dem_what_exists | `something_is_god`, `in_the_same`, `mode_needs_existing_substance` | `verified` |
| `P15_conceived` | P14, P4_dem_what_exists | `something_is_god`, `conceived_through_the_same`, `mode_needs_existing_substance` | `verified` |
| `P15_n_extension` | D6_exp | `some_substance_is_extended` | `verified` |
| `P15_n_finite` | | | `unresolved` |
| `P15_n_reply` | P13_C | `some_substance_is_extended` | `verified` |
| `P15_n_vacuum` | | | `unresolved` |
| `P15_n_passive` | P14 | | `verified` |

Definitions are part of the formulas that use them, so they are not listed. A claim also inherits what its grounds rest on.

What the results show about the text:

- **P3 is the only proposition that rests on the text alone.** The rule about several individuals in the second note to P8 does too.
- **Citations that this reading does not use.** P8 does without P7. P12 uses only P6 and P7 of the six it cites. P14 does without P11: it needs a God to be given, not to exist.
- **Grounds that are not cited.** P14 needs every substance to have an attribute, which only the note to P10 says. The corollary to P13 needs P12, because P13 is only about God.
- **The first proof of the corollary to P6 is incomplete.** It shows that an outside cause of a substance could only be a mode, and stops there. The second proof reaches the corollary.
- **The three proofs of P11** are three derivations of one claim, each judged by itself. The first and the third use P7. The second uses P2. All say that whatever is God necessarily exists.
- **P15 needs something to be God.** `something_is_god` says so. Without it, P1–P14 stand, but not the first corollary to P14 or P15.

### P16–P36 and the Appendix

P16–P36 are all `verified`, and so are some of the claims in their corollaries and notes and in the Appendix. The page lists every claim with its grounds and what it needs from the editor. Nearly all rest on added principles, some of them close to the step they supply.

- **P16 carries the rest.** It needs `intellect_infers_properties`, that whatever an infinite intellect can grasp is a property inferred from the definition of God. P18, P29, P33 and P34 depend on it.
- **`App6_perfection`** needs one principle besides its two premises: of two things, each is not more perfect than the other.
- **Inferences that Spinoza rejects.** `App8_stone` and three others in the Appendix are `unwarranted_in_scope`. `App2_opinion`, that all things act for an end, is declared but not assumed.

## Where the reading stops

In P1–P15:

| Claim | What is missing |
| - | - |
| `P8_n2_eternal_truth` | An account of having a true idea of something |
| `P9` | D4 compares nothing. A principle that closed the gap would be P9 itself. |
| `P11_n` | A scale of reality and power, and a step from power to existence |
| `P14_C2` | How A1, about things, applies to extension and thought |
| `P15_n_finite` | It is left open on purpose. It is the opponents' conclusion, from a hypothesis that Spinoza denies and the entry does not assume. |
| `P15_n_vacuum` | What a vacuum is. The text puts off its argument. |

`P10_n_two_substances` is `unwarranted_in_scope`, as Spinoza says: it is an inference that he rejects.

The open claims after P15 are listed first on the page. Where the text gives too little, the note on the claim says so. The others wait for a derivation.

Left out of P1–P15: the opponents' three examples of unequal infinities, the remarks on how quantity is imagined and the replies that only repeat a proposition. They are in the text file.

Each proposition is written as a denial: "there is no cause that has nothing in common with its effect". The calculus has no rule that concludes an `every`, but it can refute a supposed exception. It also has no `or` and no laws of identity, so some of the added principles only say how `Other` behaves.

## See it

[Install Lean](../../README.md#setup) once. Then, from the repository root:

```sh
make ethics
```

It runs `check-sources`, `vocabulary` and `verify`, and prints each command. The first run takes about a minute. Later runs reuse what has not changed.

Open `target/ethics.html`. To follow P3 from the words to Lean:

1. **The words.** "If they have nothing in common, it follows that one cannot be apprehended by means of the other (Ax. v.), and, therefore, one cannot be the cause of the other (Ax. iv.)."
2. **The supposition.** `case` supposes that x causes y and that they have nothing in common.
3. **A5.** `everyElim` applies the axiom to x and y, and `impliesElim` gives `neither_through_other`. Its second half is `not_through_cause`: y is not conceived through x.
4. **A4.** The same two rules give `through_cause`: y is conceived through x.
5. **The contradiction.** `notIntro` denies the supposition in `absurd`. The last three steps carry this from x and y to any two things.
6. **Lean.** The table under **Lean file** gives the line of each step in `target/ethics-lean/3-Proofs.P1toP6.P3_dem.lean`.

The page starts with an overview of the whole reading. File names open the generated Lean in `target/ethics-lean`, though some browsers download it instead.

- **Dependencies.** Arrows between the premises and claims in order, then a table with what each depends on and what depends on it. The open claims are listed first. From P11, open one of its three demonstrations, follow P7, and **What depends on it** leads back to P11 and to the others.
- **Rules of the reconstruction.** How often the accepted derivations apply each rule. Select a rule for what it does, how to write it, an example from a checked proof and every step that applies it, with the claim it argues for and its line in the Lean file. The rule named in a step leads back here.
- **Index of senses.** Every type, subject and predicate, with its meaning, the module to import and the claims that use it.

To go back from P15, open it and follow the grounds in **Scope**: P15 uses P14, P14 uses P5, and P5 uses P4 and P1. **In the end it rests on** lists every premise and commitment behind it.

To go from a late proposition to an early one, open P18. It uses `P17_dem_in_god`, which uses P15 and P14. For a checked step in the Appendix, open `App9_authority` and follow **Lean file**.

To see where a sense from the library is used, with the words that it stands for:

```sh
cargo run -- vocabulary CausedFromOutside -I library -I fixtures/ethics-lean
```

## From a word to a checked step

The corollary to P13 says that "no substance, and consequently no extended substance, in so far as it is substance, is divisible". To translate it:

1. **Find the word.** Search the index on the page for `divisible`, or run `cargo run -- vocabulary divisible -I library -I fixtures/ethics-lean`. `Divisible(x)` means that x has a part that it is other than. P12 and the note to P15 use it too.
2. **Import it.** The index gives `import Std.Parts`. [`Ethics.I.Unity`](Ethics.I.Unity.hn) has that line, and nothing is copied.
3. **State the claim.**

   ```hn
   claim P13_C: not some s: Thing, Substance(s) and AttributeOf(Extension, s) and Divisible(s)
   ```

4. **Argue for it.** An extended substance is a substance, so P12 covers it. [`P13_C_steps`](Proofs.P12toP15.hn) supposes an exception and takes it apart. This step applies `andElimRight`, "if two things hold together, the second holds":

   ```hn
   step case: Substance(s) and AttributeOf(Extension, s) and Divisible(s) by suppose
   step s_is_divided: Divisible(s) by andElimRight case
   ```

5. **Follow it into Lean.** On the page, open `P13_C`, then the step `s_is_divided`. It links to the rule, to the sense and to its line in `23-Proofs.P12toP15.P13_C_steps.lean`.

To do the same with another passage, look up its words and follow the steps below. If no sense fits, declare a `primitive` next to the claim.

## Write the next move

1. Find the passage in [`part-1.txt`](../ethics/source/part-1.txt), and add a claim to the module of its section. The span can be wrong for now:

   ```hn
   claim P13_n_part: not some s: Thing, some p: Thing, Substance(s) and PartOf(p, s) and not FiniteAfterItsKind(p)
     source "by a part of substance, nothing else can be understood than finite substance" at 0..1 in Elwes "I P13 n"
   ```

2. Run `make ethics`, which stops at `check-sources`. It reports where the words are. Correct the span.
3. Run `make ethics` again. The claim is on the page as `unresolved`, which is a fine place to leave it. `target/ethics-lean/open-Ethics.I.Unity.P13_n_part.lean` states it in Lean.
4. To argue for it, add `from` with the axioms or earlier claims that the text cites, and a `derivation` in the `Proofs` module. The one for P3 is a pattern to copy. If a step needs a principle that the text does not state, declare it in `Readings.Commitments.hn`, `assume` it in the entry and name it under `adds`.
