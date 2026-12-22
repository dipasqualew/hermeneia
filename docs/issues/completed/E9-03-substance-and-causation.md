---
id: E9-03
title: "Check P1–P6 and the corollary to P6"
type: issue
epic: E9
priority: 3
requirements: [R1, R2, R4]
depends_on: [E9-02]
---

# E9-03 · Check P1–P6 and the corollary to P6

## Goal

Follow the move from accounts of substance and difference to the claim that one substance cannot produce another.

## Tasks

- [x] Reuse the P1 modules and add the definitions, axioms and vocabulary needed for P2–P6. Distinguish shared attributes, identity, conceptual dependence, causation and production wherever the proposed steps rely on a distinction.
- [x] Write the supported steps for P2–P6 and the P6 corollary in `.hn`. Link the corollary's alternative argument separately. Explain each added premise and every gap.
- [x] Exercise a reading with and without an explicit interpretive principle. Test an actual application of an earlier proposition across files and a citation with no application.

## Acceptance criteria

- P1 retains the E8 bindings and outcomes with definitions alone, Priority, removal, replacement and reversal.
- For P2–P6 and the corollary a reader can compare the printed grounds with the declarations actually used. At least one chain through an earlier result can be replayed and inspected under both selections.
- Sharing an attribute alone licenses no substitution. Any step from a claim about causes to a claim about production names its grounds or exposes the gap.
- Importing an unselected assumption or a narrative rule supplies no formal warrant.

## Notes

Use [P6 and its corollary](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) to test the difference between a textual citation and an editorial bridge. Keep the new principles local to the readings (AS-18).

- The modules and their results are described in [`fixtures/ethics/`](../../../fixtures/ethics/README.md). The tests are in `tests/ethics_substance.rs`. No change to the checker was needed.
- Decided: P2–P6 are in a module of their own, `Ethics.I.Substance`. The P1 modules and controls keep their claims and results.
- Decided: `cited_grounds` follows the printed text, and a test compares it with the source record. For the flags of E9-01, the notes follow the Latin: D4 for A4 in P4, A6 for D6 in P5, and P5 added in P6. Only the last is an actual step (AS-32).
- Decided: A4 and A5 are assumptions that an entry must enable. A1 has no formula, because it is a disjunction, so it is declared as a `proposition` that can be cited and never applied (AS-32).
- Decided: state P4 as "distinct things that do not differ in modifications differ in attributes", since the language has no "or". Its proof is an `unsupported` step. P5 and P6 are therefore at best `conditional`.
- P5 has two proposals for its one demonstration. The general one only cites P1. The other applies P1, but covers only substances that have modifications.
- Result: the second argument for the corollary to P6 is `verified` with the bridges and uses neither P5 nor P6. The first stops at the division into substances and modifications, and the text never treats the case of a modification.
- P3, P6 and the second argument for the corollary use A4, or the link from production to cause, in the contrapositive. The checker does not contrapose, so each is a named principle.

For the epic's open question, these uses need distinct accounts:

| Topic | Kept apart | Where it matters | Competing interpretation |
| - | - | - | - |
| Sameness | Identity, sharing an attribute, differing in some attribute, sharing none | P4 and P5: from some difference to none shared (`TotalDifference`) | Two substances share one attribute and differ in another. Then P5 fails at this step. |
| Sameness | Sharing no attribute, having nothing in common | P2 (`NothingShared`) | They are the same thing said twice, and P2 needs only that reading. |
| Causation | Conceptual dependence, cause | P3 (A4 and `A4_backwards`) | Dependence of knowledge in A4 is not the conceptual dependence of D3. Then A5 and A4 do not meet. |
| Causation | Cause, production | P6 and its corollary (`NoCauseNoProduction`) | Production is only one kind of causing, or the two are the same. |
