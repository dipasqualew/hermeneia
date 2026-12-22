//! The ship narrative under two rival readings and a control that enables nothing (E10-02).

use std::fs;
use std::path::Path;
use std::process::Command;

use hermeneia::modules::Library;
use serde_json::{Value, json};

const OBSERVED: &str = include_str!("../fixtures/ship/observed.md");
const VOCABULARY: &str = include_str!("../fixtures/ship/Stories.Ship.hn");
const SERVICE: &str = "fixtures/ship/Readings.Service.hn";
const WORK: &str = "name_goes_with_work";
const ENTRY: &str = "entry_is_kept";

/// Each entry module, with its golden report.
const READINGS: [(&str, &str); 3] = [
    (
        SERVICE,
        include_str!("../fixtures/ship/expected.service.report.json"),
    ),
    (
        "fixtures/ship/Readings.Material.hn",
        include_str!("../fixtures/ship/expected.material.report.json"),
    ),
    (
        "fixtures/ship/ImportsOnly.hn",
        include_str!("../fixtures/ship/expected.imports-only.report.json"),
    ),
];

/// Runs the binary from the root of the repository and returns stdout. No message may be given.
fn run(args: &[&str], disabled: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .args(disabled.iter().flat_map(|rule| ["--disable-rule", rule]))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}");
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "", "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn compile(reading: &str, disabled: &[&str]) -> String {
    let program = "fixtures/ship/program.hn";
    run(&["compile", program, "--hermeneutic", reading], disabled)
}

fn golden_reports() -> [Value; 3] {
    READINGS.map(|(_, golden)| serde_json::from_str(golden).unwrap())
}

fn relationships<'a>(report: &'a Value, from: &str) -> Vec<&'a Value> {
    let all = report["relationships"].as_array().unwrap().iter();
    all.filter(|r| r["from"] == from).collect()
}

/// The outcome of the move from `from`, as `observed.md` writes it.
fn outcome(report: &Value, from: &str) -> String {
    let cells: Vec<_> = relationships(report, from)
        .iter()
        .map(
            |r| match (r["rule"].as_str(), r["kind"].as_str().unwrap()) {
                (Some(rule), _) => format!("`{rule}`"),
                (None, "hermeneutical_leap") => "leap".to_owned(),
                (None, kind) => kind.to_owned(),
            },
        )
        .collect();
    cells.join(", ")
}

#[test]
fn the_binary_reproduces_every_report() {
    for (reading, golden) in READINGS {
        assert_eq!(compile(reading, &[]), golden, "{reading}");
    }
}

#[test]
fn the_evidence_and_scope_are_the_same_in_every_report() {
    let [service, material, control] = golden_reports();
    assert_eq!(service["scope"], "adjacent_forward");
    assert_eq!(service["diagnostics"], json!([]));
    for other in [material, control] {
        for key in ["status", "scope", "atoms", "unassessed", "diagnostics"] {
            assert_eq!(service[key], other[key], "{key}");
        }
    }
}

#[test]
fn only_neighbours_are_related() {
    for report in golden_reports() {
        for relationship in report["relationships"].as_array().unwrap() {
            let number = |key: &str| -> usize {
                let id = relationship[key].as_str().unwrap();
                id.strip_prefix('A').unwrap().parse().unwrap()
            };
            assert_eq!(number("from") + 1, number("to"), "{relationship}");
        }
    }
}

#[test]
fn the_review_records_every_move_that_is_not_a_leap_throughout() {
    let reports = golden_reports();
    let mut leaps = 0;
    for n in 1..=14 {
        let from = format!("A{n}");
        let cells = reports.each_ref().map(|report| outcome(report, &from));
        if cells.iter().all(|cell| cell == "leap") {
            leaps += 1;
            continue;
        }
        let row = format!("| {from} → A{} | {} |", n + 1, cells.join(" | "));
        assert!(OBSERVED.contains(&row), "the review has no row {row}");
    }
    assert!(OBSERVED.contains(&format!("The other {leaps} moves are leaps in all three.")));
}

