//! Runs the pinned Lean on generated files, in a folder of its own that is removed afterwards.
//!
//! The checker's sources are part of this binary, so no file that happens to be nearby can take
//! their place.
//!
//! Findings are kept on disk and reused while everything that Lean would read is unchanged.

use std::cell::OnceCell;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

const PIN: &str = include_str!("../../../../lean-toolchain");
const CLASSICAL: &str = include_str!("../../../../lean/Hermeneia/Classical.lean");
const CHECK: &str = include_str!("../../../../lean/Hermeneia/Check.lean");
const AUDIT: &str = include_str!("../../../../lean/Hermeneia/Audit.lean");
/// This file decides what counts as a finding, so a change to it also makes old ones unusable.
const RUNNER: &str = include_str!("lean.rs");

/// The pinned toolchain, such as `leanprover/lean4:v4.37.1`.
pub(super) fn toolchain() -> &'static str {
    PIN.trim()
}

/// What the checker says about one piece of evidence.
pub(super) enum Finding {
    /// The audit confirms it. For a derivation, these are the grounds that it uses.
    Accepted(Vec<String>),
    /// The first problem and its particulars.
    Rejected(Vec<String>),
}

/// A folder that is deleted when this is dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let time = std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("hermeneia-{}-{time}-{count}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        // This fails if the folder exists, so nobody can have put files there.
        builder.create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Where the finding for one obligation is kept: a JSON file with its inputs and the words of the
/// checker. The name is only a hash, so the inputs are compared when it is read.
struct Entry {
    path: PathBuf,
    inputs: [String; 7],
}

impl Entry {
    /// There is none if `HERMENEIA_NO_CACHE` is set or there is no folder for caches.
    fn new(obligation: &str, verdict: &str) -> Option<Self> {
        if env::var_os("HERMENEIA_NO_CACHE").is_some() {
            return None;
        }
        let inputs = [
            toolchain(),
            CLASSICAL,
            CHECK,
            AUDIT,
            RUNNER,
            verdict,
            obligation,
        ]
        .map(str::to_owned);
        let mut hash = DefaultHasher::new();
        inputs.hash(&mut hash);
        let caches = match env::var_os("XDG_CACHE_HOME") {
            Some(path) if !path.is_empty() => PathBuf::from(path),
            _ => PathBuf::from(env::var_os("HOME")?).join(".cache"),
        };
        let path = caches
            .join("hermeneia/lean")
            .join(format!("{:016x}.json", hash.finish()));
        Some(Self { path, inputs })
    }

    fn load(&self) -> Option<Vec<String>> {
        let text = fs::read(&self.path).ok()?;
        let (inputs, words): ([String; 7], Vec<String>) = serde_json::from_slice(&text).ok()?;
        (inputs == self.inputs && !words.is_empty()).then_some(words)
    }

    /// The cache only saves time, so a failure to write is ignored. The rename keeps an
    /// interrupted or parallel run from leaving part of an entry.
    fn save(&self, words: &[String]) {
        let temporary = self.path.with_extension(std::process::id().to_string());
        let _ = serde_json::to_vec(&(&self.inputs, words))
            .map_err(io::Error::from)
            .and_then(|text| {
                fs::create_dir_all(self.path.parent().unwrap_or(Path::new("")))?;
                fs::write(&temporary, text)?;
                fs::rename(&temporary, &self.path)
            });
    }
}

/// The words of the checker as a finding.
fn finding(words: Vec<String>) -> Finding {
    if words[0] == "accepted" {
        Finding::Accepted(words[1..].to_vec())
    } else {
        Finding::Rejected(words)
    }
}

/// The pinned Lean, ready for obligations.
pub(super) struct Lean {
    folder: Folder,
    /// Whether the checker compiled, once an obligation has needed it.
    checker: OnceCell<Result<(), String>>,
}

