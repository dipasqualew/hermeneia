//! Checks that the checked-in fixtures are well formed (E1-02).

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/backward-glance")
        .join(name)
}

fn report(name: &str) -> Value {
    let text = fs::read_to_string(fixture(name)).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} is not valid JSON: {e}"))
}

fn relationship<'a>(report: &'a Value, from: &str, to: &str) -> &'a Value {
    report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["from"] == from && r["to"] == to)
        .unwrap_or_else(|| panic!("no relationship {from} -> {to}"))
}

const REFERENCE: &str = "expected.report.json";
const CONTROL: &str = "expected.no-return-rule.report.json";

#[test]
fn text_fixtures_exist() {
    for name in ["passage.txt", "program.hn", "README.md"] {
        assert!(fixture(name).is_file(), "missing fixture {name}");
    }
}

#[test]
fn passage_keeps_therefore() {
    let passage = fs::read_to_string(fixture("passage.txt")).unwrap();
    assert!(passage.contains("Therefore love always destroys what it loves."));
}

#[test]
fn reports_parse_and_share_atoms() {
    let (reference, control) = (report(REFERENCE), report(CONTROL));
    assert_eq!(reference["atoms"].as_array().unwrap().len(), 3);
    assert_eq!(reference["atoms"], control["atoms"]);
}

#[test]
fn a2_to_a3_is_a_leap_in_both_reports() {
    for name in [REFERENCE, CONTROL] {
        let r = report(name);
        let leap = relationship(&r, "A2", "A3");
        assert_eq!(leap["kind"], "hermeneutical_leap", "{name}");
        assert!(leap["rule"].is_null(), "{name}");
        let reason = leap["reason"].as_str().unwrap();
        assert!(reason.contains("orpheus v1"), "{name}: {reason}");
    }
}

#[test]
fn a1_to_a2_is_licensed_only_with_the_rule() {
    let (reference, control) = (report(REFERENCE), report(CONTROL));
    let licensed = relationship(&reference, "A1", "A2");
    assert_eq!(licensed["kind"], "narrative_consequence");
    assert_eq!(licensed["rule"], "return_condition");
    assert_eq!(licensed["bindings"]["x"], "Orpheus");
    assert_eq!(licensed["bindings"]["y"], "Eurydice");
    assert_eq!(licensed["supporting_atoms"], serde_json::json!(["A1"]));

    let unlicensed = relationship(&control, "A1", "A2");
    assert_eq!(unlicensed["kind"], "hermeneutical_leap");
    assert!(unlicensed["rule"].is_null());
}

#[test]
fn a1_to_a3_is_unassessed_not_a_leap() {
    for name in [REFERENCE, CONTROL] {
        let r = report(name);
        assert_eq!(r["scope"], "adjacent_forward");
        assert_eq!(
            r["unassessed"],
            serde_json::json!([{ "from": "A1", "to": "A3" }])
        );
        let rels = r["relationships"].as_array().unwrap();
        assert!(!rels.iter().any(|x| x["from"] == "A1" && x["to"] == "A3"));
    }
}
