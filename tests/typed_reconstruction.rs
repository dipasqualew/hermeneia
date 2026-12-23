//! Resolves the Aristotle pair and altered copies of it through the binary (E13-03).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const FIXTURES: &str = "fixtures/aristotle";
const GUIDE: &str = include_str!("../docs/typed-modules.md");

fn hermeneia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap()
}

/// The result and the messages for people.
fn resolve(path: &Path, code: i32) -> (Value, String) {
    let path = path.to_str().unwrap();
    let output = hermeneia(&["resolve", path, "-I", FIXTURES]);
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(code), "{path}: {messages}");
    (serde_json::from_slice(&output.stdout).unwrap(), messages)
}

fn fixture(name: &str) -> PathBuf {
    Path::new(FIXTURES).join(format!("{name}.hn"))
}

/// Resolves a copy of a fixture module with one passage replaced. It imports the other fixtures.
fn altered(test: &str, name: &str, from: &str, to: &str, code: i32) -> (Value, String) {
    let original = fs::read_to_string(fixture(name)).unwrap();
    assert_eq!(original.matches(from).count(), 1, "{from}");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("typed")
        .join(test);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.hn"));
    fs::write(&path, original.replace(from, to)).unwrap();
    resolve(&path, code)
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// The modules other than the entry.
fn shared(resolved: &Value) -> &[Value] {
    let (entry, shared) = array(&resolved["modules"]).split_last().unwrap();
    assert_eq!(entry["name"], resolved["entry"]);
    shared
}

const PREMISE: &str = "Aristotle.Conversion.every_B_is_A";
const CLAIM: &str = "Aristotle.Conversion.some_A_is_B";
const EXISTENCE: &str = "Aristotle.Commitments.some_B_exists";

#[test]
fn the_pair_differs_only_in_the_assumed_commitment() {
    let (with, _) = resolve(&fixture("WithExistence"), 0);
    let (without, _) = resolve(&fixture("WithoutExistence"), 0);
    for run in [&with, &without] {
        assert_eq!(run["status"], "resolved");
        assert_eq!(run["hermeneutic"], "classical");
        assert_eq!(array(&run["enabled_rules"]).len(), 5);
        let premise = json!([{"name": PREMISE, "role": "premise", "standing": "assumed"}]);
        let [only] = array(&run["moves"]) else {
            panic!("expected one move");
        };
        assert_eq!(only["claim"], CLAIM);
        assert_eq!(only["from"], premise);
    }
    // IDs, sources, notes, the premise and the target.
    assert_eq!(shared(&with), shared(&without));
    assert_eq!(with["enabled_rules"], without["enabled_rules"]);
    assert_eq!(with["assumed"], json!([EXISTENCE, PREMISE]));
    assert_eq!(without["assumed"], json!([PREMISE]));

    // Each run brings its own evidence.
    let commitment = json!([{"name": EXISTENCE, "role": "commitment", "standing": "assumed"}]);
    assert_eq!(
        with["moves"][0]["evidence"],
        json!([{"name": "WithExistence.by_witness", "role": "derivation", "adds": commitment}])
    );
    assert_eq!(
        without["moves"][0]["evidence"],
        json!([{"name": "WithoutExistence.nothing_is_B", "role": "countermodel", "adds": []}])
    );
}

#[test]
fn every_source_quotes_the_passage() {
    let passage: Vec<char> = fs::read_to_string(format!("{FIXTURES}/passage.txt"))
        .unwrap()
        .chars()
        .collect();
    let recorded: Value =
        serde_json::from_str(include_str!("../fixtures/aristotle/source.json")).unwrap();
    let entries = [
        "WithExistence",
        "UniversalNegative",
        "ParticularAffirmative",
        "ParticularNegative",
    ];
    let runs = entries.map(|entry| resolve(&fixture(entry), 0).0);
    let modules = runs.iter().flat_map(shared);
    let mut count = 0;
    for d in modules.flat_map(|m| array(&m["declarations"])) {
        for source in d["sources"].as_array().into_iter().flatten() {
            let offset = |key: &str| usize::try_from(source[key].as_u64().unwrap()).unwrap();
            let words: String = passage[offset("start")..offset("end")].iter().collect();
            assert_eq!(source["words"], words, "{}", d["name"]);
            let span = array(&recorded["spans"])
                .iter()
                .find(|span| span["start"] == source["start"] && span["end"] == source["end"])
                .unwrap();
            assert_eq!(span["locator"], source["locator"], "{}", d["name"]);
            count += 1;
        }
    }
    // Two for the vocabulary in each run, and three for each argument.
    assert_eq!(count, 20);
}

#[test]
fn a_claim_without_evidence_stays_visible() {
    let text = fs::read_to_string(fixture("WithoutExistence")).unwrap();
    let evidence = &text[text.find("countermodel").unwrap()..];
    let (run, messages) = altered("unproved", "WithoutExistence", evidence, "", 0);
    assert_eq!(messages, "");
    assert_eq!(run["moves"][0]["claim"], CLAIM);
    assert_eq!(run["moves"][0]["evidence"], json!([]));
}

#[test]
fn evidence_cannot_assume_what_the_entry_does_not() {
    let assume = "assume some_B_exists\n";
    let (run, _) = altered("not-assumed", "WithExistence", assume, "", 0);
    assert_eq!(run["assumed"], json!([PREMISE]));
    let adds = &run["moves"][0]["evidence"][0]["adds"][0];
    assert_eq!(adds["standing"], "not_assumed");
}

#[test]
fn faults_are_told_apart_and_located() {
    let vocabulary = "primitive B(x: Thing)\n";
    let restricted = "primitive B(x: Thing)\n  only_under dialectical\n";
    let target = "some x: Thing, A(x) and B(x)\n";
    for (test, name, from, to, place, code) in [
        (
            "syntax",
            "Aristotle.Conversion",
            target,
            "some x Thing, A(x) and B(x)\n",
            "8:1",
            "syntax_error",
        ),
        (
            "definition",
            "Aristotle.Conversion",
            target,
            "some x: Thing, A(x) and C(x)\n",
            "8:1",
            "unbound_name",
        ),
        (
            "type",
            "Aristotle.Conversion",
            target,
            "some x: Thing, A(x) and B(x)\ntype Letter\nsubject b: Letter\nclaim odd: B(b)\n",
            "11:1",
            "type_mismatch",
        ),
        (
            "circle",
            "Aristotle.Conversion",
            "  from every_B_is_A\n",
            "  from some_A_is_B\n",
            "11:3",
            "circular_justification",
        ),
    ] {
        let (failed, messages) = altered(test, name, from, to, 1);
        let status = if code == "syntax_error" {
            "syntax_error"
        } else {
            "declaration_error"
        };
        assert_eq!(failed["status"], status);
        assert_eq!(failed["diagnostics"][0]["code"], code);
        assert!(failed.get("moves").is_none());
        let expected = format!("{name}:{place}: {code}: ");
        assert!(messages.starts_with(&expected), "{messages}");
    }

    // A restriction in the vocabulary reaches the uses in modules that import it.
    altered("sense", "Aristotle.Terms", vocabulary, restricted, 1);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("typed/sense");
    fs::copy(fixture("WithExistence"), dir.join("WithExistence.hn")).unwrap();
    let (failed, messages) = resolve(&dir.join("WithExistence.hn"), 1);
    assert_eq!(failed["diagnostics"][0]["code"], "restricted_sense");
    assert_eq!(failed["diagnostics"][0]["module"], "Aristotle.Commitments");
    assert!(messages.contains("only for dialectical"), "{messages}");
}

#[test]
fn typed_and_untyped_modules_are_not_confused() {
    let path = fixture("WithExistence");
    let output = hermeneia(&["check", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let messages = String::from_utf8(output.stderr).unwrap();
    assert!(messages.contains("hermeneia resolve"), "{messages}");

    let (failed, _) = resolve(Path::new("fixtures/ethics/WithPriority.hn"), 1);
    assert_eq!(failed["status"], "syntax_error");
    let (failed, _) = resolve(Path::new("fixtures/aristotle/Missing.hn"), 2);
    assert_eq!(failed["status"], "read_error");
    assert_eq!(hermeneia(&["resolve"]).status.code(), Some(2));
}

/// Every instruction in the guide's examples is in a fixture, so that the guide stays right.
#[test]
fn the_guide_quotes_the_fixtures() {
    let names = [
        "Aristotle.Terms",
        "Aristotle.Conversion",
        "Aristotle.Commitments",
        "WithExistence",
        "WithoutExistence",
    ];
    let ethics = PathBuf::from("fixtures/ethics-lean/Ethics.I.Propositions.hn");
    let paths = names.iter().map(|name| fixture(name)).chain([ethics]);
    let fixtures: Vec<_> = paths.map(|p| fs::read_to_string(p).unwrap()).collect();
    let mut count = 0;
    for example in GUIDE.split("```hn\n").skip(1) {
        let (example, _) = example.split_once("```").unwrap();
        assert!(
            fixtures.iter().any(|text| text.contains(example)),
            "{example}"
        );
        count += 1;
    }
    assert_eq!(count, 6);
}
