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

Set up an empty but working Python package with a CLI entry point and a test runner, so that the later issues only add behaviour.

## Tasks

- [x] `pyproject.toml` (Python ≥ 3.12, managed with `uv`), with package `hermeneia` under `src/hermeneia/`.
- [x] Console script `hermeneia` → `hermeneia.cli:main`. For now it prints usage and exits with `2`.
- [x] `pytest` as a dev dependency, a `tests/` folder and one smoke test that imports the package and runs `main(["--help"])`.
- [x] `ruff` for linting and formatting, configured in `pyproject.toml`.
- [x] A `.gitignore` for Python and uv artefacts.
- [x] A short README stub with how to install and run the tests. E6 completes it.
- [x] Record AS-1 (language and tooling) in `docs/assumptions.md` as decided, or update it if the choice changes.

## Acceptance criteria

- `uv run pytest` passes on a fresh clone.
- `uv run hermeneia --help` prints usage.
- `uv run ruff check` is clean.

## Notes

- Keep runtime dependencies at zero for E1, using only the standard library.
- No CI yet. It comes in E6, or earlier if it is cheap.
- Decided: build backend is `hatchling` (src layout), and `uv.lock` is committed so a fresh clone resolves the same dev tools.
- Decided: `main(argv)` returns the exit code instead of calling `sys.exit`, so tests can call it directly. `--help` and `--version` exit `0`. Running with no subcommand prints usage to stderr and returns `2` (AS-8).
- Ruff rule set: `E, F, W, I, B, UP, SIM, RUF`, line length 100.
- Tested locally on Python 3.14. `requires-python = ">=3.12"` is not yet tested on 3.12; E6 CI should cover it.
