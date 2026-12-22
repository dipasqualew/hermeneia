//! Command-line entry point for `hermeneia`.

use std::io::Write;

use crate::VERSION;

/// Exit code for a usage error (AS-8).
pub const EXIT_USAGE: u8 = 2;

const USAGE: &str = "usage: hermeneia [-h] [--version]";

const HELP: &str = "\
Compile narration programs under a hermeneutic.

options:
  -h, --help  show this help message and exit
  --version   show program's version number and exit";

/// Runs the CLI with `args` (excluding the program name) and returns the exit code.
///
/// Output goes to `out` and `err` rather than the process streams, so tests can call it directly.
pub fn run(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            let _ = writeln!(out, "{USAGE}\n\n{HELP}");
            0
        }
        Some("--version") => {
            let _ = writeln!(out, "hermeneia {VERSION}");
            0
        }
        Some(other) => {
            let _ = writeln!(
                err,
                "{USAGE}\nhermeneia: error: unrecognized argument: {other}"
            );
            EXIT_USAGE
        }
        // No subcommands exist yet (E1-07 adds `compile`), so print usage as a usage error.
        None => {
            let _ = writeln!(err, "{USAGE}");
            EXIT_USAGE
        }
    }
}
