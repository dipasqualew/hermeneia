//! Ethics I, P1–P6 and the corollary to P6, under several selections (E9-03).
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::Command};

const CITATIONS: &str = include_str!("../fixtures/ethics/source/citations.json");
const BRIDGES: &str = "Readings.SubstanceBridges";

fn check(entry: &str) -> Value {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hermeneia"))
            .arg("check")
            .arg(format!("fixtures/ethics/{entry}.hn"))
            .args(["-I", "library"])
            .output()
            .unwrap()
    };
    let output = run();
    assert_eq!(output.status.code(), Some(0), "{entry}");
    assert_eq!(output.stdout, run().stdout);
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

/// The assumptions and claims applied in a claim, and whether each result is verified.
fn applied<'a>(report: &'a Value, name: &str) -> Vec<(&'a str, bool)> {
    array(&claim(report, name)["facts"])
        .iter()
        .filter(|f| f["via"] == "assumption" || f["via"] == "claim")
        .map(|f| (local(&f["declaration"]), f["verified"].as_bool().unwrap()))
        .collect()
}

fn codes<'a>(report: &'a Value, name: &str) -> Vec<&'a str> {
    array(&claim(report, name)["diagnostics"])
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect()
}

fn work(report: &Value) -> Vec<&Value> {
    array(&report["library"]["modules"])
        .iter()
        .filter(|m| m["name"].as_str().unwrap().starts_with("Ethics.I."))
        .collect()
}

#[test]
fn the_selection_decides_which_demonstrations_have_support() {
    let expected = [
        // Claim, AxiomsOnly, WithoutProduction, WithBridges.
        ("P1", "hermeneutical_leap", "verified", "verified"),
        ("P2_dem", "indeterminate", "verified", "verified"),
        ("P3_dem", "hermeneutical_leap", "verified", "verified"),
        ("P4_dem", "indeterminate", "indeterminate", "indeterminate"),
        ("P5_dem", "indeterminate", "conditional", "conditional"),
        (
            "P5_dem_by_modes",
            "indeterminate",
            "conditional",
            "conditional",
        ),
        (
            "P6_dem",
            "hermeneutical_leap",
            "hermeneutical_leap",
            "conditional",
        ),
        (
            "P6_C_dem1",
            "indeterminate",
            "indeterminate",
            "indeterminate",
        ),
        (
            "P6_C_dem2",
            "indeterminate",
            "hermeneutical_leap",
            "verified",
        ),
    ];
    let reports = ["AxiomsOnly", "WithoutProduction", "WithBridges"].map(check);
    for report in &reports {
        assert_eq!(array(&report["claims"]).len(), expected.len());
        assert_eq!(work(report), work(&reports[0]));
    }
    for (name, axioms, without, with) in expected {
        let outcomes = [0, 1, 2].map(|i| &claim(&reports[i], name)["outcome"]);
        assert_eq!(outcomes, [axioms, without, with], "{name}");
    }
}

#[test]
fn p1_has_the_same_result_beside_the_new_modules() {
    for (old, new) in [
        ("Ethics.I.Propositions", "AxiomsOnly"),
        ("WithPriority", "WithBridges"),
    ] {
        assert_eq!(claim(&check(old), "P1"), claim(&check(new), "P1"));
    }
}

#[test]
fn printed_grounds_match_the_source_record() {
    let report = check("WithBridges");
    let declarations: Vec<&Value> = work(&report)
        .into_iter()
        .flat_map(|m| array(&m["declarations"]))
        .collect();
    let locator = |d: &Value| {
        let source = d["source"].as_str().unwrap();
        source.split_once(" — ").unwrap().0.to_owned()
    };
    let locators: BTreeMap<&str, String> = declarations
        .iter()
        .filter(|d| d["source"].is_string())
        .map(|d| (d["name"].as_str().unwrap(), locator(d)))
        .collect();

    let record: Value = serde_json::from_str(CITATIONS).unwrap();
    let mut seen = Vec::new();
    for d in declarations {
        let name = local(&d["name"]);
        // P1 is one claim for both the statement and its demonstration.
        let at = match name {
            "P1" => "I P1 dem".to_owned(),
            _ if d["demonstrates"].is_string() => locator(d),
            _ => continue,
        };
        let entry = array(&record["passages"])
            .iter()
            .find(|p| p["locator"] == at)
            .unwrap();
        let mut printed: Vec<&str> = Vec::new();
        for to in array(&entry["citations"])
            .iter()
            .flat_map(|c| array(&c["to"]))
        {
            let to = to.as_str().unwrap();
            if !printed.contains(&to) {
                printed.push(to);
            }
        }
        let cited: Vec<&str> = array(&d["cited_grounds"])
            .iter()
            .map(|c| locators[c.as_str().unwrap()].as_str())
            .collect();
        assert_eq!(cited, printed, "{name}");
        if name != "P1" {
            assert_eq!(entry["of"], locators[d["demonstrates"].as_str().unwrap()]);
            assert!(d["note"].is_string(), "{name}");
        }
        seen.push(at);
    }
    seen.dedup();
    assert_eq!(
        seen,
        [
            "I P1 dem",
            "I P2 dem",
            "I P3 dem",
            "I P4 dem",
            "I P5 dem",
            "I P6 dem",
            "I P6 C dem 1",
            "I P6 C dem 2"
        ]
    );
}

