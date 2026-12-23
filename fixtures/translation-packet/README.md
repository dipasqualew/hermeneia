# Translation packet

What `hermeneia packet` prints, kept so that a change to the instructions shows up in review. `tests/packet.rs` and `tests/typed_packet.rs` compare the files with the current output, and run every worked program and module in them.

| File | Contents |
| - | - |
| `expected.orpheus.md` | The packet for the built-in reading. The template is `src/report/packet.md`. |
| `expected.classical.md` | The packet for typed reconstructions, with every rule and the senses in `library/`. The template is `src/report/typed_packet.md`. |

After an intended change, record them again from the root of the repository:

```sh
cargo run -- packet --hermeneutic orpheus > fixtures/translation-packet/expected.orpheus.md
cargo run -- packet --typed --hermeneutic classical -I library > fixtures/translation-packet/expected.classical.md
```

A packet that was sent to a model is kept with its exchange and never recorded again.
