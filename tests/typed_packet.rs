//! Generates packets for typed reconstructions, and tries what they teach on the resolver and the
//! checker (E15-01).

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

const EXPECTED: &str = include_str!("../fixtures/translation-packet/expected.classical.md");
const REFERENCE: &str = include_str!("../docs/typed-modules.md");
const RULES: [&str; 8] = [
    "andIntro",
    "impliesElim",
    "everyElim",
    "someIntro",
    "someElim",
    "andElimLeft",
    "andElimRight",
    "notIntro",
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

/// The packet with these options and without the `disabled` rules.
fn packet(options: &[&str], disabled: &[&str]) -> String {
    let mut args = vec!["packet", "--typed", "--hermeneutic", "classical"];
    args.extend(options);
    for rule in disabled {
        args.extend(["--disable-rule", rule]);
    }
    let (code, out, err) = run(&args);
    assert_eq!((code, err.as_str()), (0, ""), "{args:?}");
    assert!(!out.contains("{{"), "{args:?}");
    out
}

/// An empty directory for one test.
fn directory(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("typed_packet")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn copy(files: &[&str], to: &Path) {
    for file in files {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        fs::copy(&from, to.join(from.file_name().unwrap())).unwrap();
    }
}

/// The contents of the code blocks of `language`, in order.
fn blocks<'a>(text: &'a str, language: &str) -> Vec<&'a str> {
    text.split(&format!("```{language}\n"))
        .skip(1)
        .map(|rest| rest.split_once("```").unwrap().0)
        .collect()
}

/// Saves the modules of the worked example under the names that the packet gives them.
fn save_example(packet: &str, directory: &Path) {
    let modules = blocks(packet, "hn");
    assert_eq!(modules.len(), 5);
    for text in modules {
        let name = text.lines().next().unwrap();
        let name = name.strip_prefix("typed module ").unwrap();
        assert!(packet.contains(&format!("\n`{name}.hn` ")), "{name}");
        fs::write(directory.join(format!("{name}.hn")), text).unwrap();
    }
}

fn resolve(entry: &Path) -> Value {
    let (code, out, err) = run(&["resolve", entry.to_str().unwrap(), "-I", "library"]);
    assert_eq!((code, err.as_str()), (0, ""), "{}", entry.display());
    serde_json::from_str(&out).unwrap()
}

/// The report of `verify`, and the outcome of each claim by its short name.
fn verify(entry: &Path) -> (Value, BTreeMap<String, String>) {
    let (code, out, err) = run(&["verify", entry.to_str().unwrap()]);
    assert_eq!((code, err.as_str()), (0, ""), "{}", entry.display());
    let report: Value = serde_json::from_str(&out).unwrap();
    let outcomes = report["moves"].as_array().unwrap().iter().map(|m| {
        let claim = m["claim"].as_str().unwrap().rsplit('.').next().unwrap();
        (claim.to_owned(), m["outcome"].as_str().unwrap().to_owned())
    });
    let outcomes = outcomes.collect();
    (report, outcomes)
}

/// The outcomes that the packet's table gives for one entry of the example.
fn promised(packet: &str, entry: &str) -> BTreeMap<String, String> {
    let row = format!("\n| `{entry}.hn` | ");
    let (_, rest) = packet.split_once(&row).expect(entry);
    let cells: Vec<_> = rest.lines().next().unwrap().split('`').collect();
    BTreeMap::from([
        ("green_burns_oil".to_owned(), cells[1].to_owned()),
        ("keeper_is_home".to_owned(), cells[3].to_owned()),
    ])
}

#[test]
fn the_packet_is_the_one_recorded() {
    assert_eq!(packet(&["-I", "library"], &[]), EXPECTED);
}

#[test]
fn only_the_selected_rules_are_taught() {
    for disabled in [
        &[][..],
        &["notIntro"],
        &["someElim", "notIntro"],
        &["impliesElim"],
        &RULES,
    ] {
        let text = packet(&[], disabled);
        let enabled: Vec<_> = RULES.iter().filter(|r| !disabled.contains(r)).collect();
        let mut selection = "hermeneutic classical\n".to_owned();
        for rule in &enabled {
            writeln!(selection, "enable {rule}").unwrap();
            assert_eq!(text.matches(&format!("\n| `{rule} ")).count(), 1, "{rule}");
        }
        assert!(text.contains(&format!("```text\n{selection}```\n")));
        for rule in disabled {
            assert!(!text.contains(rule), "{rule} is disabled");
        }
        // Without a rule that drops a supposition, no derivation can make one.
        let drops = enabled.iter().any(|r| ["someElim", "notIntro"].contains(r));
        assert_eq!(text.contains("| `suppose` |"), drops);
        assert_eq!(text.contains("No rule is enabled"), enabled.is_empty());
    }
}

