//! Replays every saved translation offline, and the recorded walk through them, with the built
//! binary (E5-06).
//!
//! The commands come from the `Replay` section of each `edits.md`, so the reading, the import
//! directories and the disabled rules are the ones that the record gives to a reader.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

const DEMO: &str = include_str!("../docs/demo/E5.md");
const TRANSLATIONS: &str = "fixtures/translations";
const BINARY: &str = "target/debug/hermeneia ";
const REQUIRED: [&str; 8] = [
    "passage.txt",
    "packet.md",
    "model.txt",
    "raw_response.txt",
    "program.hn",
    "edits.md",
    "review.md",
    "report.json",
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Runs the binary from the root of the repository, with no environment and so no credentials.
fn hermeneia(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(root())
        .env_clear()
        .args(args)
        .output()
        .unwrap()
}

/// The names of the saved exchanges.
fn exchanges() -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(root().join(TRANSLATIONS))
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The files of an exchange, by name.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            (name, fs::read(entry.path()).unwrap())
        })
        .collect()
}

/// An empty directory for the files that a test writes.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The lines of the `sh` block under `## Replay`.
fn recorded(edits: &str) -> Option<Vec<&str>> {
    let (_, replay) = edits.split_once("\n## Replay\n")?;
    let (_, block) = replay.split_once("```sh\n")?;
    let (commands, _) = block.split_once("\n```")?;
    Some(commands.lines().collect())
}

/// Replays the exchange `name` from the files in `dir`, which can be a copy. An error names the
/// exchange and the file.
fn replay(name: &str, dir: &Path) -> Result<(), String> {
    let fail = |file: &str, problem: &str| Err(format!("{name}/{file}: {problem}"));
    let saved = files(dir);
    for file in REQUIRED {
        if saved.get(file).is_none_or(Vec::is_empty) {
            return fail(file, "missing or empty");
        }
    }
    let text = |file: &str| String::from_utf8(saved[file].clone()).unwrap();
    let edits = text("edits.md");
    let Some((first, commands)) = recorded(&edits)
        .as_deref()
        .and_then(<[_]>::split_first)
        .map(|(first, rest)| (*first, rest.to_vec()))
    else {
        return fail("edits.md", "no replay commands");
    };
    if first != format!("d={TRANSLATIONS}/{name}") {
        return fail("edits.md", "the replay is of another directory");
    }

    let mut compared = BTreeSet::new();
    let mut source_checked = false;
    for line in commands {
        let (command, report) = match line.split_once(" | diff $d/") {
            Some((command, rest)) => (command, rest.strip_suffix(" -")),
            None => (line, None),
        };
        let Some(command) = command.strip_prefix("hermeneia ") else {
            return fail("edits.md", &format!("not a hermeneia command: {line}"));
        };
        let words: Vec<_> = command.split(' ').collect();
        // Name a missing file here, because the message of the binary has the path of the copy.
        for file in words.iter().filter_map(|word| word.strip_prefix("$d/")) {
            if !saved.contains_key(file) {
                return fail(file, "missing");
            }
        }
        let place = dir.to_str().unwrap();
        let args: Vec<_> = words.iter().map(|word| word.replace("$d", place)).collect();
        let output = hermeneia(&args);
        if !output.status.success() {
            let file = words.get(1).and_then(|word| word.strip_prefix("$d/"));
            let message = String::from_utf8_lossy(&output.stderr);
            return fail(file.unwrap_or("edits.md"), &format!("{line}\n{message}"));
        }
        if let Some(report) = report {
            match saved.get(report) {
                None => return fail(report, "missing"),
                Some(expected) if *expected != output.stdout => {
                    return fail(report, &format!("differs from the output of {line}"));
                }
                Some(_) => compared.insert(report),
            };
            if report == "report.json" && words[..2] != ["compile", "$d/program.hn"] {
                return fail(report, "not compared with the compiled program");
            }
        }
        source_checked |= command == "check-translation $d/program.hn --passage $d/passage.txt";
    }
    if !source_checked {
        return fail("passage.txt", "the program is not checked against it");
    }
    let is_json = |file: &&String| Path::new(file).extension().is_some_and(|e| e == "json");
    if let Some(file) = saved
        .keys()
        .filter(is_json)
        .find(|file| !compared.contains(file.as_str()))
    {
        return fail(file, "no replay command is compared with it");
    }
    Ok(())
}

