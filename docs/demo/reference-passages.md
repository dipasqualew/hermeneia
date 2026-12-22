# Three passages, six readings

Each row tests a different choice a translator might silently make. These are reference examples prepared for the project. Keep a separate, unseen passage for the E5 model trial.

| Passage | First reading | Second reading | What changes |
| - | - | - | - |
| [Plato, *Euthyphro* 10d](../../fixtures/plato/README.md) | Dialogue | Asymmetry | Does one direction of explanation exclude the other? |
| [Job 1:21](../../fixtures/job/README.md) | Parallel | Devotion | What would make loss an occasion for praise? |
| [Nietzsche, *Genealogy* I §13](../../fixtures/nietzsche/README.md) | Grammar | Action | Does a criticism of language also explain the deed? |

Each folder has a short source excerpt, a narration with quotations and character spans, and a work module with explicit claims. Each reading file serves both commands. The second reuses the first reading's rule and selects one additional rule and one formal assumption. These are editorial experiments. The different selections leave the source and claims alone.

## Try Job

Run from the repository root in a POSIX shell. To try another row, change the directory and the two names using the table above.

```sh
cargo build
h=target/debug/hermeneia
dir=fixtures/job
first=Parallel
second=Devotion
reports=$(mktemp -d)

for reading in "$first" "$second"; do
  entry="$dir/Readings.$reading.hn"
  "$h" compile "$dir/program.hn" --hermeneutic "$entry" -o "$reports/$reading.moves.json"
  "$h" check "$entry" -o "$reports/$reading.claims.json"
done
"$h" compare "$reports/$first.claims.json" "$reports/$second.claims.json"
```

In the comparison, look at `because` and `requires`. Only `GiftAndLoss` changes. The new assumption needs two clauses. The adjacent move leading to the blessing has only one supporting atom. With `jq`, inspect both narration reports side by side in the terminal.

```sh
jq -r '.hermeneutic.id as $id | .relationships[] | [$id, .from, .to, (.rule // .kind)] | @tsv' "$reports"/*.moves.json
```

Try adding `--disable-rule praise_in_loss` to the Devotion compilation. The move becomes a leap. The separate formal assumption remains available to `check`.

Run `cargo test --test reference_passages` to verify all three pairs offline, including the source spans, unchanged controls and saved comparisons.
