# Hermeneia

A language and compiler for computational hermeneutics. See [`brief.md`](brief.md) for the product brief and [`docs/issues/`](docs/issues/README.md) for the backlog.

## Setup

Requires a stable Rust toolchain (1.100 or newer), installed with [rustup](https://rustup.rs/).

```sh
cargo build
```

## Usage

```sh
cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus
```

This prints a JSON report to stdout. Use `-o REPORT.json` to write it to a file instead. Messages for people go to stderr.

`--disable-rule NAME` switches off one of the hermeneutic's rules, and can be repeated. It exists for control experiments and tests: it shows which moves depend on a rule. The report lists the rule under `hermeneutic.disabled_rules`.

```sh
cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus --disable-rule return_condition
```

[`docs/demo/E1.md`](docs/demo/E1.md) shows both commands with their output and explains how to read it.

| Exit code | Meaning |
| - | - |
| `0` | The program compiled, even if every move is a leap. |
| `1` | The program has a syntax error. The report has `status: syntax_error` and gives its location. |
| `2` | Usage error, or a file that could not be read or written. |
| `70` | Internal compiler error. The report has `status: internal_error`. |

## Development

```sh
cargo test                                  # run the tests
cargo clippy --all-targets -- -D warnings   # lint
cargo fmt                                   # format
```
