//! Only test subprocesses see the caching Lean launcher. A test that replaces PATH
//! (e.g. to simulate a broken toolchain) automatically bypasses it.

use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

pub fn hermeneia() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hermeneia"));
    if env::var_os("HERMENEIA_TEST_NO_CACHE").is_none() {
        static BIN: OnceLock<PathBuf> = OnceLock::new();
        let bin = BIN.get_or_init(launcher);
        let path = env::var_os("PATH").unwrap_or_default();
        let paths = std::iter::once(bin.clone()).chain(env::split_paths(&path));
        command.env("PATH", env::join_paths(paths).unwrap());
        command.env("HERMENEIA_TEST_PATH", path);
    }
    command
}

/// Build once across integration test binaries, without adding a tool to the installed CLI.
pub fn launcher() -> PathBuf {
    let mut hash = DefaultHasher::new();
    include_bytes!("lean.rs").hash(&mut hash);
    let bin = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("lean-cache")
        .join(format!("{:016x}", hash.finish()));
    fs::create_dir_all(&bin).unwrap();
    let lock = fs::File::create(bin.join("build.lock")).unwrap();
    lock.lock().unwrap();
    let executable = bin.join(format!("lean{}", env::consts::EXE_SUFFIX));
    if !executable.exists() {
        let temp = bin.join(format!("building{}", env::consts::EXE_SUFFIX));
        let status = Command::new("rustc")
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["--edition=2024", "tests/lean_cache/lean.rs", "-o"])
            .arg(&temp)
            .status()
            .unwrap();
        assert!(status.success(), "cannot build the test Lean launcher");
        fs::rename(temp, executable).unwrap();
    }
    bin
}
