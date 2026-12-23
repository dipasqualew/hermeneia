//! Removes premises and compares what narrations and claims notice (E12-01).
use std::fs;
use std::process::Command;

use serde_json::Value;

const REVIEW: &str = include_str!("../docs/demo/E12.md");
const LEAP: &str = "hermeneutical_leap";

fn run(args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&out.stderr);
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{args:?}: {error}"))
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// The rows of the table with this header, without code marks.
fn table(header: &str) -> Vec<Vec<String>> {
    let mut lines = REVIEW.lines().skip_while(|line| *line != header);
    assert!(lines.next().is_some(), "no table {header}");
    lines
        .skip(1)
        .map_while(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|line| line.split(" | ").map(|c| c.replace('`', "")).collect())
        .collect()
}

/// The rule that licenses a move such as `A4 → A5`, or the kind if there is none.
fn result(program: &str, reading: &str, step: &str) -> String {
    let report = run(&["compile", program, "--hermeneutic", reading]);
    let (from, to) = step.split_once(" → ").unwrap();
    let mut found = array(&report["relationships"])
        .iter()
        .filter(|r| r["from"] == from && r["to"] == to);
    let relationship = found.next().unwrap_or_else(|| panic!("{program}: {step}"));
    assert!(found.next().is_none());
    let rule = relationship["rule"].as_str();
    rule.or(relationship["kind"].as_str()).unwrap().to_owned()
}

/// The narration without one atom and its annotations.
fn without(program: &str, id: &str) -> String {
    let mut dropping = false;
    let mut kept = String::new();
    for line in program.lines() {
        if !line.starts_with(' ') {
            dropping = line.split(' ').next() == Some(id);
        }
        if !dropping {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

#[test]
fn adjacent_rules_do_not_notice_a_removed_ground() {
    let rows =
        table("| Control | Reading | Removed | Move that remains | With the atom | Without it |");
    assert_eq!(rows.len(), 4);
    for row in rows {
        let [control, reading, removed, step, with, after] = &row[..] else {
            panic!("{row:?}")
        };
        let folder = reading.split('/').next().unwrap();
        let original = format!("fixtures/{folder}/program.hn");
        let control = format!("fixtures/scope-controls/{control}.hn");
        let reading = format!("fixtures/{reading}.hn");
        let text = fs::read_to_string(&original).unwrap();
        assert_eq!(
            fs::read_to_string(&control).unwrap(),
            without(&text, removed)
        );
        assert_eq!(&result(&original, &reading, step), with);
        assert_eq!(&result(&control, &reading, step), after);
    }
}

#[test]
fn claims_notice_only_the_grounds_they_cite() {
    let entries = [
        "scope-controls/Grounds",
        "job/Readings.Devotion",
        "plato/Readings.Asymmetry",
        "nietzsche/Readings.Action",
    ];
    let reports = entries.map(|entry| {
        let entry = format!("fixtures/{entry}.hn");
        run(&["check", &entry, "-I", "fixtures/three-readings"])
    });
    let claims: Vec<_> = reports.iter().flat_map(|r| array(&r["claims"])).collect();
    let rows = table("| Claim | Grounds | Outcome |");
    assert_eq!(rows.len(), 7);
    for row in rows {
        let claim = claims.iter().find(|c| c["claim"] == row[0]).unwrap();
        assert_eq!(claim["outcome"], row[2], "{}", row[0]);
    }
}

#[test]
fn a_reason_after_its_statement_is_never_tried() {
    let rows = table("| Control | Order | Move | Result |");
    assert_eq!(rows.len(), 2);
    for row in rows {
        let program = format!("fixtures/scope-controls/{}.hn", row[0]);
        let reading = "fixtures/scope-controls/Readings.Witness.hn";
        assert_eq!(result(&program, reading, &row[2]), row[3]);
    }
}

#[test]
fn the_saved_verdicts_are_as_the_review_says() {
    for (report, claim, outcome) in [
        (
            "encheiridion/reviewed/AsWritten",
            "death_not_terrible",
            "unwarranted_in_scope",
        ),
        (
            "encheiridion/reviewed/WithSocrates",
            "death_not_terrible",
            "verified",
        ),
        (
            "thoughts-a/original/AsWritten",
            "chain",
            "unwarranted_in_scope",
        ),
        ("thoughts-a/reviewed/AsWritten", "chain", "unresolved"),
        (
            "thoughts-a/reviewed/AsWritten",
            "members_to_state",
            "unwarranted_in_scope",
        ),
        (
            "thoughts-b/reviewed/AsWritten",
            "world_if_members",
            "unresolved",
        ),
        (
            "thoughts-a/reviewed/AsWritten",
            "intellect_has_source",
            "unwarranted_in_scope",
        ),
        (
            "thoughts-b/reviewed/AsWritten",
            "intellect_has_source",
            "unwarranted_in_scope",
        ),
        (
            "chuang-tzu-a/reviewed/AsWritten",
            "hui_cannot_know_that",
            "unwarranted_in_scope",
        ),
        (
            "chuang-tzu-a/reviewed/WithSelfStandard",
            "hui_cannot_know_that",
            "verified",
        ),
        (
            "utilitarianism-a/reviewed/AsWritten",
            "general_good",
            "unwarranted_in_scope",
        ),
        (
            "utilitarianism-b/reviewed/AsWritten",
            "general_good",
            "unwarranted_in_scope",
        ),
        (
            "chuang-tzu-a/reviewed/AsWritten",
            "chuang_cannot_know",
            "unwarranted_in_scope",
        ),
        (
            "chuang-tzu-b/reviewed/AsWritten",
            "chuang_cannot_know",
            "unwarranted_in_scope",
        ),
    ] {
        let path = format!("fixtures/typed-translations/{report}.report.json");
        let saved: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let suffix = format!(".{claim}");
        let mut moves = array(&saved["moves"]).iter();
        let found = moves.find(|m| m["claim"].as_str().unwrap().ends_with(&suffix));
        assert_eq!(found.unwrap()["outcome"], outcome, "{report}: {claim}");
    }
}

#[test]
fn one_inference_can_lack_a_warrant_in_four_ways() {
    let rows = table("| File | Command | Result | What it establishes |");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0][2], LEAP);
    let program = format!("fixtures/{}.hn", rows[0][0]);
    assert_eq!(result(&program, "orpheus", "A1 → A2"), LEAP);

    let verified = ["aristotle/WithExistence", "verified"];
    let typed = rows[1..].iter().map(|row| [&row[0][..], &row[2]]);
    for [entry, outcome] in typed.chain([verified]) {
        let path = format!("fixtures/{entry}.hn");
        let report = run(&["verify", &path, "-I", "fixtures/aristotle"]);
        let [only] = array(&report["moves"]) else {
            panic!("{entry}")
        };
        assert_eq!(only["claim"], "Aristotle.Conversion.some_A_is_B");
        assert_eq!(only["outcome"], outcome, "{entry}");
    }
}
