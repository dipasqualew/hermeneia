//! A successful report describes the reading that was used, so that each judgement can be traced to
//! its rule (E3-03).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const GLANCE: &str = "fixtures/backward-glance/program.hn";
const MALFORMED: &str = "fixtures/backward-glance/malformed.hn";
const ORPHEUS_FILE: &str = "library/Readings.Orpheus.hn";
const CONTROL: [&str; 2] = ["--disable-rule", "return_condition"];

/// Compiles `program` from the root of the repository. Returns the exit code and stdout.
fn compile(program: &str, reading: &str, options: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["compile", program, "--hermeneutic", reading])
        .args(options)
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

fn report(program: &str, reading: &str, options: &[&str]) -> Value {
    let (code, out) = compile(program, reading, options);
    assert_eq!(code, Some(0), "{out}");
    serde_json::from_str(&out).unwrap()
}

/// Writes modules to a directory of their own, and returns the path of the last one.
fn modules(directory: &str, sources: &[(&str, &str)]) -> String {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(directory);
    fs::create_dir_all(&root).unwrap();
    let mut entry = String::new();
    for (name, body) in sources {
        let path = root.join(format!("{name}.hn"));
        fs::write(&path, format!("module {name}\n{body}")).unwrap();
        path.to_str().unwrap().clone_into(&mut entry);
    }
    entry
}

fn names(list: &Value) -> Vec<&str> {
    let items = list.as_array().unwrap().iter();
    items.map(|item| item["name"].as_str().unwrap()).collect()
}

#[test]
fn the_name_and_the_file_give_identical_output() {
    for options in [&[][..], &CONTROL] {
        let by_name = compile(GLANCE, "orpheus", options);
        assert_eq!(by_name, compile(GLANCE, ORPHEUS_FILE, options));
        assert_eq!(by_name, compile(GLANCE, "orpheus", options));

        let root = env!("CARGO_MANIFEST_DIR");
        let absolute = format!("{root}/{ORPHEUS_FILE}");
        assert_eq!(by_name, compile(GLANCE, &absolute, options));
        assert!(!by_name.1.contains(root));
    }
}

#[test]
fn the_return_rule_is_traced_to_the_module_that_declares_it() {
    let report = report(GLANCE, "orpheus", &[]);
    let args = json!([{ "variable": "x" }, { "variable": "y" }]);
    assert_eq!(report["hermeneutic"]["module"], "Readings.Orpheus");
    assert_eq!(
        report["hermeneutic"]["imports"],
        json!(["Stories.BackwardGlance"])
    );
    assert_eq!(
        report["hermeneutic"]["rules"],
        json!([{
            "name": "return_condition",
            "module": "Stories.BackwardGlance",
            "active": true,
            "kind": "narrative_consequence",
            "premise": { "predicate": "looks_back_before_daylight", "args": args },
            "conclusion": { "predicate": "loses_again", "args": args },
            "gloss": "Looking back at the person being rescued before reaching daylight causes \
                      the rescuer to lose that person again.",
        }])
    );
}

#[test]
fn every_licensed_relationship_names_exactly_one_active_rule() {
    let icarus = "fixtures/icarus/program.hn";
    let climb = "fixtures/three-readings/program.hn";
    let motive = "fixtures/three-readings/Readings.Motive.hn";
    for (program, reading, options) in [
        (GLANCE, "orpheus", &[][..]),
        (icarus, "fixtures/icarus/Readings.Icarus.hn", &[]),
        (icarus, "fixtures/icarus/Readings.Excess.hn", &[]),
        (climb, "fixtures/three-readings/Readings.Cause.hn", &[]),
        (climb, "fixtures/three-readings/Readings.Symbol.hn", &[]),
        (climb, motive, &[]),
        (climb, motive, &["--disable-rule", "need_to_see"]),
    ] {
        let report = report(program, reading, options);
        let rules = report["hermeneutic"]["rules"].as_array().unwrap();
        let mut licensed = 0;
        for relationship in report["relationships"].as_array().unwrap() {
            if relationship["rule"].is_null() {
                continue;
            }
            licensed += 1;
            let named: Vec<_> = rules
                .iter()
                .filter(|rule| rule["name"] == relationship["rule"])
                .collect();
            assert_eq!(named.len(), 1, "{reading}: {relationship}");
            assert_eq!(named[0]["active"], true, "{reading}: {relationship}");
            assert_eq!(named[0]["kind"], relationship["kind"], "{reading}");
        }
        assert!(licensed > 0, "{reading} licenses nothing");
    }
}

