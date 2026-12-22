//! One narration under three readings, and two grounds that no reading can express (E7-02).

use std::path::{Path, PathBuf};

use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::modules::Library;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::{Value, json};

const PASSAGE: &str = include_str!("../fixtures/three-readings/passage.txt");
const PROGRAM: &str = include_str!("../fixtures/three-readings/program.hn");
const DEMO: &str = include_str!("../docs/demo/E7.md");

/// Each reading's module, with its golden report.
const READINGS: [(&str, &str); 3] = [
    (
        "Readings.Cause.hn",
        include_str!("../fixtures/three-readings/expected.cause.report.json"),
    ),
    (
        "Readings.Motive.hn",
        include_str!("../fixtures/three-readings/expected.motive.report.json"),
    ),
    (
        "Readings.Symbol.hn",
        include_str!("../fixtures/three-readings/expected.symbol.report.json"),
    ),
];

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/three-readings")
        .join(name)
}

fn library(name: &str) -> Library {
    Library::load(&fixture(name), None).unwrap_or_else(|e| panic!("{name}: {}", e[0].message))
}

fn golden_reports() -> [Value; 3] {
    READINGS.map(|(_, golden)| serde_json::from_str(golden).unwrap())
}

/// The names of the rules that license the move from `from`, or `leap`.
fn grounds(report: &Value, from: &str) -> String {
    let rules: Vec<_> = report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["from"] == from)
        .map(|r| {
            r["rule"]
                .as_str()
                .map_or("leap".to_owned(), |rule| format!("`{rule}`"))
        })
        .collect();
    rules.join(", ")
}

#[test]
fn one_parsed_program_gives_all_three_reports() {
    let program = parse(PROGRAM).unwrap();
    for (name, golden) in READINGS {
        let reading = library(name).reading().unwrap();
        let result = compile(&program, &reading, &AdjacentForward);
        assert_eq!(to_json(&to_report(&result, &reading)), golden, "{name}");
    }
}

#[test]
fn only_the_reading_and_its_relationships_differ() {
    let [cause, motive, symbol] = golden_reports();
    for other in [motive, symbol] {
        for key in ["status", "scope", "atoms", "unassessed", "diagnostics"] {
            assert_eq!(cause[key], other[key], "{key}");
        }
    }
}

#[test]
fn the_narration_quotes_the_whole_passage_in_order() {
    let [cause, ..] = golden_reports();
    let quotations: Vec<_> = cause["atoms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|atom| atom["source"].as_str().unwrap())
        .collect();
    assert_eq!(quotations.join(" "), PASSAGE.trim_end());
}

#[test]
fn the_demo_records_the_grounds_of_every_move() {
    let reports = golden_reports();
    for n in 1..=5 {
        let from = format!("A{n}");
        let cells = reports.each_ref().map(|report| grounds(report, &from));
        let row = format!("| {from} → A{} | {} |", n + 1, cells.join(" | "));
        assert!(DEMO.contains(&row), "the demo has no row {row}");
    }
}

#[test]
fn a_joint_ground_holds_as_a_claim_but_not_as_a_reading() {
    let library = library("Limits.JointPremises.hn");
    assert_eq!(library.reading().unwrap_err().code, "unsupported_rule");

    let report = serde_json::to_value(library.check()).unwrap();
    let outcomes: Vec<_> = report["claims"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| &claim["outcome"])
        .collect();
    assert_eq!(json!(outcomes), json!(["verified", "hermeneutical_leap"]));
}

#[test]
fn a_rule_cannot_bring_in_a_new_participant() {
    let error = Library::load(&fixture("Limits.NewParticipant.hn"), None).unwrap_err();
    assert_eq!(error[0].code, "unbound_premise_variable");
}
