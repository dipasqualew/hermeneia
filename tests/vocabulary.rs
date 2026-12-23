//! Looks up the shared vocabulary, and reuses it across files (E14-03).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const LIBRARY: &str = "library";
const DOG: &str = "fixtures/euthydemus";
const HOUSEHOLD: &str = "fixtures/vocabulary";
const EVERYWHERE: [&str; 3] = [LIBRARY, DOG, HOUSEHOLD];

const OWNS: &str = "Std.Ownership.Owns";
const FATHER_OF: &str = "Std.Kinship.FatherOf";

fn hermeneia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

/// The JSON of a lookup, and the messages for people.
fn look_up(words: &str, directories: &[&str], code: i32) -> (Value, String) {
    let mut args = vec!["vocabulary", words, "--json"];
    for directory in directories {
        args.extend(["-I", directory]);
    }
    let output = hermeneia(&args);
    let messages = text(output.stderr);
    assert_eq!(output.status.code(), Some(code), "{words}: {messages}");
    (serde_json::from_slice(&output.stdout).unwrap(), messages)
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn ids(found: &Value) -> Vec<&str> {
    let senses = array(&found["senses"]).iter();
    senses.map(|s| s["id"].as_str().unwrap()).collect()
}

/// The one sense with this full name.
fn sense(id: &str) -> Value {
    let (found, _) = look_up(id, &EVERYWHERE, 0);
    assert_eq!(ids(&found), [id]);
    found["senses"][0].clone()
}

fn used_by<'a>(sense: &'a Value, name: &str) -> &'a Value {
    let mut uses = array(&sense["uses"]).iter();
    uses.find(|u| u["by"] == name)
        .unwrap_or_else(|| panic!("{name} is not a use"))
}

/// A folder with these files.
fn folder(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("vocabulary")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for (name, content) in files {
        fs::write(dir.join(name), content).unwrap();
    }
    dir
}

/// A copy of the household modules, with one passage of one of them replaced.
fn altered(test: &str, file: &str, from: &str, to: &str) -> PathBuf {
    let dir = folder(test, &[]);
    for entry in fs::read_dir(HOUSEHOLD).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "hn") {
            fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap();
        }
    }
    let original = fs::read_to_string(dir.join(file)).unwrap();
    assert_eq!(original.matches(from).count(), 1, "{from}");
    fs::write(dir.join(file), original.replace(from, to)).unwrap();
    dir.join(file)
}

fn run(command: &str, entry: &Path, library: &str, code: i32) -> (Value, String) {
    let output = hermeneia(&[command, entry.to_str().unwrap(), "-I", library]);
    let messages = text(output.stderr);
    assert_eq!(output.status.code(), Some(code), "{messages}");
    (serde_json::from_slice(&output.stdout).unwrap(), messages)
}

#[test]
fn both_senses_of_the_possessive_are_found_by_what_they_mean() {
    let (found, messages) = look_up("possessive", &EVERYWHERE, 0);
    assert_eq!(messages, "");
    assert_eq!(found["status"], "ok");
    assert_eq!(ids(&found), [FATHER_OF, OWNS]);

    let output = hermeneia(&["vocabulary", "possessive", "of", "PROPERTY", "-I", LIBRARY]);
    let shown = text(output.stdout);
    assert!(shown.starts_with(&format!("primitive {OWNS}(owner: Std.Kinds.Creature, ")));
    assert!(!shown.contains(FATHER_OF));
}

#[test]
fn a_shared_sense_lists_its_uses_in_both_works() {
    let kinship = sense(FATHER_OF);
    assert_eq!(kinship["role"], "primitive");
    assert_eq!(kinship["module"], "Std.Kinship");
    assert_eq!(kinship["depends_on"], json!(["Std.Kinds.Creature"]));
    assert_eq!(kinship["permitted_under"], Value::Null);

    let direct = used_by(&kinship, "Euthydemus.Dog.your_father");
    assert_eq!(direct["words"], json!(["ergo, he is your father"]));
    assert!(direct.get("through").is_none());
    let traced = used_by(&kinship, "Euthydemus.Dog.a_father_and_yours");
    assert_eq!(traced["through"], "Std.Kinship.IsAFather");
    let other_work = used_by(&kinship, "Household.has_a_son");
    assert_eq!(other_work["through"], "Household.Family.Has");

    let ownership = sense(OWNS);
    let yours = used_by(&ownership, "Euthydemus.Dog.dog_is_yours");
    assert_eq!(yours["words"][0], "And is he not yours?");
    used_by(&ownership, "Household.owner_and_father");
    assert!(!ownership.to_string().contains("your_father"));
}

#[test]
fn a_definition_shows_what_it_stands_for() {
    let has = sense("Household.Family.Has");
    assert_eq!(has["role"], "definition");
    assert_eq!(has["definition"], format!("{FATHER_OF}(who, whom)"));
    assert_eq!(has["depends_on"], json!(["Std.Kinds.Creature", FATHER_OF]));

    let dog = sense("Euthydemus.Terms.the_dog");
    assert_eq!(
        dog["signature"],
        "Euthydemus.Terms.the_dog: Std.Kinds.Creature"
    );
    assert_eq!(dog["sources"][0]["words"], "You say that you have a dog.");
}

/// A sense that has the name comes first, and hides none of the others.
#[test]
fn a_name_does_not_hide_other_senses() {
    let (found, _) = look_up("father", &EVERYWHERE, 0);
    let found = ids(&found);
    assert_eq!(found[0], "Disputation.Terms.Father");
    assert!(found.contains(&FATHER_OF));

    let (found, _) = look_up("has", &[LIBRARY, HOUSEHOLD], 0);
    let both = ["Household.Family.Has", "Household.Property.Has"];
    assert_eq!(ids(&found)[..2], both);
}

