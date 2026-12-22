//! Names, identity and substitution in the ship controls, beside those of the Ethics (E10-03).

use std::process::Command;

use serde_json::{Value, json};

const PASSAGE: &str = include_str!("../fixtures/ship/passage.txt");
const README: &str = include_str!("../fixtures/ship/README.md");
const CONTROLS: &str = "ship/Stories.Ship.Identity";
const SUBSTITUTION: &str = "ship/WithSubstitution";
const LEAP: &str = "hermeneutical_leap";
/// Each control, with its outcome when nothing is enabled and with substitution selected.
const OUTCOMES: [(&str, [&str; 2]); 10] = [
    ("SharedNameEqual", [LEAP; 2]),
    ("SharedNameDistinct", [LEAP; 2]),
    ("SharedNamePlanks", [LEAP; 2]),
    ("OneNameEqual", [LEAP; 2]),
    ("OneNamePlanks", [LEAP; 2]),
    ("TwoVariablesEqual", [LEAP; 2]),
    ("TwoVariablesDistinct", [LEAP; 2]),
    ("GivenEqualPlanks", [LEAP, "verified"]),
    ("GivenDistinct", ["verified"; 2]),
    ("ImportedDistinct", ["indeterminate"; 2]),
];

fn check(entry: &str) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", &format!("fixtures/{entry}.hn"), "-I", "library"])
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

/// A formula without the modules of its predicate, such as `not Equal(x, y)`.
fn text(formula: &Value) -> String {
    let args: Vec<_> = array(&formula["args"])
        .iter()
        .map(|a| a.as_str().unwrap())
        .collect();
    let not = if formula["negative"] == true {
        "not "
    } else {
        ""
    };
    format!("{not}{}({})", local(&formula["predicate"]), args.join(", "))
}

/// What each fact of a claim says, and how it was reached.
fn facts(claim: &Value) -> Vec<(String, &str)> {
    array(&claim["facts"])
        .iter()
        .map(|f| (text(&f["result"]), f["via"].as_str().unwrap()))
        .collect()
}

#[test]
fn every_control_has_its_documented_outcome() {
    let reports = [CONTROLS, SUBSTITUTION].map(check);
    assert_eq!(reports[0]["enabled_assumptions"], json!([]));
    assert_eq!(
        reports[1]["enabled_assumptions"],
        json!(["WithSubstitution.EqualShipsSharePlanks"])
    );
    for (at, report) in reports.iter().enumerate() {
        let found: Vec<_> = array(&report["claims"])
            .iter()
            .map(|c| (local(&c["claim"]), c["outcome"].as_str().unwrap()))
            .collect();
        assert_eq!(found, OUTCOMES.map(|(name, outcomes)| (name, outcomes[at])));
    }
    for (name, [before, after]) in OUTCOMES {
        let row = format!("| `{name}` | {before} | {after} |").replace(LEAP, "leap");
        assert!(README.contains(&row), "the README has no row {row}");
    }
}

#[test]
fn a_leap_leaves_only_its_hypotheses_and_no_diagnostic() {
    let report = check(CONTROLS);
    for (name, _) in OUTCOMES.iter().filter(|(_, [before, _])| *before == LEAP) {
        let claim = claim(&report, name);
        assert!(facts(claim).iter().all(|(_, via)| *via == "hypothesis"));
        assert_eq!(claim["diagnostics"], json!([]), "{name}");
    }
}

#[test]
fn a_supplied_equality_transfers_a_fact_only_by_a_selected_principle() {
    let (without, with) = (check(CONTROLS), check(SUBSTITUTION));
    let given = [
        ("Equal(x, y)".to_owned(), "hypothesis"),
        ("planked_with(x, planks)".to_owned(), "hypothesis"),
    ];
    assert_eq!(facts(claim(&without, "GivenEqualPlanks")), given);

    let transfer = claim(&with, "GivenEqualPlanks");
    assert_eq!(facts(transfer)[..2], given);
    assert_eq!(transfer["warrants"], json!([2]));
    let warrant = &transfer["facts"][2];
    assert_eq!(text(&warrant["result"]), "planked_with(y, planks)");
    assert_eq!(warrant["inputs"], json!([[0], [1]]));
    assert_eq!(
        warrant["rests_on"]["assumptions"],
        json!(["WithSubstitution.EqualShipsSharePlanks"])
    );
}

#[test]
fn an_explicit_distinction_unfolds_and_an_imported_one_supplies_nothing() {
    let report = check(CONTROLS);
    let given = claim(&report, "GivenDistinct");
    assert_eq!(
        facts(given),
        [
            ("Distinct(x, y)".to_owned(), "hypothesis"),
            ("not Equal(x, y)".to_owned(), "definition")
        ]
    );
    let warrant = &given["facts"][1];
    assert_eq!(given["warrants"], json!([1]));
    assert_eq!(warrant["declaration"], "Std.Identity.Distinct");
    assert_eq!(warrant["inputs"], json!([[0]]));
    assert_eq!(warrant["rests_on"]["assumptions"], json!([]));

    let imported = claim(&report, "ImportedDistinct");
    assert_eq!(
        facts(imported),
        [("shares_name(x, y)".to_owned(), "hypothesis")]
    );
    let [diagnostic] = array(&imported["diagnostics"]) else {
        panic!("one diagnostic is expected");
    };
    assert_eq!(diagnostic["code"], "missing_premise");
}

#[test]
fn every_control_quotes_the_passage_or_is_marked_as_hypothetical() {
    let report = check(CONTROLS);
    let modules = array(&report["library"]["modules"]);
    let controls = modules
        .iter()
        .find(|m| m["name"] == "Stories.Ship.Identity")
        .unwrap();
    let declarations = array(&controls["declarations"]);
    assert_eq!(declarations.len(), OUTCOMES.len());
    for declaration in declarations {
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

#[test]
fn the_ethics_controls_still_give_leaps() {
    let report = check("ethics/SharedAttribute");
    for name in ["Same", "Exchanged"] {
        assert_eq!(claim(&report, name)["outcome"], LEAP, "{name}");
    }
}
