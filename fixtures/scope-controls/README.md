# Scope controls

Small files that show what an adjacent narration assesses. [The review](../../docs/demo/E12.md) explains the results, and `cargo test --offline --test scope_controls` runs them.

| File | Contents |
| - | - |
| `predictions.md` | What each control should give, written before it was run. |
| `*-without-*.hn` | Four narrations from other fixtures, each without one atom. |
| `epictetus-as-written.hn`, `epictetus-reversed.hn` | One reason, after its statement and before it. |
| `Epictetus.Terms.hn`, `Readings.Witness.hn` | Their vocabulary, and a reading whose one rule runs from reason to statement. |
| `Grounds.hn` | The claim about the broken command, from the command alone. Needs `-I fixtures/three-readings`. |
| `aristotle.hn` | A conversion from the *Prior Analytics*, as a narration. |
| `Open.hn`, `Rejected.hn` | The same conversion with no evidence, and with a wrong step. Need `-I fixtures/aristotle`. |