#[test]
fn every_saved_translation_replays_offline() {
    let names = exchanges();
    for required in ["backward-glance", "encheiridion"] {
        assert!(names.iter().any(|name| name == required), "no {required}");
    }
    let mut problems = Vec::new();
    for name in &names {
        let dir = root().join(TRANSLATIONS).join(name);
        let before = files(&dir);
        problems.extend(replay(name, &dir).err());
        // The packet and the reply, like everything else, stay as they were saved.
        assert_eq!(files(&dir), before, "{name}");
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Each control changes one file in a copy, and the failure names that file.
#[test]
fn missing_or_changed_evidence_is_named() {
    let copy = |name: &str| {
        let dir = scratch("e5_controls");
        for (file, bytes) in files(&root().join(TRANSLATIONS).join(name)) {
            fs::write(dir.join(file), bytes).unwrap();
        }
        dir
    };
    for name in exchanges() {
        assert_eq!(replay(&name, &copy(&name)), Ok(()));
        for file in files(&copy(&name)).keys() {
            // Notes that no command reads.
            if file == "source.md" {
                continue;
            }
            let dir = copy(&name);
            fs::remove_file(dir.join(file)).unwrap();
            let problem = replay(&name, &dir).unwrap_err();
            assert!(problem.starts_with(&format!("{name}/")), "{problem}");
            assert!(problem.contains(file.as_str()), "{file}: {problem}");
        }
    }

    for (name, file, from, to) in [
        (
            "backward-glance",
            "report.json",
            "hermeneutical_leap",
            "narrative_consequence",
        ),
        (
            "backward-glance",
            "expected.WithProposal.check.json",
            "\"verified\"",
            "\"conditional\"",
        ),
        ("encheiridion", "report.json", "W001", "W002"),
        // The program no longer quotes the passage.
        ("encheiridion", "passage.txt", "Socrates", "Plato"),
    ] {
        let dir = copy(name);
        let original = fs::read_to_string(dir.join(file)).unwrap();
        let changed = original.replacen(from, to, 1);
        assert_ne!(changed, original);
        fs::write(dir.join(file), changed).unwrap();
        let problem = replay(name, &dir).unwrap_err();
        assert!(problem.starts_with(&format!("{name}/")), "{problem}");
        assert!(problem.contains(file), "{problem}");
    }

    // A saved report that no command reproduces is not left unchecked.
    let dir = copy("encheiridion");
    fs::write(dir.join("extra.json"), "{}").unwrap();
    let problem = replay("encheiridion", &dir).unwrap_err();
    assert!(
        problem.starts_with("encheiridion/extra.json: "),
        "{problem}"
    );
}

/// The recorded options reach the compiler: with its rule disabled, the first move is a leap.
#[test]
fn the_recorded_settings_are_the_ones_replayed() {
    let name = "backward-glance";
    let dir = scratch("e5_settings");
    for (file, bytes) in files(&root().join(TRANSLATIONS).join(name)) {
        fs::write(dir.join(file), bytes).unwrap();
    }
    let edits = fs::read_to_string(dir.join("edits.md")).unwrap();
    let disabled = edits.replace(
        "--hermeneutic orpheus |",
        "--hermeneutic orpheus --disable-rule return_condition |",
    );
    assert_ne!(disabled, edits);
    fs::write(dir.join("edits.md"), disabled).unwrap();
    let problem = replay(name, &dir).unwrap_err();
    assert!(
        problem.starts_with("backward-glance/report.json: differs"),
        "{problem}"
    );
}

/// Requires `shown`, an excerpt, to agree with `actual`. An object may leave out fields. A list of
/// objects may leave out entries, and each is found by what identifies it. Any other list is whole.
fn agrees(shown: &Value, actual: &Value, at: &str) {
    match shown {
        Value::Object(fields) => {
            for (name, value) in fields {
                agrees(value, &actual[name], &format!("{at}.{name}"));
            }
        }
        Value::Array(items) if items.iter().any(Value::is_object) => {
            for item in items {
                let keys: Vec<_> = ["claim", "id", "from", "to"]
                    .into_iter()
                    .filter(|key| item.get(key).is_some())
                    .collect();
                assert!(!keys.is_empty(), "{at}: {item}");
                let mut found = actual
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|entry| keys.iter().all(|key| entry[key] == item[key]));
                let at = format!("{at}[{item}]");
                let one = found.next().unwrap_or_else(|| panic!("{at} is missing"));
                assert!(found.next().is_none(), "{at} is ambiguous");
                agrees(item, one, &at);
            }
        }
        _ => assert_eq!(shown, actual, "{at}"),
    }
}

/// Runs each command of the page and compares it with the excerpt after it.
#[test]
fn the_recorded_demo_matches_real_output() {
    let mut excerpts = 0;
    for part in DEMO.split("```sh\n").skip(1) {
        let (command, rest) = part.split_once("\n```\n").unwrap();
        let args = command.strip_prefix(BINARY).unwrap();
        let (args, saved) = match args.split_once(" > ") {
            Some((args, _)) => (args, true),
            None => (args, false),
        };
        let args: Vec<_> = args.split(' ').map(str::to_owned).collect();
        let output = hermeneia(&args);
        assert!(output.status.success(), "{command}");
        if saved {
            let snapshot = root().join("fixtures/translation-packet/expected.orpheus.md");
            assert_eq!(output.stdout, fs::read(snapshot).unwrap());
            continue;
        }
        let (_, block) = rest.split_once("```json\n").unwrap();
        let (shown, _) = block.split_once("```").unwrap();
        let actual = serde_json::from_slice(&output.stdout).unwrap();
        agrees(&serde_json::from_str(shown).unwrap(), &actual, command);
        excerpts += 1;
    }
    assert_eq!(excerpts, 4);
}

#[test]
fn the_demo_quotes_the_original_replies() {
    let replies: Vec<_> = exchanges()
        .iter()
        .map(|name| root().join(TRANSLATIONS).join(name))
        .map(|dir| fs::read_to_string(dir.join("raw_response.txt")).unwrap())
        .collect();
    let mut quotes = 0;
    for part in DEMO.split("```hn\n").skip(1) {
        let (quote, _) = part.split_once("```").unwrap();
        assert!(replies.iter().any(|reply| reply.contains(quote)), "{quote}");
        quotes += 1;
    }
    assert_eq!(quotes, 4);
}