#[test]
fn one_faulty_module_does_not_hide_the_rest() {
    let good = "typed module Good\ntype T\nprimitive P(x: T)";
    let dir = folder(
        "faulty",
        &[
            ("Good.hn", good),
            ("Copy.hn", good),
            (
                "Broken.hn",
                "typed module Broken\nimport Good\nsubject s: U",
            ),
            ("After.hn", "typed module After\nimport Broken\ntype V"),
            ("Untyped.hn", "module Untyped"),
        ],
    );
    let (found, messages) = look_up("", &[dir.to_str().unwrap()], 1);
    assert_eq!(found["status"], "incomplete");
    assert_eq!(ids(&found), ["Good.T", "Good.P"]);
    let faults = array(&found["diagnostics"]).iter();
    let codes: Vec<_> = faults.map(|d| d["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["duplicate_module", "unbound_name"]);
    assert!(messages.contains("Broken:3:1: unbound_name"), "{messages}");

    let (_, messages) = look_up("zebra", &[LIBRARY], 0);
    assert_eq!(messages, "nothing matches: zebra\n");
    assert_eq!(hermeneia(&["vocabulary", "P"]).status.code(), Some(2));
    let missing = hermeneia(&["vocabulary", "P", "-I", "no-such-folder"]);
    assert_eq!(missing.status.code(), Some(2));
}

#[test]
fn a_new_sense_is_reused_and_expanded() {
    let entry = Path::new(HOUSEHOLD).join("Household.hn");
    let (report, _) = run("verify", &entry, LIBRARY, 0);
    let m = &report["moves"][0];
    assert_eq!(m["outcome"], "verified");
    assert_eq!(
        m["evidence"][0]["definitions"],
        json!([
            "Household.Family.Has",
            "Household.Property.Has",
            "Std.Kinship.IsAFather"
        ])
    );
}

#[test]
fn an_ambiguous_name_lists_the_senses_to_choose_from() {
    let from = "Household.Property.Has(odysseus, argos)";
    let entry = altered("ambiguous", "Household.hn", from, "Has(odysseus, argos)");
    let (failed, messages) = run("resolve", &entry, LIBRARY, 1);
    assert_eq!(failed["diagnostics"][0]["code"], "ambiguous_name");
    let choice = "qualify Has: Household.Property.Has or Household.Family.Has";
    assert!(messages.contains(choice), "{messages}");
}

#[test]
fn a_restricted_sense_is_refused_by_any_name() {
    let restricted = "Disputation.Terms.PassesForFatherOf";
    let alias = sense("Disputation.Terms.Father");
    assert_eq!(alias["permitted_under"], json!(["dialectical"]));
    assert_eq!(alias["restricted_by"], json!([restricted]));
    let original = sense(restricted);
    used_by(&original, "Smuggled.argos_is_his_father");

    let written = "claim argos_is_his_father: Disputation.Terms.Father(";
    let local = "define Dad(x: Std.Kinds.Creature, y: Std.Kinds.Creature) := Father(x, y)\n";
    for (test, line) in [
        ("alias", "claim c: Father(".to_owned()),
        ("full-alias", written.to_owned()),
        ("sense", "claim c: PassesForFatherOf(".to_owned()),
        ("full-sense", format!("claim c: {restricted}(")),
        (
            "new-alias",
            format!("import Std.Kinds\n{local}claim c: Smuggled.Dad("),
        ),
    ] {
        let entry = altered(test, "Smuggled.hn", written, &line);
        for command in ["resolve", "verify"] {
            let (failed, messages) = run(command, &entry, LIBRARY, 1);
            let code = &failed["diagnostics"][0]["code"];
            assert_eq!(code, "restricted_sense", "{test}: {messages}");
            assert!(failed.get("moves").is_none());
        }
    }
}

/// A library that selects rules itself still enables none for the entry.
#[test]
fn importing_vocabulary_enables_no_rule() {
    let entry = altered("no-rule", "Household.hn", "enable andIntro\n", "");
    let library = folder("selecting", &[]);
    for file in ["Std.Kinds.hn", "Std.Ownership.hn", "Std.Kinship.hn"] {
        let mut module = fs::read_to_string(Path::new(LIBRARY).join(file)).unwrap();
        module += "\nhermeneutic classical\nenable andIntro\n";
        fs::write(library.join(file), module).unwrap();
    }
    for library in [LIBRARY, library.to_str().unwrap()] {
        let (report, _) = run("verify", &entry, library, 0);
        assert_eq!(report["enabled_rules"], json!(["someIntro"]));
        let m = &report["moves"][0];
        assert_eq!(m["outcome"], "rejected_step");
        assert_eq!(m["evidence"][0]["problem"]["code"], "rule_not_enabled");
    }
}

/// Premises stay with the work, and so do the editions that they quote.
#[test]
fn the_typed_library_holds_only_vocabulary() {
    let mut modules = 0;
    for entry in fs::read_dir(LIBRARY).unwrap() {
        let module = fs::read_to_string(entry.unwrap().path()).unwrap();
        if !module.starts_with("typed module ") {
            continue;
        }
        modules += 1;
        for line in module.lines().filter(|line| !line.is_empty()) {
            let word = line.split_whitespace().next().unwrap();
            let allowed = ["typed", "import", "type", "primitive", "define", "note"];
            assert!(allowed.contains(&word), "{line}");
        }
    }
    assert_eq!(modules, 3);
}