#[test]
fn the_control_changes_only_the_setting_and_the_licensed_move() {
    let reference = report(GLANCE, "orpheus", &[]);
    let control = report(GLANCE, "orpheus", &CONTROL);
    let relationships = control["relationships"].as_array().unwrap();
    assert!(relationships.iter().all(|r| r["rule"].is_null()));

    let mut expected = reference;
    expected["hermeneutic"]["rules"][0]["active"] = json!(false);
    expected["hermeneutic"]["disabled_rules"] = json!(["return_condition"]);
    expected["relationships"] = control["relationships"].clone();
    assert_eq!(control, expected);

    // Naming the rule twice does not list it twice.
    let twice = [CONTROL, CONTROL].concat();
    assert_eq!(report(GLANCE, "orpheus", &twice), control);
}

#[test]
fn only_selected_narrative_rules_are_described() {
    let story = "\
primitive looks_back_before_daylight(who, whom)
primitive loses_again(who, whom)
rule consequence idle(x, y): looks_back_before_daylight(x, y) => loses_again(x, y)
rule consequence last(x, y): loses_again(x, y) => looks_back_before_daylight(x, y)
rule consequence chosen(x, y): looks_back_before_daylight(x, y) => loses_again(x, y)
assumption Formal(x, y): looks_back_before_daylight(x, y) => loses_again(x, y)";
    let entry = "\
import Story
reading selective 3
primitive waits(who)
enable chosen
enable Formal
enable last";
    let path = modules("selective", &[("Story", story), ("Entry", entry)]);
    let control = report(GLANCE, &path, &["--disable-rule", "last"]);
    let reading = &control["hermeneutic"];

    // Dependency order, then declaration order, whatever the order of the `enable` lines.
    assert_eq!(names(&reading["rules"]), ["last", "chosen"]);
    assert_eq!(reading["rules"][0]["active"], false);
    assert_eq!(reading["rules"][1]["active"], true);
    assert_eq!(reading["disabled_rules"], json!(["last"]));
    assert_eq!(
        names(&reading["vocabulary"]),
        ["looks_back_before_daylight", "loses_again", "waits"]
    );
    assert_eq!(
        reading["vocabulary"][2],
        json!({ "name": "waits", "module": "Entry", "arity": 1, "roles": ["who"], "gloss": null })
    );
    assert_eq!(reading["description"], Value::Null);
    assert_eq!(reading["rules"][1]["gloss"], Value::Null);
    assert_eq!(control["relationships"][0]["rule"], "chosen");

    // The assumption stays enabled, but it is formal and gives the narration no warrant.
    let formal = report(GLANCE, &path, &["--disable-rule", "chosen"]);
    assert_eq!(names(&formal["hermeneutic"]["rules"]), ["last", "chosen"]);
    assert_eq!(
        formal["relationships"][0]["kind"],
        json!("hermeneutical_leap")
    );
}

#[test]
fn a_program_that_is_not_compiled_has_only_the_identity_of_the_reading() {
    let mismatch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("description-mismatch.hn");
    fs::write(&mismatch, "hermeneutic orpheus 2\n").unwrap();
    for (program, status) in [
        (MALFORMED, "syntax_error"),
        (mismatch.to_str().unwrap(), "hermeneutic_mismatch"),
    ] {
        let (code, out) = compile(program, "orpheus", &CONTROL);
        let report: Value = serde_json::from_str(&out).unwrap();
        assert_eq!((code, &report["status"]), (Some(1), &json!(status)));
        let keys: BTreeSet<_> = report["hermeneutic"].as_object().unwrap().keys().collect();
        assert!(keys.into_iter().eq(["disabled_rules", "id", "version"]));
    }
}
