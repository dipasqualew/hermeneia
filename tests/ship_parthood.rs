//! Inverse and transitive uses of parthood in the ship controls (E10-04).

use std::process::Command;

use serde_json::{Value, json};

const PASSAGE: &str = include_str!("../fixtures/ship/passage.txt");
const README: &str = include_str!("../fixtures/ship/README.md");
const LEAP: &str = "hermeneutical_leap";
const OPEN: &str = "indeterminate";
const YES: &str = "verified";
const FORWARD: &str = "PartOfToHasPart";
const BACK: &str = "HasPartToPartOf";
const CHAIN: &str = "PartOfTransitive";
/// Each entry with what it enables.
const ENTRIES: [(&str, &[&str]); 6] = [
    ("PartsImportsOnly", &[]),
    ("WithHasPart", &[FORWARD]),
    ("WithPartOf", &[BACK]),
    ("WithTransitivity", &[CHAIN]),
    ("WithTransitivityAndHasPart", &[FORWARD, CHAIN]),
    ("WithAllParthood", &[FORWARD, BACK, CHAIN]),
];
/// Each control with its outcome under each entry.
const OUTCOMES: [(&str, [&str; 6]); 12] = [
    ("PartToWhole", [LEAP, YES, LEAP, LEAP, YES, YES]),
    ("WholeToPart", [LEAP, LEAP, YES, LEAP, LEAP, YES]),
    ("PlankOfShip", [LEAP, LEAP, LEAP, YES, YES, YES]),
    ("ShipHasPlank", [OPEN, OPEN, OPEN, LEAP, YES, YES]),
    ("Symmetry", [LEAP; 6]),
    ("SymmetryByReturn", [OPEN, LEAP, OPEN, OPEN, LEAP, LEAP]),
    ("SameOrder", [LEAP; 6]),
    ("PremisesExchanged", [LEAP; 6]),
    ("MiddleMismatch", [LEAP; 6]),
    ("NarratedChain", [LEAP; 6]),
    ("HasPartChain", [LEAP; 6]),
    ("HasPartChainConverted", [OPEN, OPEN, OPEN, OPEN, OPEN, YES]),
];

fn check(entry: &str) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", &format!("fixtures/ship/{entry}.hn")])
        .args(["-I", "library"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{entry}");
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "", "{entry}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn local(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

fn claim<'a>(report: &'a Value, name: &str) -> &'a Value {
    let claims = array(&report["claims"]);
    claims.iter().find(|c| local(&c["claim"]) == name).unwrap()
}

/// A formula without the modules of its predicate, such as `PartOf(p, h)`.
fn text(formula: &Value) -> String {
    assert_eq!(formula["negative"], false);
    let args: Vec<_> = array(&formula["args"])
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    format!("{}({})", local(&formula["predicate"]), args.join(", "))
}

/// Every successful application in a claim: the principle, its bindings, its ordered inputs as
/// formulas, and the result.
fn applications(claim: &Value) -> Vec<(&str, Value, Vec<String>, String)> {
    let facts = array(&claim["facts"]);
    let applied = facts.iter().filter(|f| f["via"] != "hypothesis");
    applied
        .map(|fact| {
            let inputs = array(&fact["inputs"]).iter().map(|group| {
                let id = usize::try_from(group[0].as_u64().unwrap()).unwrap();
                text(&facts[id]["result"])
            });
            (
                local(&fact["declaration"]),
                fact["bindings"].clone(),
                inputs.collect(),
                text(&fact["result"]),
            )
        })
        .collect()
}

/// The principles behind the only warrant of a claim.
fn rests_on(claim: &Value) -> Vec<&str> {
    let [warrant] = array(&claim["warrants"]) else {
        panic!("one warrant is expected");
    };
    let fact = &claim["facts"][usize::try_from(warrant.as_u64().unwrap()).unwrap()];
    assert_eq!(fact["verified"], true);
    assert_eq!(fact["rests_on"]["unresolved"], json!([]));
    let names = array(&fact["rests_on"]["assumptions"]);
    names.iter().map(local).collect()
}

fn forward(part: &str, whole: &str) -> (&'static str, Value, Vec<String>, String) {
    (
        FORWARD,
        json!({"part": part, "whole": whole}),
        vec![format!("PartOf({part}, {whole})")],
        format!("HasPart({whole}, {part})"),
    )
}

fn back(whole: &str, part: &str) -> (&'static str, Value, Vec<String>, String) {
    (
        BACK,
        json!({"part": part, "whole": whole}),
        vec![format!("HasPart({whole}, {part})")],
        format!("PartOf({part}, {whole})"),
    )
}

fn chain() -> (&'static str, Value, Vec<String>, String) {
    (
        CHAIN,
        json!({"part": "p", "middle": "h", "whole": "s"}),
        vec!["PartOf(p, h)".to_owned(), "PartOf(h, s)".to_owned()],
        "PartOf(p, s)".to_owned(),
    )
}

