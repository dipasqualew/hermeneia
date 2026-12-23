//! Replays the saved typed exchange about Epictetus without a model (E15-03).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const DIR: &str = "fixtures/typed-translations/encheiridion";
const PASSAGE: &str = "fixtures/translations/encheiridion/passage.txt";
const MODULES: [&str; 5] = [
    "Terms",
    "Argument",
    "Additions",
    "AsWritten",
    "WithSocrates",
];
const CONDITIONAL: &str = "Encheiridion5.Argument.socrates_would_see";
const ADDITION: &str = "Encheiridion5.Additions.socrates_unafraid";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// Runs a command that succeeds without a message, and returns its stdout.
fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        (output.status.code(), err.as_str()),
        (Some(0), ""),
        "{args:?}"
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The saved report of `entry`, after checking that both commands still give what was saved.
fn replayed(version: &str, entry: &str) -> Value {
    let program = format!("{DIR}/{version}/Encheiridion5.{entry}.hn");
    let edition = format!("Long={PASSAGE}");
    let sources = run(&[
        "check-sources",
        &program,
        "-I",
        "library",
        "--edition",
        &edition,
    ]);
    assert_eq!(
        sources,
        read(&format!("{DIR}/{version}/{entry}.check.json"))
    );
    let sources: Value = serde_json::from_str(&sources).unwrap();
    assert_eq!(sources["status"], "passed");

    let report = run(&["verify", &program, "-I", "library"]);
    assert_eq!(
        report,
        read(&format!("{DIR}/{version}/{entry}.report.json"))
    );
    serde_json::from_str(&report).unwrap()
}

fn outcomes(report: &Value) -> [&str; 2] {
    let moves = report["moves"].as_array().unwrap();
    assert_eq!(moves.len(), 2);
    assert_eq!(
        moves[0]["claim"],
        "Encheiridion5.Argument.death_not_terrible"
    );
    [0, 1].map(|i| moves[i]["outcome"].as_str().unwrap())
}

#[test]
fn the_original_files_are_the_models_words() {
    let reply = read(&format!("{DIR}/raw_response.txt"));
    assert_eq!(reply.matches("```hn\n").count(), MODULES.len());
    for module in MODULES {
        let text = read(&format!("{DIR}/original/Encheiridion5.{module}.hn"));
        let block = format!("### Encheiridion5.{module}.hn\n\n```hn\n{text}```\n");
        assert!(reply.contains(&block), "{module}");
    }
}

/// `edits.md` says which files the review changed.
#[test]
fn the_review_changed_two_files() {
    let changed: Vec<_> = MODULES
        .into_iter()
        .filter(|module| {
            let text = |version| read(&format!("{DIR}/{version}/Encheiridion5.{module}.hn"));
            text("original") != text("reviewed")
        })
        .collect();
    assert_eq!(changed, ["Argument", "AsWritten"]);
}

#[test]
fn both_versions_replay_with_the_same_outcomes() {
    let leap = "unwarranted_in_scope";
    for version in ["original", "reviewed"] {
        assert_eq!(outcomes(&replayed(version, "AsWritten")), [leap, leap]);
        assert_eq!(
            outcomes(&replayed(version, "WithSocrates")),
            ["verified", leap]
        );
    }
}

/// The conditional is the only ground of the text, and the runs differ by the commitment alone.
#[test]
fn the_reviewed_runs_differ_by_one_commitment() {
    let [without, with] = ["AsWritten", "WithSocrates"].map(|entry| {
        let report = read(&format!("{DIR}/reviewed/{entry}.report.json"));
        serde_json::from_str::<Value>(&report).unwrap()
    });
    for field in ["hermeneutic", "enabled_rules"] {
        assert_eq!(without[field], with[field]);
    }
    // The same senses, premises and claims, with the same words.
    for name in ["Encheiridion5.Terms", "Encheiridion5.Argument"] {
        let module = |report: &Value| {
            let mut modules = report["modules"].as_array().unwrap().iter();
            modules.find(|m| m["name"] == name).unwrap().clone()
        };
        assert_eq!(module(&without), module(&with));
    }
    let from = without["moves"][0]["from"].as_array().unwrap();
    assert_eq!(from.len(), 1);
    assert_eq!(from[0]["name"], CONDITIONAL);

    let assumed = |report: &Value| -> Vec<Value> { report["assumed"].as_array().unwrap().clone() };
    let before = assumed(&without);
    let mut after = assumed(&with);
    after.retain(|ground| !before.contains(ground));
    assert_eq!(after.len(), 1);
    assert_eq!(after[0], ADDITION);
    assert_eq!(assumed(&with).len(), before.len() + 1);
    assert_eq!(with["moves"][0]["rests_on"], json!([CONDITIONAL, ADDITION]));

    // It is the editor's, and has no words of the passage.
    let modules = with["modules"].as_array().unwrap();
    let addition = modules
        .iter()
        .flat_map(|module| module["declarations"].as_array().unwrap())
        .find(|declaration| declaration["name"] == ADDITION)
        .unwrap();
    assert_eq!(addition["role"], "commitment");
    assert!(addition["sources"].as_array().is_none_or(Vec::is_empty));
}

#[test]
fn the_reader_shows_the_added_premise() {
    let [without, with] =
        ["AsWritten", "WithSocrates"].map(|entry| format!("{DIR}/reviewed/{entry}.report.json"));
    let page = run(&["view", &without, &with]);
    let (_, rest) = page.split_once("Grounds assumed only after").unwrap();
    let (only_after, _) = rest.split_once("Rules enabled in both").unwrap();
    assert!(only_after.contains("socrates_unafraid"));
    assert!(only_after.contains("commitment, added by the editor"));
    assert!(!only_after.contains("socrates_would_see"));
}
