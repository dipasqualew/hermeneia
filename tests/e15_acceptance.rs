//! Replays every saved typed exchange offline, recounts the work that its record reports, and
//! follows the recorded walkthrough (E15-04).

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use common::{follow, trails};

const DEMO: &str = include_str!("../docs/demo/E15.md");
const EXCHANGES: &str = "fixtures/typed-translations";
const VERSIONS: [&str; 2] = ["original", "reviewed"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn hermeneia(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn string(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("not text: {value}"))
}

/// The part of `name` after its last dot.
fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap()
}

/// The paths of the saved exchanges, from the root of the repository.
fn exchanges() -> Vec<String> {
    let entries = fs::read_dir(root().join(EXCHANGES)).unwrap();
    let dirs = entries.map(Result::unwrap).filter(|e| e.path().is_dir());
    let mut names: Vec<_> = dirs
        .map(|e| format!("{EXCHANGES}/{}", e.file_name().to_str().unwrap()))
        .collect();
    names.sort();
    assert!(names.contains(&format!("{EXCHANGES}/encheiridion")));
    names
}

/// The files with this extension in a directory, by name.
fn files(dir: &Path, extension: &str) -> BTreeMap<String, String> {
    let paths = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    paths
        .filter(|p| p.extension().is_some_and(|e| e == extension))
        .map(|p| (p.file_name().unwrap().to_str().unwrap().into(), read(&p)))
        .collect()
}

/// The text under a `##` heading.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text.split_once(&format!("\n## {heading}\n"));
    let (_, rest) = start.unwrap_or_else(|| panic!("no section {heading}"));
    rest.split_once("\n## ").map_or(rest, |(part, _)| part)
}

/// The rows of the table with these first columns, without backticks.
fn table(text: &str, header: &str) -> Vec<Vec<String>> {
    let mut lines = text.lines().skip_while(|line| !line.starts_with(header));
    assert!(lines.next().is_some(), "no table {header}");
    lines
        .skip(1)
        .map_while(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|line| line.split(" | ").map(|c| c.replace('`', "")).collect())
        .collect()
}

/// Every saved result is what the recorded command gives, also when that is a failure.
#[test]
fn every_saved_exchange_replays() {
    for dir in exchanges() {
        let edits = read(root().join(&dir).join("edits.md"));
        let (_, block) = section(&edits, "Replay").split_once("```sh\n").unwrap();
        let mut lines = block.split_once("\n```").unwrap().0.lines();
        assert_eq!(lines.next(), Some(format!("d={dir}").as_str()));

        let mut compared = BTreeSet::new();
        for line in lines {
            let line = line.replace("$d", &dir);
            let (command, saved) = line.split_once(" | diff ").unwrap();
            let saved = saved.strip_suffix(" -").unwrap();
            let args: Vec<_> = command.split(' ').skip(1).collect();
            let output = hermeneia(root(), &args);
            let code = output.status.code();
            // Without Lean or after an internal error, there is nothing to compare.
            assert!(matches!(code, Some(0..=2)), "{command}: {output:?}");
            assert!(
                String::from_utf8(output.stdout).unwrap() == read(root().join(saved)),
                "{saved} differs from the output of {command}"
            );
            compared.insert(saved.to_owned());
        }
        for version in VERSIONS {
            let path = format!("{dir}/{version}");
            let results = files(&root().join(&path), "json");
            assert!(!results.is_empty(), "{path} has no results");
            for name in results.keys() {
                let saved = format!("{path}/{name}");
                assert!(compared.contains(&saved), "no command gives {saved}");
            }
        }
    }
}

/// The rows that the results of one version should have in its record.
fn results(dir: &str, version: &str) -> Vec<Vec<String>> {
    let path = format!("{dir}/{version}");
    let saved = files(&root().join(&path), "json");
    let modules = files(&root().join(&path), "hn");
    let mut rows = Vec::new();
    for (file, check) in &saved {
        let Some(entry) = file.strip_suffix(".check.json") else {
            continue;
        };
        let json = |text: &str| -> Value { serde_json::from_str(text).unwrap() };
        let module = modules
            .keys()
            .find(|name| **name == format!("{entry}.hn") || name.ends_with(&format!(".{entry}.hn")))
            .unwrap_or_else(|| panic!("{path} has no entry {entry}"));
        let check = json(check);
        let program = format!("{path}/{module}");
        let resolved = hermeneia(root(), &["resolve", &program, "-I", "library"]);
        let resolved = json(std::str::from_utf8(&resolved.stdout).unwrap());
        let start = [entry, string(&check["status"]), string(&resolved["status"])];
        let row = |rest: [&str; 3]| {
            start
                .iter()
                .copied()
                .chain(rest)
                .map(str::to_owned)
                .collect()
        };
        let report = json(&saved[&format!("{entry}.report.json")]);
        let moves = array(&report["moves"]);
        if moves.is_empty() {
            rows.push(row(["-"; 3]));
        }
        for verdict in moves {
            let evidence: Vec<_> = array(&verdict["evidence"])
                .iter()
                .map(|e| format!("{} {}", last(string(&e["name"])), string(&e["result"])))
                .collect();
            let evidence = if evidence.is_empty() {
                "none".to_owned()
            } else {
                evidence.join(", ")
            };
            let claim = last(string(&verdict["claim"]));
            rows.push(row([claim, string(&verdict["outcome"]), &evidence]));
        }
    }
    rows
}

