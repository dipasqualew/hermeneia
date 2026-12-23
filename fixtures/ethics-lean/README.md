# Ethics I in Lean, P1–P3

The first three propositions of Spinoza's *Ethics* as [typed modules](../../docs/typed-modules.md), checked in Lean under `classical`. The text is [Elwes's translation](../ethics/source/README.md). [`fixtures/ethics/`](../ethics/README.md) is an earlier reading for the Rust checker. Neither uses the other's modules.

| File | Contents |
| - | - |
| `Ethics.I.Definitions.hn` | The edition, D3–D5 and the other words that the propositions use |
| `Ethics.I.Axioms.hn` | A4 and A5 |
| `Ethics.I.Propositions.hn` | P1–P3, each with the words of its demonstration |
| `Readings.Commitments.hn` | The principles that the editor adds |
| `P1toP3.hn` | The entry: the rules enabled, the grounds assumed and the proposed derivations |

## Results

| Claim | Grounds in the text | Added by the editor | Result |
| - | - | - | - |
| P1 | D3, D5 | `ground_is_prior`: what a thing depends on is prior to it | `verified` |
| P2 | D3 | `nothing_else_shared`: substances with no shared attribute, the first conceived without the second, have nothing in common | `verified` |
| P3 | A5, A4 | Nothing | `verified` |

`verified` means that the steps lead from these grounds to the formula. It does not show that the formula is the best reading of the words, or that an added principle is Spinoza's. A definition is part of the formulas that use it, so the page lists D3 and D5 under **Definitions expanded** and not as grounds.

Each proposition is written as a denial: "there is no cause that has nothing in common with its effect". The calculus has no rule that concludes an `every`, but it can refute a supposed exception.

## See it

[Install Lean](../../README.md#setup) once. Then, from the repository root:

```sh
cargo run -- check-sources fixtures/ethics-lean/P1toP3.hn --edition Elwes=fixtures/ethics/source/part-1.txt
cargo run -- verify fixtures/ethics-lean/P1toP3.hn -o target/ethics.json --text target/ethics.txt --html target/ethics.html --obligations target/ethics-lean
```

Open `target/ethics.html`. To follow P3 from the words to Lean:

1. **The words.** "If they have nothing in common, it follows that one cannot be apprehended by means of the other (Ax. v.), and, therefore, one cannot be the cause of the other (Ax. iv.)."
2. **The supposition.** `case` supposes that x causes y and that they have nothing in common.
3. **A5.** `everyElim` applies the axiom to x and y, and `impliesElim` gives `neither_through_other`. Its second half is `not_through_cause`: y is not conceived through x.
4. **A4.** The same two rules give `through_cause`: y is conceived through x.
5. **The contradiction.** `notIntro` denies the supposition in `absurd`. The last three steps carry this from x and y to any two things.
6. **Lean.** The table under **Lean file** gives the line of each step in `target/ethics-lean/3-P1toP3.P3_dem.lean`.

## Write the next move

1. Find the passage in [`part-1.txt`](../ethics/source/part-1.txt), and add a claim to `Ethics.I.Propositions.hn`. The span can be wrong for now:

   ```hn
   claim P5: not some s: Thing, some t: Thing, Substance(s) and Substance(t) and Other(s, t) and ShareAnAttribute(s, t)
     source "There cannot exist in the universe two or more substances having the same nature or attribute." at 0..1 in Elwes "I P5"
   ```

2. Run `check-sources` as above. It reports where the words are: `the quotation is at 4205..4299`. Correct the span.
3. Run `verify` as above. The claim is on the page as `unresolved`, which is a fine place to leave it.
4. To argue for it, add `from` with the axioms or earlier claims that the text cites, and a `derivation` in `P1toP3.hn`. The one for P3 is a pattern to copy. If a step needs a principle that the text does not state, declare it in `Readings.Commitments.hn`, `assume` it in the entry and name it under `adds`.
