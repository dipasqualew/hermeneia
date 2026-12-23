//! Test-only proxy for the Lean invocations in typed/verify/lean.rs.
//! Each verification has its own working directory, including on cache hits.

use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

struct Entry {
    dir: PathBuf,
    key: Vec<u8>,
    artifact: Option<&'static str>,
    _lock: fs::File,
}

impl Entry {
    /// Match only known commands. The checker is built in dependency order.
    fn open(args: &[String]) -> io::Result<Option<Self>> {
        let mut sources = vec!["lean-version", "Hermeneia/Classical.lean"];
        let words: Vec<_> = args.iter().map(String::as_str).collect();
        let artifact = match words.as_slice() {
            [
                "-R",
                ".",
                "-o",
                "Hermeneia/Classical.olean",
                "Hermeneia/Classical.lean",
            ] => Some("Hermeneia/Classical.olean"),
            [
                "-R",
                ".",
                "-o",
                "Hermeneia/Check.olean",
                "Hermeneia/Check.lean",
            ] => {
                sources.push("Hermeneia/Check.lean");
                Some("Hermeneia/Check.olean")
            }
            ["-R", ".", "-o", "Obligation.olean", "Obligation.lean"] => {
                sources.extend(["Hermeneia/Check.lean", "Obligation.lean"]);
                Some("Obligation.olean")
            }
            ["--run", "Audit.lean", "Obligation.olean"] => {
                sources.extend([
                    "Hermeneia/Check.lean",
                    "Obligation.lean",
                    "Obligation.olean",
                    "Audit.lean",
                ]);
                None
            }
            _ => return Ok(None),
        };

        // Compare the exact inputs on a hit. The hash only locates a candidate.
        let mut key = Vec::new();
        let mut add = |bytes: &[u8]| {
            key.extend_from_slice(&bytes.len().to_le_bytes());
            key.extend_from_slice(bytes);
        };
        add(env::var_os("ELAN_TOOLCHAIN").unwrap().as_encoded_bytes());
        for arg in args {
            add(arg.as_bytes());
        }
        for path in sources {
            add(&fs::read(path)?);
        }
        let mut hash = DefaultHasher::new();
        key.hash(&mut hash);
        let exe = env::current_exe()?;
        let dir = exe
            .parent()
            .unwrap()
            .join(format!("{:016x}", hash.finish()));
        fs::create_dir_all(&dir)?;
        let lock = fs::File::create(dir.join("lock"))?;
        lock.lock()?;
        Ok(Some(Self {
            dir,
            key,
            artifact,
            _lock: lock,
        }))
    }

    fn restore(&self) -> Option<Vec<u8>> {
        if fs::read(self.dir.join("input")).ok()? != self.key {
            return None;
        }
        let stdout = fs::read(self.dir.join("stdout")).ok()?;
        if let Some(file) = self.artifact {
            fs::copy(self.dir.join("module.olean"), file).ok()?;
        }
        Some(stdout)
    }

    fn save(&self, stdout: &[u8]) -> io::Result<()> {
        // Publish the key last, under the same lock readers take.
        let input = self.dir.join("input");
        fs::write(&input, [])?;
        if let Some(file) = self.artifact {
            fs::copy(file, self.dir.join("module.olean"))?;
        }
        fs::write(self.dir.join("stdout"), stdout)?;
        fs::write(input, &self.key)
    }
}

fn main() -> io::Result<ExitCode> {
    let args: Vec<_> = env::args().skip(1).collect();
    let entry = Entry::open(&args)?;
    if let Some(stdout) = entry.as_ref().and_then(Entry::restore) {
        io::stdout().write_all(&stdout)?;
        return Ok(ExitCode::SUCCESS);
    }

    let output = Command::new("lean")
        .env("PATH", env::var_os("HERMENEIA_TEST_PATH").unwrap())
        .args(&args)
        .output()?;
    if output.status.success() {
        if args == ["--version"] {
            fs::write("lean-version", &output.stdout)?;
        } else if let Some(entry) = entry
            && output.stderr.is_empty()
        {
            entry.save(&output.stdout)?;
        }
    }
    io::stdout().write_all(&output.stdout)?;
    io::stderr().write_all(&output.stderr)?;
    let code = output
        .status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);
    Ok(ExitCode::from(code))
}
