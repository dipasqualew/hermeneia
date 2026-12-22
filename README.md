# Hermeneia

A language and compiler for computational hermeneutics. See [`brief.md`](brief.md) for the product brief and [`docs/issues/`](docs/issues/README.md) for the backlog.

## Setup

Requires [uv](https://docs.astral.sh/uv/) and Python 3.12 or newer.

```sh
uv sync
```

## Usage

```sh
uv run hermeneia --help
```

## Development

```sh
uv run pytest        # run the tests
uv run ruff check    # lint
uv run ruff format   # format
```
