# Translation packet

What `hermeneia packet` prints for `orpheus`, kept so that a change to the instructions shows up in review. `tests/packet.rs` compares it with the current output, and runs every worked program and module in it.

| File | Contents |
| - | - |
| `expected.orpheus.md` | The packet for the built-in reading. The template is `src/report/packet.md`. |

After an intended change, record it again from the root of the repository:

```sh
cargo run -- packet --hermeneutic orpheus > fixtures/translation-packet/expected.orpheus.md
```

A packet that was sent to a model is kept with its exchange and never recorded again.
