---
id: E1-01
title: Project scaffold and tooling
type: issue
epic: E1
priority: 1
requirements: []
depends_on: []
---

# E1-01 · Project scaffold and tooling

## Goal

Set up an empty but working Rust crate with a CLI entry point and a test runner, so that the later issues only add behaviour.

## Tasks

- [x] `Cargo.toml` (edition 2024, `rust-version = "1.85"`), with library `src/lib.rs` and binary `hermeneia` in `src/main.rs`.
- [x] `hermeneia::cli::run(args, out, err) -> u8`. For now it prints usage and exits with `2`.
- [x] A `tests/` folder with smoke tests that use the library and run `--help`.
- [x] `clippy` (all + pedantic, configured under `[lints]` in `Cargo.toml`) and `rustfmt` (`rustfmt.toml`).
- [x] A `.gitignore` for Cargo artefacts.
- [x] A short README stub with how to build and run the tests. E6 completes it.
- [x] Record AS-1 (language and tooling) in `docs/assumptions.md` as decided, or update it if the choice changes.

## Acceptance criteria

- `cargo test` passes on a fresh clone.
- `cargo run -- --help` prints usage.
- `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.

## Notes

- Keep runtime dependencies at zero for this issue. E1-06 is expected to add `serde` and `serde_json` (AS-1).
- No CI yet. It comes in E6, or earlier if it is cheap.
- First delivered in Python (commit `0641380`). The product owner then asked for Rust for performance, so the scaffold was replaced with the same behaviour and exit codes. AS-1 and the later E1 issues were updated to match.
- Decided: `cli::run` takes its output and error streams as `impl Write` and returns the exit code, so tests can call it directly. `main` turns that into an `ExitCode`. `--help` and `--version` exit `0`. No arguments, or an unknown one, prints usage to stderr and returns `2` (AS-8).
- Decided: argument parsing is hand-written for now (no `clap`), because there are no subcommands yet. E1-07 decides whether to adopt `clap`.
- `Cargo.lock` is committed, because the crate ships a binary.
- Tested with rustc 1.97.1. The declared MSRV of 1.85 (the first release with edition 2024) is not yet tested; E6 CI should cover it.
