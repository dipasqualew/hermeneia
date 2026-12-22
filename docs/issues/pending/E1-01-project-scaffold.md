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

- [ ] `pyproject.toml` (Python ≥ 3.12, managed with `uv`), with package `hermeneia` under `src/hermeneia/`.
- [ ] Console script `hermeneia` → `hermeneia.cli:main`. For now it prints usage and exits with `2`.
- [ ] `pytest` as a dev dependency, a `tests/` folder and one smoke test that imports the package and runs `main(["--help"])`.
- [ ] `ruff` for linting and formatting, configured in `pyproject.toml`.
- [ ] A `.gitignore` for Python and uv artefacts.
- [ ] A short README stub with how to install and run the tests. E6 completes it.
- [ ] Record AS-1 (language and tooling) in `docs/assumptions.md` as decided, or update it if the choice changes.

## Acceptance criteria

- `uv run pytest` passes on a fresh clone.
- `uv run hermeneia --help` prints usage.
- `uv run ruff check` is clean.

## Notes

- Keep runtime dependencies at zero for E1, using only the standard library.
- No CI yet. It comes in E6, or earlier if it is cheap.
