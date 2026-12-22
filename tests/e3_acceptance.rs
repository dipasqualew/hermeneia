//! The acceptance tests of epic E3 that no earlier test covers, through the built binary (E3-06).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const REFERENCE: &str = include_str!("../fixtures/backward-glance/program.hn");
const REFERENCE_REPORT: &str = include_str!("../fixtures/backward-glance/expected.report.json");
const DEMO: &str = include_str!("../docs/demo/E3.md");
const SONG: [&str; 2] = [
    "fixtures/reading-versions/Readings.SongV1.hn",
    "fixtures/reading-versions/Readings.SongV2.hn",
];

/// Runs the binary from the root of the repository. Returns its exit code, stdout and stderr.
fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// Compiles `fixtures/{program}` under `reading`. The report must be `fixtures/{expected}`, byte
/// for byte. Returns it with stderr.
fn golden(program: &str, reading: &str, expected: &str) -> (Value, String) {
    let program = format!("fixtures/{program}");
    let (code, out, err) = run(&["compile", &program, "--hermeneutic", reading]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, read(&format!("fixtures/{expected}")), "{program}");
    (parse(&out), err)
}

/// The golden report of a fixture with one program, compiled under `orpheus`.
fn orpheus(fixture: &str) -> (Value, String) {
    golden(
        &format!("{fixture}/program.hn"),
        "orpheus",
        &format!("{fixture}/expected.report.json"),
    )
}

fn leap(from: &str, to: &str, reading: &str) -> Value {
    json!({
        "from": from,
        "to": to,
        "kind": "hermeneutical_leap",
        "rule": null,
        "reason": format!("No matching rule in {reading}"),
    })
}

fn sources(report: &Value) -> Vec<&str> {
    let atoms = report["atoms"].as_array().unwrap();
    atoms
        .iter()
        .map(|a| a["source"].as_str().unwrap())
        .collect()
}

fn plain(predicate: &str, people: &[&str]) -> Value {
    let args: Vec<_> = people.iter().map(|p| json!({ "constant": p })).collect();
    json!({ "predicate": predicate, "args": args })
}

#[test]
fn a_participant_mismatch_is_a_leap_without_a_warning() {
    // Only A2 differs from the reference, apart from the comment.
    let atoms = |text: &str| text.split_once('\n').unwrap().1.to_owned();
    assert_eq!(
        atoms(&read("fixtures/participant-mismatch/program.hn")),
        atoms(REFERENCE)
            .replace(
                "loses_again(Orpheus, Eurydice)",
                "loses_again(Orpheus, Persephone)"
            )
            .replace("He lost her again.", "He lost Persephone again.")
    );

    let (report, err) = orpheus("participant-mismatch");
    let reference = parse(REFERENCE_REPORT);
    assert_eq!(err, "");
    assert_eq!(report["diagnostics"], json!([]));
    assert_eq!(report["atoms"][0], reference["atoms"][0]);
    assert_eq!(report["atoms"][2], reference["atoms"][2]);
    assert_eq!(
        report["atoms"][1]["expression"],
        plain("loses_again", &["Orpheus", "Persephone"])
    );
    assert_eq!(report["atoms"][1]["source"], "He lost Persephone again.");
    assert_eq!(
        report["relationships"],
        json!([
            leap("A1", "A2", "orpheus v1"),
            leap("A2", "A3", "orpheus v1")
        ])
    );
}

#[test]
fn opposing_claims_both_survive_and_give_one_leap() {
    let (report, err) = orpheus("opposing-claims");
    let loss = plain("loses_again", &["Orpheus", "Eurydice"]);
    assert_eq!(err, "");
    assert_eq!(report["diagnostics"], json!([]));
    assert_eq!(report["atoms"].as_array().unwrap().len(), 2);
    assert_eq!(report["atoms"][0]["expression"], loss);
    assert_eq!(report["atoms"][1]["expression"], json!({ "not": loss }));
    assert_eq!(
        sources(&report),
        [
            "Orpheus lost Eurydice again.",
            "Orpheus did not lose Eurydice again."
        ]
    );
    assert_eq!(
        report["relationships"],
        json!([leap("A1", "A2", "orpheus v1")])
    );
}