#[test]
fn every_control_has_its_documented_outcome_under_every_selection() {
    for (at, (entry, enabled)) in ENTRIES.iter().enumerate() {
        let report = check(entry);
        let selected = array(&report["enabled_assumptions"]);
        assert_eq!(selected.iter().map(local).collect::<Vec<_>>(), *enabled);
        let found: Vec<_> = array(&report["claims"])
            .iter()
            .map(|c| (local(&c["claim"]), c["outcome"].as_str().unwrap()))
            .collect();
        let expected = OUTCOMES.map(|(name, outcomes)| (name, outcomes[at]));
        assert_eq!(found, expected, "{entry}");
    }
    for (name, outcomes) in OUTCOMES {
        let row = if outcomes == [LEAP; 6] {
            format!("| `{name}` | ")
        } else {
            format!("| `{name}` | {} |", outcomes.join(" | ")).replace(LEAP, "leap")
        };
        assert!(README.contains(&row), "the README has no row {row}");
    }
}

#[test]
fn every_successful_application_binds_the_right_roles_in_order() {
    let report = check("WithAllParthood");
    let expected = [
        ("PartToWhole", vec![forward("p", "h")]),
        ("WholeToPart", vec![back("h", "p")]),
        ("PlankOfShip", vec![chain()]),
        ("ShipHasPlank", vec![chain(), forward("p", "s")]),
        ("Symmetry", vec![forward("p", "h")]),
        ("SymmetryByReturn", vec![forward("p", "h"), back("h", "p")]),
        ("SameOrder", vec![forward("p", "h")]),
        ("PremisesExchanged", vec![]),
        ("MiddleMismatch", vec![]),
        ("NarratedChain", vec![]),
        ("HasPartChain", vec![]),
        (
            "HasPartChainConverted",
            vec![back("s", "h"), back("h", "p"), chain(), forward("p", "s")],
        ),
    ];
    assert_eq!(expected.len(), OUTCOMES.len());
    for (name, applied) in expected {
        assert_eq!(applications(claim(&report, name)), applied, "{name}");
    }
}

#[test]
fn a_path_records_every_principle_it_uses() {
    let both = check("WithTransitivityAndHasPart");
    assert_eq!(rests_on(claim(&both, "PartToWhole")), [FORWARD]);
    assert_eq!(rests_on(claim(&both, "PlankOfShip")), [CHAIN]);
    assert_eq!(rests_on(claim(&both, "ShipHasPlank")), [FORWARD, CHAIN]);
    let all = check("WithAllParthood");
    assert_eq!(
        rests_on(claim(&all, "HasPartChainConverted")),
        [BACK, FORWARD, CHAIN]
    );
}

#[test]
fn removing_either_principle_breaks_the_two_step_path() {
    // Without the conversion, the first step still holds and the second has its input.
    let report = check("WithTransitivity");
    let path = claim(&report, "ShipHasPlank");
    assert_eq!(applications(path), [chain()]);
    assert_eq!(path["warrants"], json!([]));
    assert_eq!(path["diagnostics"], json!([]));

    // Without transitivity, the second step has lost its input and names it.
    let report = check("WithHasPart");
    let path = claim(&report, "ShipHasPlank");
    assert_eq!(applications(path), []);
    assert_eq!(path["warrants"], json!([]));
    let [diagnostic] = array(&path["diagnostics"]) else {
        panic!("one diagnostic is expected");
    };
    assert_eq!(diagnostic["code"], "missing_premise");
    let message = diagnostic["message"].as_str().unwrap();
    assert!(message.contains("PartOf(p, s)"), "{message}");
}

#[test]
fn only_an_incomplete_assessment_has_a_diagnostic() {
    for (entry, _) in ENTRIES {
        let report = check(entry);
        for claim in array(&report["claims"]) {
            let diagnostics = array(&claim["diagnostics"]);
            assert_eq!(diagnostics.is_empty(), claim["outcome"] != OPEN, "{entry}");
            assert!(diagnostics.iter().all(|d| d["code"] == "missing_premise"));
        }
    }
}

#[test]
fn every_control_quotes_the_passage_or_is_marked_as_hypothetical() {
    let report = check("PartsImportsOnly");
    let modules = array(&report["library"]["modules"]);
    let controls = modules
        .iter()
        .find(|m| m["name"] == "Stories.Ship.Parts")
        .unwrap();
    let declarations = array(&controls["declarations"]);
    for (name, _) in OUTCOMES {
        let declaration = declarations
            .iter()
            .find(|d| local(&d["name"]) == name)
            .unwrap();
        let note = declaration["note"].as_str().unwrap();
        let hypothetical = note.starts_with("Hypothetical test.");
        match declaration["source"].as_str() {
            Some(source) => {
                let (locator, words) = source.split_once(" — ").unwrap();
                assert!(PASSAGE.contains(&format!("[{locator}] {words}")));
                assert!(!hypothetical, "{source}");
            }
            None => assert!(hypothetical, "{note}"),
        }
    }
}
