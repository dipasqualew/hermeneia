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

- [x] Measure where the time goes in [`lean.rs`](../../../src/modules/typed/verify/lean.rs): compiling the checker, compiling each obligation and auditing it.
- [x] Keep the finding for each obligation on disk. The key is a hash of the generated Lean text, the expected verdict, the pinned toolchain and the sources of `Classical`, `Check` and `Audit`.
- [x] Store accepted and rejected findings. Never store a failure of Lean itself.
- [x] Decide where the cache lives, how to clear it and how to run without it. Write files so that an interrupted or parallel run cannot leave a partial entry that is later read as a result.
- [x] Decide what a cached `verified` is worth, because anyone who can write to the cache could forge one. Record the decision in `docs/assumptions/lean.md`.
- [x] Let the tests share the cache where they check readings. Tests of the checker and of Lean failures must still run Lean.

## Acceptance criteria

- A second `verify` of `fixtures/ethics-lean/PartOne.hn` starts Lean for no obligation and gives a byte-identical report.
- After an edit to one derivation, Lean checks only the obligations whose generated text changed.
- A change to the checker, the toolchain or the expected verdict makes every affected entry unusable. A damaged entry is checked again.
- One documented option checks everything afresh.

## Notes

Start with `Lean::start` and `Lean::judge`. Today each run compiles the checker in a new temporary folder and then checks and audits every obligation. The generated file has everything specific to one check, so its text can serve as the key. File numbers are not part of the text, so adding a claim in the middle does not invalidate later ones.

With a full cache Lean might not be installed at all. Decide whether `verify` should still ask for the pinned toolchain.

- **Where the time went.** For the 32 obligations of P1–P15, auditing takes 21 s, compiling them 11 s and compiling the checker 1 s. A repeated run takes about 0.1 s.
- **The cache** is `~/.cache/hermeneia/lean`, or under `$XDG_CACHE_HOME`. Each file holds all its inputs and is used only if they are equal, so the hash in its name need not be strong. `lean.rs` is one of the inputs, because it decides what counts as a finding. Files are written under another name and then renamed. Delete the folder to clear it. Nothing removes old files.
- **Without it.** `HERMENEIA_NO_CACHE=1` checks everything afresh.
- **Lean is still needed.** `verify` asks for the pinned version each time, which is cheap. The checker is compiled only when an obligation has to be checked.
- **Trust.** See AS-72.
- **Tests** share a cache in `target/tmp`, which replaces their stand-in for `lean`. Tests of failures of Lean turn it off, and `only_what_changed_is_checked_again` in `tests/verify.rs` covers the acceptance criteria with a cache of its own. The times above are from this entry when it stopped at P15, and the test uses a shorter chain.
