//! Checks the source, the independent references and the reports for the two moves about the dog in
//! Plato's *Euthydemus* 298d-e (E14-02).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

const FIXTURES: &str = "fixtures/euthydemus";
const PASSAGE: &str = include_str!("../fixtures/euthydemus/passage.txt");
const SOURCE: &str = include_str!("../fixtures/euthydemus/source.json");
const EXPECTED: &str = include_str!("../fixtures/euthydemus/expected.json");
const REFERENCE: &str = include_str!("../fixtures/euthydemus/reference/DogPassage.lean");
const ENTRY: &str = include_str!("../fixtures/euthydemus/YourFather.hn");

const INTERMEDIATE: &str = "Euthydemus.Dog.a_father_and_yours";
const PUPPIES: &str = "Euthydemus.Dog.father_of_puppies";
const YOURS: &str = "Euthydemus.Dog.dog_is_yours";
const OWNS: &str = "Std.Ownership.Owns";
const FATHER_OF: &str = "Std.Kinship.FatherOf";

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn words(start: &Value, end: &Value) -> String {
    let offset = |value: &Value| usize::try_from(value.as_u64().unwrap()).unwrap();
    let characters: Vec<char> = PASSAGE.chars().collect();
    characters[offset(start)..offset(end)].iter().collect()
}

/// An empty folder for one test.
fn folder(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("euthydemus")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Verifies `program` as the entry module. Returns the JSON report, the text and the page.
fn verify(test: &str, program: &str) -> (Value, String, String) {
    let dir = folder(test);
    let entry = dir.join("YourFather.hn");
    fs::write(&entry, program).unwrap();
    for module in ["Euthydemus.Terms.hn", "Euthydemus.Dog.hn"] {
        fs::copy(Path::new(FIXTURES).join(module), dir.join(module)).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(["verify", entry.to_str().unwrap(), "-I", "library"])
        .arg("-o")
        .arg(dir.join("report.json"))
        .arg("--text")
        .arg(dir.join("report.txt"))
        .arg("--html")
        .arg(dir.join("report.html"))
        .output()
        .unwrap();
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!((output.status.code(), messages.as_str()), (Some(0), ""));
    let read = |name| fs::read_to_string(dir.join(name)).unwrap();
    let report = parsed(&read("report.json"));
    (report, read("report.txt"), read("report.html"))
}

/// Verifies the entry with one passage replaced, which must occur exactly once.
fn altered(test: &str, from: &str, to: &str) -> Value {
    assert_eq!(ENTRY.matches(from).count(), 1, "{from}");
    verify(test, &ENTRY.replace(from, to)).0
}

fn declarations(report: &Value) -> Vec<&Value> {
    let modules = array(&report["modules"]).iter();
    modules.flat_map(|m| array(&m["declarations"])).collect()
}

fn declared<'a>(report: &'a Value, name: &Value) -> &'a Value {
    let mut all = declarations(report).into_iter();
    all.find(|d| d["name"] == *name).unwrap()
}

#[test]
fn every_span_quotes_the_passage_and_names_its_speaker() {
    let source = parsed(SOURCE);
    let spans = array(&source["spans"]);
    assert_eq!(spans.len(), 15);
    for span in spans {
        assert_eq!(words(&span["start"], &span["end"]), span["quote"]);
        let speaker = span["speaker"].as_str().unwrap();
        assert!(["Dionysodorus", "Ctesippus"].contains(&speaker));
    }
}

#[test]
fn every_quotation_in_the_program_is_in_the_passage() {
    let (report, ..) = verify("quotations", ENTRY);
    let mut quotations = 0;
    for declaration in declarations(&report) {
        for source in declaration["sources"].as_array().into_iter().flatten() {
            assert_eq!(words(&source["start"], &source["end"]), source["words"]);
            quotations += 1;
        }
    }
    assert_eq!(quotations, 12);
}

#[test]
fn the_references_check_with_the_pinned_lean() {
    let lean = |name: &str, source: &str| {
        let file = folder(name).join("Reference.lean");
        fs::write(&file, source).unwrap();
        let output = Command::new("lean")
            // The `lean-toolchain` file here selects the version.
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .arg("-DwarningAsError=true")
            .arg(&file)
            .output()
            .expect("cannot run `lean`: see Setup in README.md");
        (
            output.status.success(),
            String::from_utf8(output.stdout).unwrap(),
        )
    };
    assert_eq!(lean("reference", REFERENCE), (true, String::new()));

    // If the dog were the father of Ctesippus too, the model would show nothing.
    let from = "x = .dog ∧ y = .puppy";
    assert_eq!(REFERENCE.matches(from).count(), 1);
    let (checks, _) = lean("damaged", &REFERENCE.replace(from, "x = .dog"));
    assert!(!checks);
}

