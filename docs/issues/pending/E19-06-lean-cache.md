---
id: E19-06
title: "Reuse Lean results when nothing has changed"
type: issue
epic: E19
priority: 6
requirements: [R5]
depends_on: [E19-02]
---

# E19-06 · Reuse Lean results when nothing has changed

## Goal

Run `verify` again after a small edit and wait only for the proofs that the edit affects. P1–P15 takes about 30 seconds each time, and Part I will be longer.

## Tasks

- [ ] Measure where the time goes in [`lean.rs`](../../../src/modules/typed/verify/lean.rs): compiling the checker, compiling each obligation and auditing it.
- [ ] Keep the finding for each obligation on disk. The key is a hash of the generated Lean text, the expected verdict, the pinned toolchain and the sources of `Classical`, `Check` and `Audit`.
- [ ] Store accepted and rejected findings. Never store a failure of Lean itself.
- [ ] Decide where the cache lives, how to clear it and how to run without it. Write files so that an interrupted or parallel run cannot leave a partial entry that is later read as a result.
- [ ] Decide what a cached `verified` is worth, because anyone who can write to the cache could forge one. Record the decision in `docs/assumptions/lean.md`.
- [ ] Let the tests share the cache where they check readings. Tests of the checker and of Lean failures must still run Lean.

## Acceptance criteria

- A second `verify` of `fixtures/ethics-lean/P1toP15.hn` starts Lean for no obligation and gives a byte-identical report.
- After an edit to one derivation, Lean checks only the obligations whose generated text changed.
- A change to the checker, the toolchain or the expected verdict makes every affected entry unusable. A damaged entry is checked again.
- One documented option checks everything afresh.

## Notes

Start with `Lean::start` and `Lean::judge`. Today each run compiles the checker in a new temporary folder and then checks and audits every obligation. The generated file has everything specific to one check, so its text can serve as the key. File numbers are not part of the text, so adding a claim in the middle does not invalidate later ones.

With a full cache Lean might not be installed at all. Decide whether `verify` should still ask for the pinned toolchain.
