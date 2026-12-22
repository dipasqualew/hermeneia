//! Replays the saved model translations without a model (E5-04, E5-05).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const DIR: &str = "fixtures/translations/backward-glance";
const LEAP: &str = "hermeneutical_leap";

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

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn compile() -> String {
    let program = format!("{DIR}/program.hn");
    run(&["compile", &program, "--hermeneutic", "orpheus"])
}

fn check(entry: &str) -> String {
    run(&["check", entry, "-I", "library"])
}

/// The outcomes of the supplied step and of the conclusion.
fn outcomes(report: &str) -> [String; 2] {
    let report = parse(report);
    ["LossIsDestructionByLove", "LoveAlwaysDestroys"].map(|name| {
        let claim = report["claims"]
            .as_array()
            .unwrap()
            .iter()
            .find(|claim| claim["claim"] == format!("LoveDestroys.Argument.{name}"))
            .unwrap();
        claim["outcome"].as_str().unwrap().to_owned()
    })
}

/// The atoms without their places in the program, and what was made of them.
fn substance(report: &str) -> (Value, Value) {
    let mut report = parse(report);
    for atom in report["atoms"].as_array_mut().unwrap() {
        atom.as_object_mut().unwrap().remove("span");
    }
    (report["atoms"].take(), report["relationships"].take())
}

#[test]
fn the_saved_files_are_the_models_words() {
    let reply = read(&format!("{DIR}/raw_response.txt"));
    for (heading, file) in [
        ("## program.hn", "program.hn"),
        ("### LoveDestroys.Terms.hn", "LoveDestroys.Terms.hn"),
        ("### LoveDestroys.Argument.hn", "LoveDestroys.Argument.hn"),
        (
            "### LoveDestroys.WithProposal.hn",
            "LoveDestroys.WithProposal.hn",
        ),
    ] {
        let text = read(&format!("{DIR}/{file}"));
        assert!(
            reply.contains(&format!("{heading}\n\n```hn\n{text}```\n")),
            "{file}"
        );
    }
    assert_eq!(
        read(&format!("{DIR}/passage.txt")),
        read("fixtures/backward-glance/passage.txt")
    );
}

#[test]
fn the_narration_agrees_with_the_reference() {
    let report = compile();
    assert_eq!(report, read(&format!("{DIR}/report.json")));
    let (atoms, relationships) = substance(&report);
    let marked = read("fixtures/inference-marker/expected.report.json");
    assert_eq!((atoms, relationships.clone()), substance(&marked));
    let (_, reference) = substance(&read("fixtures/backward-glance/expected.report.json"));
    assert_eq!(relationships, reference);

    let program = format!("{DIR}/program.hn");
    let passage = format!("{DIR}/passage.txt");
    let result = parse(&run(&[
        "check-translation",
        &program,
        "--passage",
        &passage,
    ]));
    assert_eq!(result["status"], "passed");
}

#[test]
fn only_the_enabled_proposal_closes_the_gap() {
    let before = compile();
    for (entry, expected) in [("Argument", LEAP), ("WithProposal", "verified")] {
        let report = check(&format!("{DIR}/LoveDestroys.{entry}.hn"));
        assert_eq!(report, read(&format!("{DIR}/expected.{entry}.check.json")));
        assert_eq!(outcomes(&report), [expected; 2]);
    }
    let report = parse(&read(&format!("{DIR}/expected.WithProposal.check.json")));
    let fact = report["claims"][1]["facts"]
        .as_array()
        .unwrap()
        .last()
        .unwrap();
    assert_eq!(
        fact["rests_on"],
        json!({
            "assumptions": [
                "LoveDestroys.WithProposal.LossCountsAsDestruction",
                "LoveDestroys.WithProposal.OneCaseShowsAll",
            ],
            "unresolved": [],
        })
    );
    assert_eq!(compile(), before);
}

#[test]
fn neither_a_citation_nor_an_import_closes_the_gap() {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("model_handoff");
    fs::create_dir_all(&directory).unwrap();
    let copy = |file: &str, text: &str| fs::write(directory.join(file), text).unwrap();
    for file in ["Terms", "WithProposal"].map(|name| format!("LoveDestroys.{name}.hn")) {
        copy(&file, &read(&format!("{DIR}/{file}")));
    }
    let argument = read(&format!("{DIR}/LoveDestroys.Argument.hn"));
    let source = "  source \"Therefore love always destroys what it loves.\"\n";
    let cited = argument.replace(
        source,
        &format!("{source}  cited_grounds LossIsDestructionByLove\n"),
    );
    assert_ne!(cited, argument);
    copy("LoveDestroys.Argument.hn", &cited);
    copy(
        "ImportOnly.hn",
        "module ImportOnly\nimport LoveDestroys.WithProposal\n",
    );
    for entry in ["LoveDestroys.Argument.hn", "ImportOnly.hn"] {
        let report = check(directory.join(entry).to_str().unwrap());
        assert_eq!(outcomes(&report), [LEAP; 2], "{entry}");
    }
}

/// The passage outside Orpheus, which the packet does not have (E5-05).
#[test]
fn the_unseen_passage_replays_with_its_leaps() {
    let dir = "fixtures/translations/encheiridion";
    let (program, passage) = (format!("{dir}/program.hn"), format!("{dir}/passage.txt"));
    let text = read(&program);
    assert!(
        read(&format!("{dir}/raw_response.txt"))
            .contains(&format!("## program.hn\n\n```hn\n{text}```\n"))
    );
    assert!(!read(&format!("{dir}/packet.md")).contains("Men are disturbed"));

    // The vocabulary warnings go to stderr, so this does not use `run`.
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["compile", &program, "--hermeneutic", "orpheus"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let report = String::from_utf8(output.stdout).unwrap();
    assert_eq!(report, read(&format!("{dir}/report.json")));
    let report = parse(&report);
    let relationships = report["relationships"].as_array().unwrap();
    assert_eq!(relationships.len(), 4);
    assert!(relationships.iter().all(|found| found["kind"] == LEAP));
    let warnings = report["diagnostics"].as_array().unwrap();
    assert_eq!(warnings.len(), 5);
    assert!(warnings.iter().all(|warning| warning["code"] == "W001"));

    let result = parse(&run(&[
        "check-translation",
        &program,
        "--passage",
        &passage,
    ]));
    assert_eq!(result["status"], "passed");
}
