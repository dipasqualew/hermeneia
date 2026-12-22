---
id: E1-07
title: "`hermeneia compile` CLI"
type: issue
epic: E1
priority: 7
requirements: [R2, R4]
depends_on: [E1-06]
---

# E1-07 · `hermeneia compile` CLI

## Goal

Run the full pipeline (parse → compile → report) with one command.

## Usage

```text
hermeneia compile PROGRAM.hn --hermeneutic orpheus [--disable-rule NAME]... [-o REPORT.json]
```

## Tasks

- [x] `src/cli.rs`, with a `compile` subcommand. Extend the hand-written argument parsing from E1-01, or switch to `clap` if it grows; record the choice in Notes.
- [x] `--hermeneutic` is required in E1. An unknown ID is a usage error (exit code `2`) that lists the known hermeneutics.
- [x] `--disable-rule NAME` can be repeated and applies `Hermeneutic::without_rule`. It exists for the control experiment and tests, and is documented as such. An unknown rule name is a usage error. The report records the disabled rules under `hermeneutic.disabled_rules`, so that a control run can never be mistaken for a normal one.
- [x] The report goes to stdout, or to `-o`. Human-readable messages go to stderr.
- [x] Exit codes follow AS-8: `0` when compiled (including all-leap narrations), `1` for a syntax error (the report is still emitted, with `status: syntax_error`), `2` for a usage error and `70` for an internal error. An internal error emits `status: internal_error` with a diagnostic and no relationships.
- [x] CLI tests that call `cli::run(&args, &mut out, &mut err)` and check stdout and the exit code, for the reference, control, malformed and unknown-hermeneutic cases.

## Acceptance criteria

- `cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus` prints a report equal to `expected.report.json`, and exits with `0`.
- The same command with `--disable-rule return_condition` prints the control report and exits with `0`.
- A malformed file exits with `1` and gives a located diagnostic, with no relationships.

## Notes

- If `--disable-rule` adds `disabled_rules` to the report, update `expected.no-return-rule.report.json` (E1-02) to match.
- Decided: argument parsing stays hand-written. There is one subcommand with four options, so `clap` is not worth the dependency yet. Options take their value as the next argument (`--name value`, not `--name=value`).
- Decided: `without_rule` records the name in `Hermeneutic::disabled_rules`, and the report reads it from there. Any report on a variant is therefore labelled, not only those made through the CLI. The key is left out when no rule is disabled, so `expected.report.json` did not change (AS-11). `expected.no-return-rule.report.json` gained the key.
- Decided: a program file that cannot be read, or a report that cannot be written, exits with `2` (AS-8).
- Decided: an internal error is a panic caught around the whole pipeline. Its report has the diagnostic code `I001`.
