//! The CLI with a cache of Lean findings that the integration tests share. Tests of failures of
//! Lean set `HERMENEIA_NO_CACHE`, and so can anyone who wants every test to run Lean.

use std::process::Command;

pub fn hermeneia() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hermeneia"));
    command.env("XDG_CACHE_HOME", env!("CARGO_TARGET_TMPDIR"));
    command
}
