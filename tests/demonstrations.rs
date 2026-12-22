//! Several demonstrations of one proposition, each with its own result (E9-02).
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

const LAMP: &str = include_str!("../fixtures/demonstrations/Lamp.hn");
const PASSAGE: &str = include_str!("../fixtures/demonstrations/passage.txt");

fn check(path: &Path, code: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .arg("check")
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn lamp() -> Value {
    check(Path::new("fixtures/demonstrations/Lamp.hn"), 0)
}

/// The example with one piece of its text replaced.
fn edited(name: &str, from: &str, to: &str, code: i32) -> Value {
    assert_eq!(LAMP.matches(from).count(), 1, "{from}");
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, LAMP.replace(from, to)).unwrap();
    check(&path, code)
}

fn claim<'a>(report: &'a Value, name: &str) -> &'a Value {
    let name = format!("Lamp.{name}");
    let claims = report["claims"].as_array().unwrap();
    claims.iter().find(|c| c["claim"] == name).unwrap()
}

fn declaration<'a>(report: &'a Value, name: &str) -> &'a Value {
    let name = format!("Lamp.{name}");
    let declarations = &report["library"]["modules"][0]["declarations"];
    let declarations = declarations.as_array().unwrap();
    declarations.iter().find(|d| d["name"] == name).unwrap()
}

/// A claim's facts and diagnostics without line numbers, which move when the file is edited.
fn content(claim: &Value) -> Value {
    let mut claim = claim.clone();
    for fact in claim["facts"].as_array_mut().unwrap() {
        fact["line"].take();
    }
    for diagnostic in claim["diagnostics"].as_array_mut().unwrap() {
        diagnostic["span"].take();
    }
    claim
}

#[test]
fn a_proposition_leads_to_its_demonstrations_and_their_text() {
    let report = lamp();
    assert_eq!(
        report["propositions"],
        json!([
            {"proposition": "Lamp.P1", "demonstrations": ["Lamp.P1_dem1", "Lamp.P1_dem2"]},
            {"proposition": "Lamp.P2", "demonstrations": ["Lamp.P2_dem1", "Lamp.P2_dem2"]},
            {
                "proposition": "Lamp.P2_C",
                "demonstrations": ["Lamp.P2_C_by_dem1", "Lamp.P2_C_by_dem2"]
            },
            {"proposition": "Lamp.P3", "demonstrations": ["Lamp.P3_dem"]},
            {"proposition": "Lamp.P4", "demonstrations": ["Lamp.P4_dem"]},
            {"proposition": "Lamp.P5", "demonstrations": []},
        ])
    );
    let second = declaration(&report, "P2_dem2");
    assert_eq!(second["demonstrates"], "Lamp.P2");
    assert_eq!(second["cited_grounds"], json!(["Lamp.P1", "Lamp.A4"]));
    assert!(second["note"].is_string());

    let declarations = &report["library"]["modules"][0]["declarations"];
    let mut quoted = 0;
    for source in declarations
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|d| d["source"].as_str())
    {
        let (locator, words) = source.split_once(" — ").unwrap();
        let line = PASSAGE
            .lines()
            .find_map(|line| line.strip_prefix(&format!("[{locator}] ")));
        assert!(line.unwrap().contains(words), "{source}");
        quoted += 1;
    }
    assert_eq!(quoted, 17);
}

#[test]
fn incomplete_demonstrations_do_not_complete_each_other() {
    let report = lamp();
    let (first, second) = (claim(&report, "P1_dem1"), claim(&report, "P1_dem2"));
    assert_eq!(first["target"], second["target"]);
    assert_eq!(first["outcome"], "hermeneutical_leap");
    assert_eq!(first["facts"][1]["result"]["predicate"], "Lamp.Hot");
    assert_eq!(first["diagnostics"], json!([]));
    // The heat that the first one reaches is no support for the second.
    assert_eq!(second["outcome"], "indeterminate");
    assert_eq!(second["facts"].as_array().unwrap().len(), 1);
    assert_eq!(second["diagnostics"][0]["code"], "missing_premise");

    let step = "  apply A2 from Hot(x)";
    let completed = edited(
        "second-completed.hn",
        step,
        &format!("  apply A1 from Burns(x)\n{step}"),
        0,
    );
    assert_eq!(claim(&completed, "P1_dem2")["outcome"], "verified");
    assert_eq!(content(claim(&completed, "P1_dem1")), content(first));
    // P2_dem2 applies the other demonstration, so it gains nothing.
    assert_eq!(claim(&completed, "P2_dem2")["outcome"], "conditional");

    let step = "  apply A1 from Burns(x)";
    let completed = edited(
        "first-completed.hn",
        step,
        &format!("{step}\n  apply A2 from Hot(x)"),
        0,
    );
    assert_eq!(claim(&completed, "P1_dem1")["outcome"], "verified");
    assert_eq!(content(claim(&completed, "P1_dem2")), content(second));
    assert_eq!(claim(&completed, "P2_dem2")["outcome"], "verified");
}

#[test]
fn a_later_claim_names_the_demonstration_it_relies_on() {
    let report = lamp();
    for (demonstration, application, outcome) in [
        ("P2_dem1", "P2_C_by_dem1", "verified"),
        ("P2_dem2", "P2_C_by_dem2", "conditional"),
    ] {
        assert_eq!(claim(&report, demonstration)["outcome"], outcome);
        let later = claim(&report, application);
        assert_eq!(later["outcome"], outcome);
        let facts = later["facts"].as_array().unwrap();
        let used = facts.iter().find(|f| f["via"] == "claim").unwrap();
        assert_eq!(used["declaration"], format!("Lamp.{demonstration}"));
        assert_eq!(used["verified"], outcome == "verified");
    }
}

#[test]
fn an_application_needs_the_premises_of_that_demonstration() {
    // P2_dem1 also assumes a flame. That P2_dem2 does without one is no help.
    let report = edited(
        "no-flame.hn",
        "  apply P2_dem2 from Burns(x)",
        "  apply P2_dem1 from Burns(x)",
        0,
    );
    let later = claim(&report, "P2_C_by_dem2");
    assert_eq!(later["outcome"], "indeterminate");
    assert_eq!(later["diagnostics"][0]["code"], "premise_mismatch");

    // A proposition has no premises of its own, so it cannot be applied.
    let report = edited(
        "proposition-applied.hn",
        "  apply P2_dem2 from Burns(x)",
        "  apply P2 from Burns(x)",
        1,
    );
    assert_eq!(report["diagnostics"][0]["code"], "unsupported_inference");
}

#[test]
fn what_cannot_be_expressed_keeps_its_source_and_its_own_reason() {
    let report = lamp();
    let method = claim(&report, "P3_dem");
    assert_eq!(method["outcome"], "indeterminate");
    assert_eq!(method["diagnostics"][0]["code"], "unsupported_inference");
    assert_eq!(method["target"]["predicate"], "Lamp.UsedUp");

    let image = claim(&report, "P4_dem");
    assert_eq!(image["outcome"], "indeterminate");
    assert_eq!(image["diagnostics"][0]["code"], "opaque_translation");
    assert_eq!(image["target"], Value::Null);
    assert_eq!(image["facts"], json!([]));
    assert_eq!(image["warrants"], json!([]));

    for name in ["P3_dem", "P4_dem", "P4"] {
        assert!(declaration(&report, name)["source"].is_string(), "{name}");
    }
}
