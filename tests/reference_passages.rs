//! Verify the paired readings and the text they share (E5-01).
use std::fs;
use std::process::Command;

use serde_json::{Value, json};

const LEAP: &str = "hermeneutical_leap";

fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn check_source(dir: &str, atoms: &Value) {
    let text = fs::read_to_string(format!("{dir}/passage.txt")).unwrap();
    let mut pos = 0;
    for atom in atoms.as_array().unwrap() {
        let source = atom["source"].as_str().unwrap();
        let end = pos + source.chars().count();
        assert_eq!(atom["source_span"], json!({"start": pos, "end": end}));
        let selected: String = text.chars().skip(pos).take(end - pos).collect();
        assert_eq!(selected, source);
        assert!(text.chars().nth(end).unwrap().is_whitespace());
        pos = end + 1;
    }
    assert_eq!(pos, text.chars().count());
}

fn exercise(
    work: &str,
    readings: [&str; 2],
    moves: [[&str; 2]; 2],
    target: &str,
    controls: &[&str],
) {
    let dir = format!("fixtures/{work}");
    let program = format!("{dir}/program.hn");
    let tmp = format!("{}/references/{work}", env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&tmp).unwrap();
    let paths = readings.map(|name| format!("{tmp}/{name}.json"));
    let mut atoms = Value::Null;
    for (i, name) in readings.iter().enumerate() {
        let entry = format!("{dir}/Readings.{name}.hn");
        let report = parse(&run(&["compile", &program, "--hermeneutic", &entry]));
        assert_eq!(report["diagnostics"], json!([]));
        if i == 0 {
            atoms = report["atoms"].clone();
            check_source(&dir, &atoms);
        }
        assert_eq!(report["atoms"], atoms);
        let relationships = report["relationships"].as_array().unwrap();
        assert_eq!(relationships.len(), 2);
        for (j, rel) in relationships.iter().enumerate() {
            assert_eq!(rel["from"], format!("A{}", j + 1));
            assert_eq!(rel["to"], format!("A{}", j + 2));
            if moves[i][j] == LEAP {
                assert_eq!(rel["kind"], LEAP);
            } else {
                assert_eq!(rel["rule"], moves[i][j]);
                assert_eq!(rel["supporting_atoms"], json!([rel["from"]]));
            }
        }

        let checked = run(&["check", &entry]);
        fs::write(&paths[i], &checked).unwrap();
        let report = parse(&checked);
        let claims = report["claims"].as_array().unwrap();
        assert_eq!(claims.len(), controls.len() + 1);
        for claim in std::iter::once(target).chain(controls.iter().copied()) {
            let result = claims.iter().find(|c| c["claim"] == claim).unwrap();
            let expected = if i == 1 && claim == target {
                "verified"
            } else {
                LEAP
            };
            assert_eq!(result["outcome"], expected, "{claim} in {name}");
        }
    }

    let compared = run(&["compare", &paths[0], &paths[1]]);
    let saved = fs::read_to_string(format!("{dir}/expected.comparison.json")).unwrap();
    assert_eq!(compared, saved);
    let comparison = parse(&compared);
    assert_eq!(comparison["claims"].as_array().unwrap().len(), 1);
    assert_eq!(comparison["claims"][0]["claim"], target);
}

#[test]
fn assent_does_not_prove_the_explanation() {
    exercise(
        "plato",
        ["Dialogue", "Asymmetry"],
        [
            [LEAP, "reply_to_question"],
            ["exclude_converse", "reply_to_question"],
        ],
        "Euthyphro.ExcludeReverse",
        &["Euthyphro.AssentProvesIt"],
    );
}

#[test]
fn the_blessing_requires_both_clauses_and_the_same_giver() {
    exercise(
        "job",
        ["Parallel", "Devotion"],
        [["same_agent", LEAP], ["same_agent", "praise_in_loss"]],
        "Job.GiftAndLoss",
        &["Job.LossAlone", "Job.DifferentGiver"],
    );
}

#[test]
fn explaining_the_deed_leaves_totality_open() {
    exercise(
        "nietzsche",
        ["Grammar", "Action"],
        [
            ["added_subject", LEAP],
            ["added_subject", "action_suffices"],
        ],
        "Genealogy.Sufficiency",
        &["Genealogy.Totality"],
    );
}