#[test]
fn the_control_has_every_rule_in_view_and_one_leap_for_each_assessable_move() {
    let [.., control] = golden_reports();
    assert_eq!(
        control["hermeneutic"]["imports"],
        json!(["Stories.Ship", "Readings.Service", "Readings.Material"])
    );
    assert_eq!(control["hermeneutic"]["rules"], json!([]));
    for n in 1..=13 {
        assert_eq!(outcome(&control, &format!("A{n}")), "leap", "A{n}");
    }
    assert_eq!(outcome(&control, "A14"), "indeterminate");
}

#[test]
fn both_explanations_keep_their_own_kind_and_the_same_grounds() {
    let [service, ..] = golden_reports();
    let expected = [
        (WORK, "continuity_of_service"),
        (ENTRY, "continuity_of_record"),
    ];
    let warrants = relationships(&service, "A9");
    assert_eq!(warrants.len(), expected.len());
    for (warrant, (rule, kind)) in warrants.iter().zip(expected) {
        assert_eq!(warrant["rule"], rule);
        assert_eq!(warrant["kind"], kind);
        assert_eq!(
            warrant["bindings"],
            json!({ "x": "Repaired", "y": "Original" })
        );
        assert_eq!(warrant["supporting_atoms"], json!(["A9"]));
    }
}

#[test]
fn removing_an_explanation_leaves_the_other_and_removing_both_leaves_one_leap() {
    let [service, ..] = golden_reports();
    let cases: [(&[&str], &str); 3] = [
        (&[ENTRY], "`name_goes_with_work`"),
        (&[WORK], "`entry_is_kept`"),
        (&[WORK, ENTRY], "leap"),
    ];
    for (disabled, expected) in cases {
        let report: Value = serde_json::from_str(&compile(SERVICE, disabled)).unwrap();
        assert_eq!(outcome(&report, "A9"), expected);
        for n in (1..=14).filter(|n| *n != 9) {
            let from = format!("A{n}");
            assert_eq!(
                relationships(&report, &from),
                relationships(&service, &from)
            );
        }
    }
}

#[test]
fn show_groups_the_two_explanations_only_while_both_are_active() {
    let show = |disabled: &[&str]| run(&["hermeneutics", "show", SERVICE], disabled);
    let group = format!("rules with the same condition:\n  {WORK}, {ENTRY}\n");
    assert!(show(&[]).ends_with(&group));
    for disabled in [&[ENTRY][..], &[WORK], &[WORK, ENTRY]] {
        let shown = show(disabled);
        assert!(!shown.contains("rules with the same condition"));
        for rule in [WORK, ENTRY] {
            let off = shown.contains(&format!("  {rule} (disabled)\n"));
            assert_eq!(off, disabled.contains(&rule), "{rule}");
        }
        // Both patterns can still be inspected.
        let pattern = "    continues_service(x, y) => shares_name(x, y)\n";
        assert_eq!(shown.matches(pattern).count(), 2);
    }
}

#[test]
fn the_positions_of_the_planks_need_two_premises() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ship-joint");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Stories.Ship.hn"), VOCABULARY).unwrap();
    let entry = dir.join("Joint.hn");
    let code = |premises: &str| {
        let rule = format!(
            "rule craft back(s, p, e): {premises} => restores_positions(s, e)\nenable back\n"
        );
        let module = format!("module Joint\nimport Stories.Ship\nreading joint 1\n{rule}");
        fs::write(&entry, module).unwrap();
        match Library::load(&entry, None) {
            Ok(library) => library.reading().unwrap_err().code,
            Err(errors) => errors[0].code,
        }
    };
    assert_eq!(code("built_from(s, p)"), "unbound_premise_variable");
    assert_eq!(
        code("taken_from(p, e) and built_from(s, p)"),
        "unsupported_rule"
    );
}