#[test]
fn every_form_of_reason_resolves() {
    let directory = directory("forms");
    for rule in RULES {
        let (_, form) = EXPECTED.split_once(&format!("\n| `{rule} ")).unwrap();
        let form = form.split_once('`').unwrap().0;
        let form = form.replace("SUBJECT", "thing");
        let (cited, subject) = form.split_once(" with ").unwrap_or((&form, ""));
        let mut text = String::from(
            "typed module Forms\nhermeneutic classical\ntype T\nsubject thing: T\n\
             primitive P(x: T)\nclaim c: P(thing)\nderivation d of c\n",
        );
        for step in cited.split(", ") {
            writeln!(text, "  step {step}: P(thing) by suppose").unwrap();
        }
        writeln!(text, "  step last: P(thing) by {rule} {form}").unwrap();
        let entry = directory.join("Forms.hn");
        fs::write(&entry, text).unwrap();
        let resolved = resolve(&entry);
        let declarations = resolved["modules"][0]["declarations"].as_array().unwrap();
        let steps = declarations.last().unwrap()["steps"].as_array().unwrap();
        let reason = &steps.last().unwrap()["reason"];
        assert_eq!(reason["rule"], rule);
        assert_eq!(reason.get("subject").is_some(), !subject.is_empty());
    }
}

#[test]
fn the_example_checks_as_described() {
    let directory = directory("example");
    save_example(EXPECTED, &directory);
    let mut derivation = Value::Null;
    for entry in ["Quay.AsWritten", "Quay.WithAddition"] {
        let (report, outcomes) = verify(&directory.join(format!("{entry}.hn")));
        assert_eq!(outcomes, promised(EXPECTED, entry), "{entry}");
        assert_eq!(report["enabled_rules"], json!(RULES));
        derivation = report["moves"][0].clone();
    }
    assert_eq!(
        derivation["rests_on"],
        json!([
            "Quay.Argument.lamps_burn_oil",
            "Quay.Additions.green_is_on_quay"
        ])
    );

    // The import stays, so only the `assume` line made the commitment available.
    let entry = directory.join("Quay.WithAddition.hn");
    let text = fs::read_to_string(&entry).unwrap();
    let unassumed = text.replace("assume green_is_on_quay\n", "");
    assert_ne!(unassumed, text);
    fs::write(&entry, unassumed).unwrap();
    let (report, outcomes) = verify(&entry);
    assert_ne!(outcomes["green_burns_oil"], "verified");
    assert_eq!(
        report["moves"][0]["evidence"][0]["not_assumed"],
        json!(["Quay.Additions.green_is_on_quay"])
    );
}

#[test]
fn the_example_checks_under_fewer_rules() {
    for (name, disabled, enabled, outcome) in [
        (
            "enough",
            &RULES[3..],
            json!(["andIntro", "impliesElim", "everyElim"]),
            "verified",
        ),
        ("none", &RULES[..], json!([]), "unresolved"),
    ] {
        let text = packet(&[], disabled);
        let directory = directory(name);
        save_example(&text, &directory);
        for entry in ["Quay.AsWritten", "Quay.WithAddition"] {
            let (report, outcomes) = verify(&directory.join(format!("{entry}.hn")));
            assert_eq!(outcomes, promised(&text, entry), "{name}: {entry}");
            assert_eq!(report["enabled_rules"], enabled);
        }
        assert_eq!(
            promised(&text, "Quay.WithAddition")["green_burns_oil"],
            outcome
        );
    }
}

#[test]
fn the_example_quotes_its_passage_exactly() {
    let directory = directory("quotations");
    save_example(EXPECTED, &directory);
    let (_, example) = EXPECTED.split_once("## A worked example").unwrap();
    let passage = blocks(example, "text")[0];
    let resolved = resolve(&directory.join("Quay.WithAddition.hn"));
    let modules = resolved["modules"].as_array().unwrap().iter();
    let mut quoted = 0;
    for d in modules.flat_map(|m| m["declarations"].as_array().unwrap()) {
        for source in d["sources"].as_array().unwrap_or(&vec![]) {
            let at = |key: &str| usize::try_from(source[key].as_u64().unwrap()).unwrap();
            let words: String = passage.chars().take(at("end")).skip(at("start")).collect();
            assert_eq!(source["words"], words, "{}", d["name"]);
            quoted += 1;
        }
    }
    assert_eq!(quoted, 6);
}