struct Ran {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Ran {
    /// What went wrong, for a message.
    fn failure(&self, doing: &str) -> String {
        let code = self
            .code
            .map_or("a signal".to_owned(), |code| format!("exit code {code}"));
        let detail = format!("{}{}", self.stdout, self.stderr);
        format!("Lean failed with {code} {doing}: {}", detail.trim())
    }
}

/// Runs a program in `folder`, which is also where Lean finds compiled modules.
fn run(folder: &Path, program: &str, args: &[&str]) -> io::Result<Ran> {
    let output = Command::new(program)
        .args(args.iter().map(OsStr::new))
        .current_dir(folder)
        .env("ELAN_TOOLCHAIN", toolchain())
        .env("LEAN_PATH", folder)
        .env_remove("LEAN_SYSROOT")
        .output()?;
    Ok(Ran {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

impl Lean {
    /// Finds the pinned Lean. The error says why it cannot.
    pub(super) fn start() -> Result<Self, String> {
        let folder = Folder::new().map_err(|e| format!("cannot make a temporary folder: {e}"))?;
        // elan would download a missing toolchain, so ask it first. Lean can also be installed
        // without elan.
        if let Ok(listed) = run(&folder.0, "elan", &["toolchain", "list"])
            && !listed
                .stdout
                .lines()
                .any(|line| line.split_whitespace().next() == Some(toolchain()))
        {
            return Err(format!(
                "{0} is not installed. Run `elan toolchain install {0}` once",
                toolchain()
            ));
        }
        let lean = Self {
            folder,
            checker: OnceCell::new(),
        };
        let version = lean.run(&["--version"])?;
        let (_, pinned) = toolchain().rsplit_once(":v").unwrap_or_default();
        if !version.stdout.contains(&format!("(version {pinned},")) {
            return Err(version.failure(&format!("instead of being version {pinned}")));
        }
        Ok(lean)
    }

    fn compile_checker(&self) -> Result<(), String> {
        self.write("Audit.lean", AUDIT)?;
        fs::create_dir(self.folder.0.join("Hermeneia"))
            .map_err(|e| format!("cannot write the checker: {e}"))?;
        for (name, source) in [("Classical", CLASSICAL), ("Check", CHECK)] {
            let module = format!("Hermeneia/{name}");
            self.write(&format!("{module}.lean"), source)?;
            let ran = self.compile(&module)?;
            if ran.code != Some(0) {
                return Err(ran.failure("compiling the checker"));
            }
        }
        Ok(())
    }

    fn run(&self, args: &[&str]) -> Result<Ran, String> {
        run(&self.folder.0, "lean", args).map_err(|e| format!("cannot run `lean`: {e}"))
    }

    fn write(&self, name: &str, text: &str) -> Result<(), String> {
        fs::write(self.folder.0.join(name), text).map_err(|e| format!("cannot write {name}: {e}"))
    }

    fn compile(&self, module: &str) -> Result<Ran, String> {
        let [olean, source] = ["olean", "lean"].map(|kind| format!("{module}.{kind}"));
        self.run(&["-R", ".", "-o", &olean, &source])
    }

    /// Checks one generated file. Evidence is accepted only when the audit gives `verdict`. The
    /// error says why there is no finding.
    pub(super) fn judge(&self, obligation: &str, verdict: &str) -> Result<Finding, String> {
        let entry = Entry::new(obligation, verdict);
        if let Some(words) = entry.as_ref().and_then(Entry::load) {
            return Ok(finding(words));
        }
        let words = self.check(obligation, verdict)?;
        if let Some(entry) = entry {
            entry.save(&words);
        }
        Ok(finding(words))
    }

    /// Has Lean check one generated file, and returns what the checker said if that can be
    /// trusted.
    fn check(&self, obligation: &str, verdict: &str) -> Result<Vec<String>, String> {
        self.checker
            .get_or_init(|| self.compile_checker())
            .clone()?;
        self.write("Obligation.lean", obligation)?;
        // The result for another obligation must not pass for this one.
        match fs::remove_file(self.folder.0.join("Obligation.olean")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                return Err(format!("cannot remove an earlier result: {e}"));
            }
            _ => (),
        }
        let compiled = self.compile("Obligation")?;
        let words = compiled
            .stdout
            .lines()
            .find_map(|line| serde_json::from_str::<Vec<String>>(line).ok());
        let Some(words) = words.filter(|words| !words.is_empty()) else {
            return Err(compiled.failure("checking the evidence"));
        };
        if words[0] != "accepted" {
            return Ok(words);
        }
        if compiled.code != Some(0) {
            return Err(compiled.failure("proving the verdict"));
        }
        let audit = self.run(&["--run", "Audit.lean", "Obligation.olean"])?;
        if audit.code == Some(0) && audit.stdout.trim() == verdict {
            Ok(words)
        } else {
            Err(audit.failure("auditing the verdict"))
        }
    }
}