#[test]
fn the_record_separates_the_first_attempt_from_the_review() {
    for dir in exchanges() {
        let edits = read(root().join(&dir).join("edits.md"));
        for (heading, version) in [("First attempt", "original"), ("After review", "reviewed")] {
            let shown = table(section(&edits, heading), "| Entry |");
            assert_eq!(shown, results(&dir, version), "{dir}: {heading}");
        }
    }
}

/// What a person or model can supply, in the order of the record.
const ITEMS: [&str; 9] = [
    "Senses",
    "Premises",
    "Claims",
    "Commitments",
    "Derivations",
    "Proof steps",
    "Countermodels",
    "Countermodel facts",
    "Entry settings",
];

/// The items in a set of modules: the kind and the name of each, with its text.
type Items = BTreeMap<(&'static str, String), String>;

/// Reads the lines alone, so that modules with a syntax error can be counted too.
fn items(modules: &BTreeMap<String, String>) -> Items {
    let mut items = Items::new();
    for (file, text) in modules {
        let module = last(file.strip_suffix(".hn").unwrap());
        let mut current: Option<(&'static str, String)> = None;
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            let name = rest.split([':', '(', ' ']).next().unwrap();
            if line.starts_with(' ') {
                let Some(owner) = current.clone() else {
                    continue;
                };
                let part = match word {
                    "step" => Some(("Proof steps", format!("{}.{name}", owner.1))),
                    "fact" => Some(("Countermodel facts", format!("{}.{rest}", owner.1))),
                    _ => None,
                };
                if let Some(part) = part {
                    assert!(items.insert(part, line.to_owned()).is_none(), "{line}");
                }
                let whole = items.get_mut(&owner).unwrap();
                whole.push('\n');
                whole.push_str(line);
                continue;
            }
            let kind = match word {
                "type" | "subject" | "primitive" | "define" => "Senses",
                "premise" => "Premises",
                "claim" => "Claims",
                "commitment" => "Commitments",
                "derivation" => "Derivations",
                "countermodel" => "Countermodels",
                "hermeneutic" | "enable" | "assume" => "Entry settings",
                _ => {
                    current = None;
                    continue;
                }
            };
            let setting = kind == "Entry settings";
            let key = (
                kind,
                format!("{module}.{}", if setting { line } else { name }),
            );
            assert!(items.insert(key.clone(), line.to_owned()).is_none());
            current = (!setting).then_some(key);
        }
    }
    items
}

/// For each kind: the items kept, changed, added and removed between the versions.
fn supplied(before: &Items, after: &Items) -> Vec<Vec<String>> {
    let count = |kind: &str, items: &Items, counts: &dyn Fn(&(&str, String), &String) -> bool| {
        let found = items
            .iter()
            .filter(|(k, text)| k.0 == kind && counts(k, text));
        found.count().to_string()
    };
    let row = |kind: &&str| {
        vec![
            (*kind).to_owned(),
            count(kind, after, &|k, text| before.get(k) == Some(text)),
            count(kind, after, &|k, text| {
                before.get(k).is_some_and(|old| old != text)
            }),
            count(kind, after, &|k, _| !before.contains_key(k)),
            count(kind, before, &|k, _| !after.contains_key(k)),
        ]
    };
    ITEMS.iter().map(row).collect()
}

/// The declarations that differ, as the record names them.
fn changed(before: &Items, after: &Items) -> BTreeSet<String> {
    let keys = before.keys().chain(after.keys());
    keys.filter(|k| before.get(k) != after.get(k))
        .filter(|(kind, _)| !["Proof steps", "Countermodel facts"].contains(kind))
        .map(|(kind, name)| match *kind {
            "Entry settings" => format!("{}.settings", name.split_once('.').unwrap().0),
            _ => name.clone(),
        })
        .collect()
}

#[test]
fn the_recorded_work_can_be_recounted() {
    for dir in exchanges() {
        let [before, after] =
            VERSIONS.map(|version| items(&files(&root().join(&dir).join(version), "hn")));
        let edits = read(root().join(&dir).join("edits.md"));

        let work = section(&edits, "Who supplied what");
        assert_eq!(table(work, "| Item |"), supplied(&before, &after), "{dir}");
        for (kind, name) in after.keys() {
            if ["Commitments", "Proof steps"].contains(kind) {
                let name = format!("`{}`", last(name));
                assert!(work.contains(&name), "{dir}: {name} has no author");
            }
        }

        let changes = section(&edits, "Changes");
        let rows = table(changes, "| Declaration | Kind | Fault |");
        let listed: Vec<_> = rows.iter().map(|row| row[0].clone()).collect();
        assert_eq!(
            listed.iter().cloned().collect::<BTreeSet<_>>(),
            changed(&before, &after),
            "{dir}"
        );
        // One row and one kind for each declaration.
        assert_eq!(listed.len(), changed(&before, &after).len(), "{dir}");
        assert!(rows.iter().all(|row| ["yes", "no"].contains(&&*row[2])));

        let guide = read(root().join("docs/translation-review.md"));
        let kinds = table(section(&guide, "5. Recording the work"), "| Kind |");
        let kinds: Vec<_> = kinds.iter().map(|row| row[0].clone()).collect();
        assert!(rows.iter().all(|row| kinds.contains(&row[1])), "{dir}");
        let totals = kinds.iter().map(|kind| {
            let of_kind = || rows.iter().filter(|row| row[1] == *kind);
            let faults = of_kind().filter(|row| row[2] == "yes").count();
            vec![
                kind.clone(),
                of_kind().count().to_string(),
                faults.to_string(),
            ]
        });
        assert_eq!(
            table(changes, "| Kind |"),
            totals.collect::<Vec<_>>(),
            "{dir}"
        );
    }
}

/// The counting works on a review that does more than the saved one.
#[test]
fn every_way_to_change_a_module_is_counted() {
    let modules = |text: &str| BTreeMap::from([("A.B.hn".to_owned(), text.to_owned())]);
    let before = items(&modules(
        "typed module A.B\nenable notIntro\nderivation d of c\n  step s: P by suppose\n  step t: Q by suppose\ncommitment old: P\n",
    ));
    let after = items(&modules(
        "typed module A.B\nenable andIntro\nderivation d of c\n  step s: P by ground p\n  step u: Q by suppose\n",
    ));
    let rows = supplied(&before, &after);
    let row = |kind: &str| rows.iter().find(|row| row[0] == kind).unwrap()[1..].join(" ");
    assert_eq!(row("Commitments"), "0 0 0 1");
    assert_eq!(row("Derivations"), "0 1 0 0");
    assert_eq!(row("Proof steps"), "0 1 1 1");
    assert_eq!(row("Entry settings"), "0 0 1 1");
    let expected = ["B.d", "B.old", "B.settings"].map(str::to_owned);
    assert_eq!(changed(&before, &after), BTreeSet::from(expected));
}

/// A place with the inputs of the walkthrough, where its commands can write.
fn workspace() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e15");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("target")).unwrap();
    let reviewed = format!("{EXCHANGES}/encheiridion/reviewed");
    for from in ["library", "fixtures/translations/encheiridion", &reviewed] {
        copy(&root().join(from), &dir.join(from));
    }
    // The library has grown since the model was given its packet.
    for added in ["Things", "Causation", "Parts"] {
        fs::remove_file(dir.join(format!("library/Std.{added}.hn"))).unwrap();
    }
    dir
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        if entry.file_type().unwrap().is_file() {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

/// Runs the page from top to bottom: its commands, its edits and what it says about the results.
#[test]
fn the_walkthrough_matches_real_output() {
    let dir = workspace();
    let edits = table(DEMO, "| Copy | File |");
    let mut messages = String::new();
    for part in DEMO.split("```sh\n").skip(1) {
        let block = part.split_once("\n```").unwrap().0;
        for command in block.lines() {
            let words: Vec<_> = command.split(' ').collect();
            if let ["cp", "-R", from, to] = words[..] {
                copy(&dir.join(from), &dir.join(to));
                let mut own = edits.iter().filter(|edit| edit[0] == to);
                let [_, file, old, new] = &own.next().unwrap()[..] else {
                    panic!("{edits:?}")
                };
                assert!(own.next().is_none());
                let path = dir.join(to).join(file);
                let text = read(&path);
                assert_eq!(text.matches(old.as_str()).count(), 1, "{old}");
                fs::write(path, text.replace(old.as_str(), new)).unwrap();
                continue;
            }
            assert_eq!(words[0], "target/debug/hermeneia");
            let (args, saved) = match &words[1..] {
                [args @ .., ">", file] => (args, Some(file)),
                args => (args, None),
            };
            let output = hermeneia(&dir, args);
            let stderr = String::from_utf8(output.stderr).unwrap();
            let faulty = args[0] == "check-sources" && command.contains("e15-quotation");
            assert_eq!(
                output.status.code(),
                Some(i32::from(faulty)),
                "{command}: {stderr}"
            );
            assert_eq!(stderr.is_empty(), !faulty, "{command}: {stderr}");
            messages.push_str(&stderr);
            if let Some(file) = saved {
                fs::write(dir.join(file), output.stdout).unwrap();
            }
        }
    }
    assert_eq!(edits.len(), 3);
    assert!(DEMO.contains(&format!("```text\n{messages}```\n")));

    // The model was given what the packet command prints for the library of that time.
    assert_eq!(
        read(dir.join("target/e15-packet.md")),
        read(
            root()
                .join(EXCHANGES)
                .join("encheiridion")
                .join("packet.md")
        )
    );

    let trails = trails(DEMO);
    assert_eq!(trails.len(), 1);
    let (page, rows) = &trails[0];
    assert_eq!(rows.len(), 6);
    follow(&read(dir.join(page)), rows).unwrap();

    faults_are_told_apart(&dir);
}

fn faults_are_told_apart(dir: &Path) {
    let json = |path: String| -> Value { serde_json::from_str(&read(dir.join(path))).unwrap() };
    let shown = table(DEMO, "| Copy | Source check |");
    assert_eq!(shown.len(), 3);
    for row in &shown {
        let check = json(format!("{}.check.json", row[0]));
        let report = json(format!("{}.report.json", row[0]));
        let entry = last(string(&report["entry"]));
        let saved: Value = serde_json::from_str(&read(root().join(format!(
            "{EXCHANGES}/encheiridion/reviewed/{entry}.report.json"
        ))))
        .unwrap();
        let verdict = &report["moves"][0];
        assert_eq!(last(string(&verdict["claim"])), "death_not_terrible");
        let evidence = &verdict["evidence"][0];
        let problem = match array(&check["defects"]) {
            [] => &evidence["problem"],
            [defect] => {
                assert!(evidence["problem"].is_null());
                defect
            }
            more => panic!("{more:?}"),
        };
        let place = format!(
            "{} at {} line {}",
            string(&problem["code"]),
            string(&problem["module"]),
            problem["span"]["line"]
        );
        let found = [
            string(&check["status"]),
            string(&verdict["outcome"]),
            string(&evidence["result"]),
            &place,
        ];
        assert_eq!(row[1..], found, "{}", row[0]);
        // The other claim does not depend on the fault.
        assert_eq!(
            report["moves"][1]["outcome"], saved["moves"][1]["outcome"],
            "{}",
            row[0]
        );
    }
}

/// The summary on the page agrees with the record that the tests above recount.
#[test]
fn the_summary_agrees_with_the_record() {
    let dir = format!("{EXCHANGES}/encheiridion");
    let summary = table(DEMO, "| | First attempt | After review |");
    let expected = VERSIONS.map(|version| {
        let rows = results(&dir, version);
        let entries: BTreeMap<_, _> = rows.iter().map(|r| (&r[0], (&r[1], &r[2]))).collect();
        let of = |n: usize, all: usize| format!("{n} of {all}");
        let accepted = rows.iter().filter(|r| r[5].ends_with(" accepted")).count();
        let outcome = |entry: &str| {
            let mut found = rows.iter();
            let row = found.find(|r| r[0] == entry && r[3] == "death_not_terrible");
            row.unwrap()[4].clone()
        };
        let passed = entries.values().filter(|e| e.0 == "passed").count();
        let resolved = entries.values().filter(|e| e.1 == "resolved").count();
        [
            of(passed, entries.len()),
            of(resolved, entries.len()),
            of(accepted, rows.len()),
            outcome("AsWritten"),
            outcome("WithSocrates"),
        ]
    });
    for (n, expected) in expected.iter().enumerate() {
        let shown: Vec<_> = summary.iter().map(|row| row[n + 1].clone()).collect();
        assert_eq!(shown, *expected);
    }

    let edits = read(root().join(&dir).join("edits.md"));
    let work = table(section(&edits, "Who supplied what"), "| Item |");
    for row in table(DEMO, "| Supplied |") {
        let counts = work.iter().find(|item| item[0] == row[0]).unwrap();
        let count = |n: usize| counts[n].parse::<u32>().unwrap();
        // A changed item was the model's to begin with.
        let expected = [count(1) + count(2), count(3)].map(|n| n.to_string());
        assert_eq!(row[1..], expected, "{}", row[0]);
    }
    let rows = table(section(&edits, "Changes"), "| Declaration |");
    assert!(DEMO.contains(&format!("changed {} declarations", rows.len())));
    assert!(rows.iter().all(|row| row[2] == "no"));
}
