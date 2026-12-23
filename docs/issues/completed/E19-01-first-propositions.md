---
id: E19-01
title: "Translate P1–P3 and open the results in the reader"
type: issue
epic: E19
priority: 1
requirements: [R1, R3, R4, R5, R7]
depends_on: [E9-10, E11-07, E14-05, E15-04]
---

# E19-01 · Translate P1–P3 and open the results in the reader

## Goal

Start with Spinoza’s words. See a real inference in the browser and follow it into Lean before adding any new infrastructure.

## Tasks

- [x] Use the [Elwes text](../../../fixtures/ethics/source/part-1.txt) and [E9’s reading](../../../fixtures/ethics/README.md). Save typed `.hn` modules alongside the existing examples in a separate directory. Give the claims, cited definitions, axioms and proof steps stable IDs and source references where applicable.
- [x] Select `classical` and name the rules used. Write the proposed derivations. Mark every added principle as a commitment. For P3 show how the reading goes from nothing in common to no causal relation via A5 and A4.
- [x] Run `check-sources` and `verify` with `--html` and `--obligations`. Save a short recipe that starts from a passage, shows how to write the next move and reproduces the page.

## Acceptance criteria

- Open P1, P2 and P3 from the generated page. The words, formulas, proposed grounds and actual outcomes are visible for each.
- Follow at least one Lean-accepted derivation with two distinct inference rules from source through the drawn steps to the generated Lean lines. Identify any extra assumption used. An unfinished argument can remain open.

## Notes

Start with the [existing commands](../../typed-modules.md). The [E9 results](../../demo/E9.md) are translation aids. Keep the old fixtures working independently.

- **The reading** is in [`fixtures/ethics-lean/`](../../../fixtures/ethics-lean/README.md), with the recipe. All three claims are `verified`. P1 and P2 each need one commitment. P3 needs only A5 and A4.
- **Propositions are denials.** The calculus cannot conclude an `every`, so each proposition says that there is no exception, and is proved by reductio. No rule was added.
- **Fewer additions than E9.** D3 includes "independently of any other conception", so P2 needs no principle of independence. `notIntro` replaces E9's principle that reads A4 backwards.
- **Left out.** P2 uses the independence of the first substance only. The other definitions and axioms are for E19-02.
