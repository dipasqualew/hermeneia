//! Checks the typed reading of *Ethics* I, P1–P15 (E19): its quotations and its results in Lean.

use std::process::Command;

use serde_json::Value;

const ENTRY: &str = "fixtures/ethics-lean/P1toP15.hn";
const FOLDER: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/ethics-lean");

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .args(["-I", "library"])
        .output()
        .unwrap();
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!((output.status.code(), messages.as_str()), (Some(0), ""));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// A name without its module.
fn short(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

#[test]
fn the_quotations_are_in_the_edition() {
    let edition = "Elwes=fixtures/ethics/source/part-1.txt";
    let report = run(&["check-sources", ENTRY, "--edition", edition]);
    assert_eq!(report["status"], "passed");
}

#[test]
fn the_reading_reaches_p15_and_shows_what_is_open() {
    // Results of an earlier run must not pass for results of this one.
    let _ = std::fs::remove_dir_all(FOLDER);
    let report = run(&["verify", ENTRY, "--obligations", FOLDER]);
    let moves = array(&report["moves"]);
    let find = |name: &str| moves.iter().find(|m| short(&m["claim"]) == name).unwrap();

    // The propositions are in order, and all but P9 are verified.
    let propositions: Vec<_> = (1..=15).map(|n| format!("P{n}")).collect();
    let found = moves.iter().map(|m| short(&m["claim"]));
    let found: Vec<_> = found
        .filter(|name| propositions.iter().any(|p| p == name))
        .collect();
    assert_eq!(found, propositions);
    for name in found {
        let expected = if name == "P9" {
            "unresolved"
        } else {
            "verified"
        };
        assert_eq!(find(name)["outcome"], expected, "{name}");
    }

    // Everything else that is not verified, with the file that states it in Lean.
    let mut open = vec![];
    for m in moves.iter().filter(|m| m["outcome"] != "verified") {
        open.push((short(&m["claim"]), m["outcome"].as_str().unwrap()));
        let target = &m["open_target"];
        assert_eq!(target.is_null(), !array(&m["evidence"]).is_empty());
        if let Some(file) = target["file"].as_str() {
            let lean = std::fs::read_to_string(format!("{FOLDER}/{file}")).unwrap();
            assert!(lean.contains("target := ") && !lean.contains("theorem"));
        }
    }
    let unresolved = "unresolved";
    assert_eq!(
        open,
        [
            ("P8_n2_eternal_truth", unresolved),
            ("P9", unresolved),
            ("P10_n_two_substances", "unwarranted_in_scope"),
            ("P11_n", unresolved),
            ("P14_C2", unresolved),
            ("P15_n_finite", unresolved),
            ("P15_n_vacuum", unresolved),
        ]
    );

    // P3 rests on the text alone.
    assert_eq!(
        array(&find("P3")["rests_on"])
            .iter()
            .map(short)
            .collect::<Vec<_>>(),
        ["A5", "A4"]
    );
    // Each proof of P11 is judged by itself, and only the second does without P7.
    let proofs = array(&find("P11")["evidence"]).iter().map(|e| {
        assert_eq!(e["result"], "accepted");
        let uses_p7 = array(&e["used"])
            .iter()
            .any(|u| short(&u["ground"]) == "P7");
        (short(&e["name"]), uses_p7)
    });
    assert_eq!(
        proofs.collect::<Vec<_>>(),
        [("P11_dem1", true), ("P11_dem2", false), ("P11_dem3", true)]
    );
}

#[test]
fn sections_share_a_library_definition() {
    let name = "Std.Causation.CausedFromOutside";
    let report = run(&["vocabulary", name, "-I", "fixtures/ethics-lean", "--json"]);
    let text = report.to_string();
    for claim in [
        "Ethics.I.Propositions.P6_C",
        "Ethics.I.Existence.P8_n2_several",
    ] {
        assert!(text.contains(claim), "{claim}");
    }
}