#[test]
fn a_chain_through_earlier_results_can_be_followed_under_both_selections() {
    let (without, with) = (check("AxiomsOnly"), check("WithBridges"));
    let chain = [("P5_dem", false), ("P2_dem", false), ("P3_dem", false)];
    assert_eq!(applied(&without, "P6_dem"), chain);
    assert_eq!(
        applied(&with, "P6_dem"),
        [&chain[..], &[("NoCauseNoProduction", false)]].concat()
    );
    for report in [&without, &with] {
        let facts = array(&claim(report, "P6_dem")["facts"]);
        // Each application has the one before it among its inputs.
        assert_eq!(facts[3]["inputs"], json!([[0], [1], [2]]));
        assert_eq!(facts[4]["inputs"], json!([[0], [1], [2], [3]]));
        assert_eq!(facts[5]["inputs"], json!([[4]]));
        assert_eq!(facts[5]["bindings"], json!({"x": "s", "y": "t"}));
    }
    // P6 is conditional because of P4, through P5. P2 and P3 have support of their own.
    assert_eq!(codes(&with, "P4_dem"), ["unsupported_inference"]);
    assert_eq!(
        applied(&with, "P5_dem"),
        [
            ("SetAside", true),
            ("P4_dem", false),
            ("TotalDifference", false)
        ]
    );
}

#[test]
fn p1_is_applied_across_files_in_one_proposal_and_only_cited_in_the_other() {
    let (without, with) = (check("AxiomsOnly"), check("WithBridges"));
    for (report, verified) in [(&without, false), (&with, true)] {
        assert_eq!(
            applied(report, "P5_dem_by_modes")[..2],
            [("P1", verified); 2]
        );
        assert!(applied(report, "P5_dem").iter().all(|(n, _)| *n != "P1"));
    }
    let substance = work(&with)
        .into_iter()
        .find(|m| m["name"] == "Ethics.I.Substance")
        .unwrap();
    let cited = array(&substance["declarations"])
        .iter()
        .find(|d| local(&d["name"]) == "P5_dem")
        .unwrap();
    assert!(array(&cited["cited_grounds"]).contains(&json!("Ethics.I.Propositions.P1")));
}

#[test]
fn production_needs_a_ground_of_its_own() {
    let (without, with) = (check("WithoutProduction"), check("WithBridges"));
    for name in ["P6_dem", "P6_C_dem2"] {
        let last = |report| {
            let facts = array(&claim(report, name)["facts"]);
            facts.last().unwrap().clone()
        };
        let (stop, end) = (last(&without), last(&with));
        assert_eq!(
            stop["result"]["predicate"], "Ethics.I.Definitions.CauseOf",
            "{name}"
        );
        assert_eq!(codes(&without, name), Vec::<&str>::new());
        assert_eq!(end["declaration"], format!("{BRIDGES}.NoCauseNoProduction"));
        assert_eq!(end["inputs"], json!([[stop["id"]]]));
        assert_eq!(end["result"], claim(&with, name)["target"]);
    }
}

#[test]
fn a_visible_principle_or_a_narrative_rule_is_no_warrant() {
    let (unselected, narrated) = (check("WithoutProduction"), check("NarratedProduction"));
    for report in [&unselected, &narrated] {
        let imported = array(&report["library"]["modules"])
            .iter()
            .any(|m| m["name"] == BRIDGES);
        assert!(imported);
    }
    let modules = array(&narrated["library"]["modules"]);
    let entry = modules.iter().find(|m| m["name"] == "NarratedProduction");
    assert!(
        array(&entry.unwrap()["enable"])
            .iter()
            .any(|e| e["name"] == "NarratedProduction.producing")
    );
    assert_eq!(narrated["claims"], unselected["claims"]);
}

#[test]
fn the_two_arguments_for_the_corollary_stay_apart() {
    let report = check("WithBridges");
    let corollary = array(&report["propositions"])
        .iter()
        .find(|p| local(&p["proposition"]) == "P6_C")
        .unwrap();
    let demonstrations: Vec<&str> = array(&corollary["demonstrations"])
        .iter()
        .map(local)
        .collect();
    assert_eq!(demonstrations, ["P6_C_dem1", "P6_C_dem2"]);

    // The first reaches P6 only by assuming that the external thing is a substance.
    assert_eq!(
        codes(&report, "P6_C_dem1"),
        ["unsupported_inference", "missing_premise"]
    );
    assert_eq!(applied(&report, "P6_C_dem1"), []);
    // The second needs no earlier result, so the gap in P4 does not touch it.
    assert_eq!(
        applied(&report, "P6_C_dem2"),
        [
            ("Independence", true),
            ("A4_backwards", true),
            ("NoCauseNoProduction", true)
        ]
    );
}

#[test]
fn a_shared_attribute_licenses_no_substitution() {
    let (report, with) = (check("SharedAttribute"), check("WithBridges"));
    assert_eq!(report["enabled_assumptions"], with["enabled_assumptions"]);
    for name in ["Same", "Exchanged"] {
        assert_eq!(claim(&report, name)["outcome"], "hermeneutical_leap");
        assert_eq!(applied(&report, name), []);
    }
}
