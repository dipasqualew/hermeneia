//! An inference marker is kept as evidence and never changes a classification (E2-01).

use hermeneia::cli::{EXIT_OK, run};
use serde_json::{Value, json};

const REFERENCE: &str = include_str!("../fixtures/backward-glance/expected.report.json");
const MARKED: &str = include_str!("../fixtures/inference-marker/expected.report.json");

#[test]
fn the_marked_program_prints_the_expected_report() {
    let program = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/inference-marker/program.hn"
    );
    let args = ["compile", program, "--hermeneutic", "orpheus"].map(ToOwned::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run(&args, &mut out, &mut err), EXIT_OK);
    assert_eq!(String::from_utf8(out).unwrap(), MARKED);
    assert_eq!(String::from_utf8(err).unwrap(), "");
}

#[test]
fn the_marker_is_evidence_and_not_a_warrant() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let marked: Value = serde_json::from_str(MARKED).unwrap();
    assert_eq!(marked["atoms"][2]["markers"], json!(["Therefore"]));
    assert_eq!(marked["relationships"], reference["relationships"]);
    assert_eq!(
        marked["relationships"][1]["kind"],
        json!("hermeneutical_leap")
    );
}