#[test]
fn unfamiliar_terms_give_warnings_and_every_atom_survives() {
    let (report, err) = orpheus("unfamiliar-terms");
    let expressions: Vec<_> = report["atoms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|atom| &atom["expression"])
        .collect();
    assert_eq!(
        json!(expressions),
        json!([
            plain("looks_back_before_daylight", &["Orpheus", "Eurydice"]),
            plain("weeps", &["Orpheus"]),
            plain("loses_again", &["Orpheus"]),
        ])
    );
    assert_eq!(
        sources(&report),
        [
            "Orpheus looked back at Eurydice before they reached daylight.",
            "He wept.",
            "He lost again.",
        ]
    );
    assert_eq!(
        report["relationships"],
        json!([
            leap("A1", "A2", "orpheus v1"),
            leap("A2", "A3", "orpheus v1")
        ])
    );

    let diagnostics = report["diagnostics"].as_array().unwrap();
    let printed: Vec<_> = diagnostics
        .iter()
        .map(|d| {
            assert_eq!(d["severity"], "warning");
            format!(
                "fixtures/unfamiliar-terms/program.hn:{}:{}: {}: {}",
                d["span"]["line"],
                d["span"]["column"],
                d["code"].as_str().unwrap(),
                d["message"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(err.lines().collect::<Vec<_>>(), printed);
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0]["span"], report["atoms"][1]["span"]);
    assert_eq!(diagnostics[1]["span"], report["atoms"][2]["span"]);
}

#[test]
fn two_warrants_for_one_move_keep_their_own_grounds() {
    let (report, _) = golden(
        "three-readings/program.hn",
        "fixtures/three-readings/Readings.Motive.hn",
        "three-readings/expected.motive.report.json",
    );
    let warrants: Vec<_> = report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["from"] == "A3")
        .collect();
    assert_eq!(warrants.len(), 2);
    assert_eq!(warrants[0]["rule"], "fear_of_loss");
    assert_eq!(warrants[1]["rule"], "need_to_see");
    let notes: Vec<_> = warrants
        .iter()
        .map(|warrant| {
            assert_eq!(
                warrant["bindings"],
                json!({ "x": "Orpheus", "y": "Eurydice" })
            );
            assert_eq!(warrant["supporting_atoms"], json!(["A3"]));
            let rules = report["hermeneutic"]["rules"].as_array().unwrap();
            let rule = rules.iter().find(|r| r["name"] == warrant["rule"]).unwrap();
            rule["gloss"].as_str().unwrap()
        })
        .collect();
    assert_ne!(notes[0], notes[1]);
}

#[test]
fn two_versions_of_a_reading_are_inspected_and_compiled_separately() {
    let grounds = |report: &Value| {
        let moves = report["relationships"].as_array().unwrap();
        json!(moves.iter().map(|r| &r["rule"]).collect::<Vec<_>>())
    };
    let show = |reading: &str, options: &[&str]| {
        let args = [&["hermeneutics", "show", reading, "--json"], options].concat();
        let (code, out, err) = run(&args);
        assert_eq!((code, err.as_str()), (0, ""));
        parse(&out)
    };

    for (index, (version, expected)) in [
        ("1", json!(["memory_needs_song", null])),
        ("2", json!(["memory_needs_song", "life_in_memory"])),
    ]
    .into_iter()
    .enumerate()
    {
        let reading = SONG[index];
        let program = format!("reading-versions/program.v{version}.hn");
        let (report, err) = golden(
            &program,
            reading,
            &format!("reading-versions/expected.v{version}.report.json"),
        );
        assert_eq!(err, "");
        assert_eq!(report["hermeneutic"]["id"], "song");
        assert_eq!(report["hermeneutic"]["version"], version);
        assert_eq!(report["hermeneutic"], show(reading, &[]));
        assert_eq!(grounds(&report), expected);

        // Disabling a rule is a setting of the run. The version stays, so the header still agrees.
        let path = format!("fixtures/{program}");
        let control = ["--disable-rule", "memory_needs_song"];
        let args = [&["compile", &path, "--hermeneutic", reading], &control[..]].concat();
        let (code, out, err) = run(&args);
        assert_eq!((code, err.as_str()), (0, ""));
        let disabled = parse(&out);
        assert_eq!(disabled["hermeneutic"]["version"], version);
        assert_eq!(disabled["hermeneutic"], show(reading, &control));
        assert_eq!(disabled["atoms"], report["atoms"]);
        assert_eq!(grounds(&disabled), json!([null, expected[1]]));

        // The other version stops at the header.
        let (code, out, err) = run(&["compile", &path, "--hermeneutic", SONG[1 - index]]);
        let crossed = parse(&out);
        assert_eq!(code, 1);
        assert!(err.starts_with(&format!("{path}:1:1: H001: ")), "{err}");
        assert_eq!(crossed["status"], "hermeneutic_mismatch");
        assert_eq!(crossed["diagnostics"][0]["code"], "H001");
        assert_eq!(crossed["atoms"], json!([]));
        assert_eq!(crossed["relationships"], json!([]));
    }
}

/// Runs each command in the demo. The page gives its exit code, then everything it prints (`text`)
/// or some fields of its report (`json`).
#[test]
fn the_recorded_demo_matches_real_output() {
    let mut commands = 0;
    for section in DEMO.split("```sh\n").skip(1) {
        let (command, rest) = section.split_once("\n```\n").unwrap();
        let args: Vec<_> = command.split_whitespace().collect();
        assert_eq!(args[0], "target/debug/hermeneia", "{command}");
        let (code, out, err) = run(&args[1..]);
        assert!(rest.contains(&format!("Exit code `{code}`")), "{command}");

        let mut shown = 0;
        for (index, block) in rest.split("```").enumerate() {
            if let (1, Some(text)) = (index % 2, block.strip_prefix("text\n")) {
                assert!(text == out || text == err, "{command}\n{out}{err}");
                shown += 1;
            } else if let (1, Some(text)) = (index % 2, block.strip_prefix("json\n")) {
                let report = parse(&out);
                for (field, value) in parse(text).as_object().unwrap() {
                    assert_eq!(&report[field], value, "{command}: {field}");
                }
                shown += 1;
            }
        }
        assert!(shown > 0, "{command} shows nothing");
        commands += 1;
    }
    assert_eq!(commands, 7);
}
