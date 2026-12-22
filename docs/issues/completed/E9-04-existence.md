---
id: E9-04
title: "Check P7–P11 and preserve the three proofs of P11"
type: issue
epic: E9
priority: 4
requirements: [R1, R2, R4]
depends_on: [E9-03]
---

# E9-04 · Check P7–P11 and preserve the three proofs of P11

## Goal

Show where a reading moves from the nature of substance to existence and which grounds each proof of P11 requires.

## Tasks

- [x] Reconstruct P7–P10, linking P7 to the P6 corollary and recording the alternative argument in P8's first note. Keep the direct appeal to D4 in P9 visible.
- [x] Represent each of the three proofs of P11 separately. Record its premises, cited grounds, editorial commitments, supported steps and any remaining obstacles.
- [x] Test whether the reading distinguishes an essence involving existence, actual existence and necessary existence. Document any identification and exercise the reading without that commitment.

## Acceptance criteria

- P7 shows exactly how far the corollary takes the argument. Any further move to self-causation or existence has explicit support or a recorded gap.
- Each P11 proof is traceable to its own text and dependencies. Changing support in one cannot silently complete another.
- A proof requiring an unavailable method such as reductio preserves its checked prefix and reports `unsupported_inference` for that step. An assessable target missed by all supplied steps with no diagnostic gives `hermeneutical_leap`.

## Notes

Use the [three proofs in Part I](https://en.wikisource.org/wiki/Ethics_(Spinoza)/Part_1) as the real test of E9-02. A variable occurring in a premise supplies no general rule of existential inference.

- The modules and their results are described in [`fixtures/ethics/`](../../../fixtures/ethics/README.md#p7p11-outcomes). The tests are in `tests/ethics_existence.rs`. No change to the checker was needed.
- Decided: P7–P11 are in a module of their own, `Ethics.I.Existence`, with principles in `Readings.ExistenceBridges`. The entries for P1–P6 keep their claims and results.
- Decided: P7 has two proposals. `P7_dem` applies both arguments for the corollary and stops, because the checker cannot generalise from one given thing to anything external. `P7_dem_in_general` takes the general form from the reading and only cites the corollary. Later claims apply this one, so they do not depend on the check of the corollary.
- Decided: a case or a supposition is checked as a claim of its own, with no `demonstrates` line (AS-33). A verified part therefore never appears as a proof of P8 or P11.
- Decided: God is now defined (D6) as a substance that is absolutely infinite. The infinite attributes stay inside `AbsolutelyInfinite`, because the language cannot count them. No result for P1–P6 changed.
- Decided: P9 has no principle in any reading, because it would only repeat P9. It is a leap under every selection.
- Result: all three proofs of P11 as printed are `indeterminate`, with their checked steps kept. `P11_dem1_directly` is `verified` only with *EssenceToNecessity*.
- Result: even with reductio, the first proof would give that God exists. The text concludes that God necessarily exists.
- The formulas for P11 are about a given `g` that is God. They do not say that there is one.

For the epic's open question, these uses need distinct accounts:

| Topic | Kept apart | Where it matters | Competing interpretation |
| - | - | - | - |
| Existence | An essence that involves existence, necessary existence | P11, first and third proofs (`EssenceToNecessity`). P8 also says "necessarily exist" and cites only P7. | They are the same thing said twice, and P7 already gives necessary existence. |
| Existence | Actual existence, necessary existence | P11, first proof: from supposing that God does not exist to concluding that he necessarily exists | To exist by one's essence is to exist necessarily, so for God the two do not differ. |
| Existence | Not existing, being conceivable as non-existing | P11, first proof (`ConceivableIfNot`, then A7) | A7 is about what is possible, and not existing is enough to show it. |
| Causation | Not produced by anything external, its own cause | P7 (`OwnCause`) | "Its own cause" says only that there is no external cause. Then D1 does not follow. |
| Causation | Causing, preventing | P11, second proof (`NoPowerToPrevent`) | A reason for non-existence is one kind of cause, and P3 covers it. |
