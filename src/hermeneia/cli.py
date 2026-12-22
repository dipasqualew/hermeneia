"""Command-line entry point for ``hermeneia``."""

from __future__ import annotations

import argparse
import sys
from collections.abc import Sequence

from hermeneia import __version__

EXIT_USAGE = 2


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="hermeneia",
        description="Compile narration programs under a hermeneutic.",
    )
    parser.add_argument("--version", action="version", version=f"%(prog)s {__version__}")
    return parser


def main(argv: Sequence[str] | None = None) -> int:
    """Run the CLI and return the process exit code."""
    parser = build_parser()
    try:
        parser.parse_args(argv)
    except SystemExit as exc:  # argparse exits for --help, --version and usage errors
        return exc.code if isinstance(exc.code, int) else EXIT_USAGE
    # No subcommands exist yet (E1-07 adds `compile`), so print usage as a usage error.
    parser.print_usage(sys.stderr)
    return EXIT_USAGE