/// Declares a use of every sense listed, with the imports that the packet gives for its module.
#[test]
fn the_senses_can_be_used_as_listed() {
    let directory = directory("senses");
    let (_, listed) = EXPECTED.split_once("## Available senses").unwrap();
    let mut used = vec![];
    for (i, group) in blocks(listed, "text")[0].split("\n\n").enumerate() {
        let mut head = format!("typed module Use{i}\n");
        let mut body = "hermeneutic classical\n".to_owned();
        for line in group.lines().map(str::trim) {
            let (key, rest) = line.split_once(' ').unwrap();
            match key {
                "import" => writeln!(head, "import {rest}").unwrap(),
                "also" => {
                    let module = rest.split(' ').nth(1).unwrap();
                    writeln!(head, "import {module}").unwrap();
                }
                "type" => writeln!(body, "subject a_thing: {rest}").unwrap(),
                "primitive" | "definition" => {
                    let (name, parameters) = rest.split_once('(').unwrap();
                    let parameters = parameters.strip_suffix(')').unwrap();
                    let names: Vec<_> = parameters
                        .split(", ")
                        .map(|p| p.split_once(':').unwrap().0)
                        .collect();
                    let names = names.join(", ");
                    let own = name.rsplit('.').next().unwrap();
                    writeln!(body, "define My{own}({parameters}) := {name}({names})").unwrap();
                }
                _ => continue,
            }
            used.push(key);
        }
        let entry = directory.join(format!("Use{i}.hn"));
        fs::write(&entry, head + &body).unwrap();
        resolve(&entry);
    }
    let count = |key| used.iter().filter(|k| **k == key).count();
    assert_eq!(
        ["import", "type", "primitive", "definition"].map(count),
        [6, 2, 5, 3]
    );
}

#[test]
fn a_sense_for_another_logic_is_left_out_and_no_reconstruction_is_shown() {
    let library = directory("library");
    copy(
        &[
            "library/Std.Kinds.hn",
            "library/Std.Kinship.hn",
            "library/Std.Ownership.hn",
            "fixtures/vocabulary/Disputation.Terms.hn",
            "fixtures/euthydemus/Euthydemus.Terms.hn",
            "fixtures/euthydemus/Euthydemus.Dog.hn",
            "fixtures/euthydemus/YourFather.hn",
        ],
        &library,
    );
    let path = library.to_str().unwrap();
    let text = packet(&["-I", path], &[]);
    // `Father` is only an alias of the restricted sense.
    assert!(!text.contains("Disputation"));
    assert!(text.contains("  subject Euthydemus.Terms.the_dog: Std.Kinds.Creature\n"));
    for hidden in [
        path,
        "Euthydemus.Dog",
        "YourFather",
        "your_father",
        "ergo, he is your father",
        "You say that you have a dog.",
    ] {
        assert!(!text.contains(hidden), "{hidden}");
    }
}

#[test]
fn the_packet_has_no_path_and_no_other_passage() {
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let absolute = packet(&["-I", library.to_str().unwrap()], &[]);
    assert_eq!(absolute, EXPECTED);
    let bare = packet(&[], &[]);
    assert!(bare.contains("None were supplied."));
    assert!(!bare.contains("-I LIBRARY"));
    assert!(!bare.contains("Std."));
    for text in [EXPECTED, &bare] {
        for other in ["fixtures", "Socrates", "Epictetus", "Aristotle", "terrible"] {
            assert!(!text.contains(other), "{other}");
        }
    }
}

#[test]
fn the_grammar_is_the_one_documented() {
    assert_eq!(blocks(EXPECTED, "ebnf"), blocks(REFERENCE, "ebnf"));
}

#[test]
fn an_error_prints_no_packet() {
    let faulty = directory("faulty");
    fs::write(
        faulty.join("Faulty.hn"),
        "typed module Faulty\ntype T\nprimitive P(x: U)\n",
    )
    .unwrap();
    for (args, code, message) in [
        (
            &["--hermeneutic", "classical", "-I", faulty.to_str().unwrap()][..],
            1,
            "Faulty:3:1: unbound_name: ",
        ),
        (
            &["--hermeneutic", "classical", "-I", "missing"],
            2,
            "cannot read missing: ",
        ),
        (
            &["--hermeneutic", "orpheus"],
            2,
            "unknown calculus `orpheus` (known: classical)",
        ),
        (
            &["--hermeneutic", "classical", "--disable-rule", "orElim"],
            2,
            "hermeneutic `classical` has no rule `orElim` (rules: andIntro, ",
        ),
        (&[], 2, "--hermeneutic is required"),
    ] {
        let (actual, out, err) = run(&[&["packet", "--typed"], args].concat());
        assert_eq!((actual, out.as_str()), (code, ""), "{args:?}: {err}");
        assert!(err.contains(message), "{args:?}: {err}");
    }
}