/// The expected results are written from the edition and the reference, never from a report.
#[test]
fn both_moves_come_out_as_expected() {
    let expected = parsed(EXPECTED);
    let source = parsed(SOURCE);
    let (report, ..) = verify("expected", ENTRY);
    assert_eq!(report["status"], "checked");
    let (expected, moves) = (array(&expected["moves"]), array(&report["moves"]));
    assert_eq!((expected.len(), moves.len()), (2, 2));
    for (expected, m) in expected.iter().zip(moves) {
        let outcome = match expected["expected"].as_str().unwrap() {
            "derivation" => "verified",
            "countermodel" => "unwarranted_in_scope",
            other => panic!("{other}"),
        };
        assert_eq!(m["outcome"], outcome);
        assert_eq!(m["evidence"][0]["role"], expected["expected"]);
        let theorem = format!("theorem {} :", expected["reference"].as_str().unwrap());
        assert!(REFERENCE.contains(&theorem), "{theorem}");

        // The claim and its grounds quote the words that the expectation names.
        let mut spans = array(&source["spans"]).iter();
        let span = spans.find(|s| s["id"] == expected["source"]).unwrap();
        assert_eq!(span["quote"], expected["target"]);
        let quotes = |name: &Value, words: &Value| {
            let sources = array(&declared(&report, name)["sources"]);
            let words = words.as_str().unwrap();
            let found = |s: &Value| s["words"].as_str().unwrap().contains(words);
            assert!(sources.iter().any(found), "{name} {words}");
        };
        quotes(&m["claim"], &expected["target"]);
        let (grounds, premises) = (array(&m["from"]), array(&expected["premises"]));
        assert_eq!(grounds.len(), premises.len());
        for (ground, premise) in grounds.iter().zip(premises) {
            quotes(&ground["name"], premise);
        }
    }
}

#[test]
fn the_first_move_names_the_grounds_it_consumes() {
    let (report, ..) = verify("grounds", ENTRY);
    let m = &report["moves"][0];
    assert_eq!(m["claim"], INTERMEDIATE);
    assert_eq!(m["rests_on"], json!([PUPPIES, YOURS]));
    assert_eq!(
        m["evidence"][0]["used"],
        json!([
            {"ground": PUPPIES, "cited_by": ["given"], "consumed_by": ["a_father"]},
            {"ground": YOURS, "cited_by": ["yours"], "consumed_by": ["both"]},
        ])
    );
}

/// The countermodel is judged on the intermediate result and on both things that Ctesippus granted.
#[test]
fn the_countermodel_keeps_everything_that_was_granted() {
    let (report, ..) = verify("kept", ENTRY);
    let evidence = &report["moves"][1]["evidence"][0];
    assert_eq!(evidence["scope"], json!([INTERMEDIATE, PUPPIES, YOURS]));

    for (test, from, code) in [
        ("not-owned", "  fact Owns(owner, dog)\n", "ground_false"),
        (
            "not-father",
            "  fact FatherOf(dog, puppy)\n",
            "ground_false",
        ),
    ] {
        let report = altered(test, from, "");
        assert_eq!(report["moves"][0]["outcome"], "verified", "{test}");
        let m = &report["moves"][1];
        assert_eq!(m["outcome"], "unresolved", "{test}");
        assert_eq!(m["evidence"][0]["problem"]["code"], code, "{test}");
    }
    let report = altered("his-father", "FatherOf(man, owner)", "FatherOf(dog, owner)");
    let m = &report["moves"][1];
    assert_eq!(m["outcome"], "unresolved");
    assert_eq!(m["evidence"][0]["problem"]["code"], "target_true");
}

/// Putting one relation in place of the other is a failed step, not a warrant.
#[test]
fn ownership_does_not_pass_for_kinship() {
    let start = ENTRY.find("countermodel").unwrap();
    let swapped = "derivation by_the_word_yours of your_father\n  \
                   step his: FatherOf(the_dog, ctesippus) by ground dog_is_yours\n";
    let (report, text, _) = verify("swapped", &format!("{}{swapped}", &ENTRY[..start]));
    let m = &report["moves"][1];
    assert_eq!(m["outcome"], "rejected_step");
    assert_eq!(m["evidence"][0]["problem"]["code"], "mismatch");
    assert!(!text.contains("leap"));
}

#[test]
fn both_uses_of_the_possessive_can_be_inspected() {
    let (report, text, page) = verify("possessive", ENTRY);
    let dog = |claim: &str| Value::from(format!("Euthydemus.Dog.{claim}"));
    for (sense, claim, word) in [
        (OWNS, dog("a_father_and_yours"), "he is yours"),
        (FATHER_OF, dog("your_father"), "he is your father"),
    ] {
        let declaration = declared(&report, &sense.into());
        assert_eq!(declaration["role"], "primitive");
        // The sense is shared, so its words are with the claim that uses it.
        let claim = declared(&report, &claim);
        assert!(claim["formula"].to_string().contains(sense), "{sense}");
        let sources = array(&claim["sources"]);
        let quoted = |s: &Value| s["words"].as_str().unwrap().contains(word);
        assert!(sources.iter().any(quoted), "{sense}");
        let note = declaration["note"].as_str().unwrap();
        assert!(note.starts_with("The possessive of "), "{note}");
        let opening = &note[..note.find([',', '.']).unwrap()];
        for output in [&text, &page] {
            assert!(output.contains(word) && output.contains(opening), "{sense}");
        }
    }
}
