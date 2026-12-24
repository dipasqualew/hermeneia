---
id: E18-04
title: "Trace an inference from one sentence to another"
type: issue
epic: E18
priority: 4
requirements: [R1, R2, R4, R7]
depends_on: [E18-03]
---

# E18-04 · Trace an inference from one sentence to another

## Goal

From a conclusion, find the sentences offered in support, the kind of inference and its warrant. From a premise, find what relies on it.

## Tasks

- [x] On selection, highlight related spans and show labelled, directed links in the margin or alongside the text. Keep the rest of the passage readable. Offer the same navigation by keyboard in a list, with a way back.
- [x] For narration show the selected reading and scope, markers, each relationship kind, rule, bindings, supporting atoms and explanation. Make it possible to inspect a pair for which no inference was assessed.
- [x] For explicit reconstructions distinguish cited grounds from proof inputs. Group joint premises and separate alternative routes. Follow reported dependencies across intervening text and modules in both directions. Identify added assumptions and definitions even when they have no quotation.
- [x] Identify which checker supplied each result. Keep the Rust proof paths and Lean judgements distinct. Use the [offline reader](../../demo/E11.md) for existing detail where useful.

## Acceptance criteria

- In [the climb](../../demo/E7.md), A3 → A4 shows both `fear_of_loss` and `need_to_see` under `motive`. Under `cause` the same pair is a leap. “Therefore” on A6 remains visible in both.
- In the backward glance, distinguish the unsupported A2 → A3 from the unassessed A1 → A3. An opaque endpoint in an assessed pair gives the reported indeterminate reason. A marker alone never creates an edge.
- From Plato's intermediate conclusion reach both grants and their words. Follow the citation forward to the disputed conclusion without presenting it as a successful derivation. In the Ethics, show the alternative demonstrations of P11 separately.

## Notes

Draw only relationships the report supports. Keep a missing source alignment distinct from a missing warrant. Respect [the existing scope decisions](../../assumptions.md#how-to-read-a-move).

- Selecting an item shades its grounds green and what uses it purple, with a label such as `A3 → A4: fear_of_loss` before the words. The panel lists the same links as buttons, and **Back** returns. "Words only" hides the labels.
- Each citation, proof path, countermodel and demonstration is a link of its own that names its checker. Joint grounds share one link. A citation shows the claim's outcome and is never called a proof.
- The Rust report pools alternatives by premise. Each combination is written out as a path, up to 20 for a claim.
- The climb is now one of the app's examples. To see `cause`, change the reading to `Readings.Cause.hn`.
- "Plato's intermediate conclusion" is `a_father_and_yours` in the *Euthydemus*. P11's demonstrations need the entry `WithExistence.hn`, and `check` names no edition, so they are listed without a passage.
