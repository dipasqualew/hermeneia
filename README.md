# Hermeneia

A language and compiler for computational hermeneutics. See [`brief.md`](brief.md) for the product brief and [`docs/issues/`](docs/issues/README.md) for the backlog.

## Setup

Requires a stable Rust toolchain (1.100 or newer), installed with [rustup](https://rustup.rs/).

```sh
cargo build
```

## Usage

```sh
cargo run -- --help
```

## Development

```sh
cargo test                                  # run the tests
cargo clippy --all-targets -- -D warnings   # lint
cargo fmt                                   # format
```
