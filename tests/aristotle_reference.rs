//! Checks the source and the independent Lean references for Aristotle's conversions (E13-01, E14-01).
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const PASSAGE: &str = include_str!("../fixtures/aristotle/passage.txt");
const SOURCE: &str = include_str!("../fixtures/aristotle/source.json");
const EXPECTED: &str = include_str!("../fixtures/aristotle/expected.json");
const REFERENCE: &str = include_str!("../fixtures/aristotle/reference/Conversion.lean");

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// Runs the pinned Lean on `source`. Returns whether it checks, and what Lean printed.
fn lean(name: &str, source: &str) -> (bool, String) {
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.lean"));
    fs::write(&file, source).unwrap();
    let output = Command::new("lean")
        // The `lean-toolchain` file here selects the version.
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .arg("-DwarningAsError=true")
        .arg(&file)
        .output()
        .expect("cannot run `lean`: see Setup in README.md");
    let mut printed = String::from_utf8(output.stdout).unwrap();
    printed.push_str(&String::from_utf8(output.stderr).unwrap());
    (output.status.success(), printed)
}

/// The reference with one passage replaced, which must occur exactly once.
fn altered(from: &str, to: &str) -> String {
    assert_eq!(REFERENCE.matches(from).count(), 1, "{from}");
    REFERENCE.replace(from, to)
}

#[test]
fn every_span_quotes_the_passage() {
    let source = json(SOURCE);
    let characters: Vec<char> = PASSAGE.chars().collect();
    let spans = source["spans"].as_array().unwrap();
    assert_eq!(spans.len(), 17);
    for span in spans {
        let offset = |key: &str| usize::try_from(span[key].as_u64().unwrap()).unwrap();
        let words: String = characters[offset("start")..offset("end")].iter().collect();
        assert_eq!(words, span["quote"].as_str().unwrap(), "{}", span["id"]);
    }
}

#[test]
fn the_pair_differs_only_in_the_existence_commitment() {
    let expected = json(EXPECTED);
    let [with, without, ..] = expected["runs"].as_array().unwrap().as_slice() else {
        panic!("expected the pair");
    };
    for key in ["source", "logic", "premise", "target"] {
        assert!(with[key].is_string(), "{key}");
        assert_eq!(with[key], without[key], "{key}");
    }
    assert_eq!(with["existence_commitments"].as_array().unwrap().len(), 1);
    assert_eq!(without["existence_commitments"], serde_json::json!([]));
}

/// The runs, their words and their proofs all lead somewhere.
#[test]
fn every_run_has_its_words_and_a_reference() {
    let expected = json(EXPECTED);
    let runs = expected["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 5);
    let source = json(SOURCE);
    let quote = |id: &Value| {
        let spans = source["spans"].as_array().unwrap();
        spans.iter().find(|s| s["id"] == *id).unwrap()["quote"].clone()
    };
    for run in runs {
        let inference = quote(&run["source"]);
        for key in ["premise", "target"] {
            let id = match run["source"].as_str().unwrap() {
                "inference" => key.to_owned(),
                conversion => format!("{conversion}_{key}"),
            };
            assert_eq!(quote(&id.into()), run[key]);
            let words = run[key].as_str().unwrap();
            assert!(inference.as_str().unwrap().contains(words), "{words}");
        }
        let theorem = format!("theorem {} :", run["reference"].as_str().unwrap());
        assert!(REFERENCE.contains(&theorem), "{theorem}");
    }
}

#[test]
fn the_references_check_with_the_pinned_lean() {
    let pin = include_str!("../lean-toolchain").trim();
    let version = pin.rsplit_once(":v").unwrap().1;
    let source = format!("{REFERENCE}\n#guard Lean.versionString == \"{version}\"\n");
    let (checks, printed) = lean("reference", &source);
    assert!(checks, "{printed}");
    assert_eq!(printed, "");
}

#[test]
fn an_unfinished_proof_or_a_fabricated_axiom_fails() {
    let step = "exact ⟨b, every b isB, isB⟩";
    let (checks, printed) = lean("unfinished", &altered(step, "sorry"));
    assert!(!checks);
    assert!(printed.contains("sorryAx"), "{printed}");

    let axiom = altered(step, "exact invented M").replace(
        "/-! ## With the existence commitment -/",
        "axiom invented : ∀ M, someAIsB M",
    );
    let (checks, printed) = lean("axiom", &axiom);
    assert!(!checks);
    assert!(
        printed.contains("depends on axioms: [invented]"),
        "{printed}"
    );
}

#[test]
fn the_proof_fails_without_the_existence_premise() {
    let without = altered(
        "Follows [everyBIsA, someBExists] someAIsB",
        "Follows [everyBIsA] someAIsB",
    );
    let (checks, printed) = lean("no_existence", &without);
    assert!(!checks);
    assert!(printed.contains("someBExists"), "{printed}");
}
