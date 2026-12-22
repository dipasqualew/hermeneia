//! What the ship and the *Ethics* share, and what they do not (E10-06).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const REVIEW: &str = include_str!("../docs/accounts.md");
const SHARED: &str = "Std.Identity";
const LEAP: &str = "hermeneutical_leap";
const YES: &str = "verified";

fn check_at(path: &Path) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["check", path.to_str().unwrap(), "-I", "library"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "", "{path:?}");
    assert_eq!(output.status.code(), Some(0), "{path:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The report for an entry such as `ethics/WithUnity`.
fn check(entry: &str) -> Value {
    check_at(&Path::new("fixtures").join(format!("{entry}.hn")))
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn local(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

fn claim<'a>(report: &'a Value, name: &str) -> &'a Value {
    let mut claims = array(&report["claims"]).iter();
    claims.find(|c| local(&c["claim"]) == name).unwrap()
}

fn module<'a>(report: &'a Value, name: &str) -> &'a Value {
    let mut modules = array(&report["library"]["modules"]).iter();
    modules.find(|m| m["name"] == name).unwrap()
}

fn modules(report: &Value) -> BTreeSet<&str> {
    let modules = array(&report["library"]["modules"]).iter();
    modules.map(|m| m["name"].as_str().unwrap()).collect()
}

/// The rows of the table with this heading row, without backticks around a whole cell.
fn table(headings: &str) -> Vec<Vec<&'static str>> {
    let (_, rest) = REVIEW.split_once(&format!("\n{headings}\n")).unwrap();
    rest.lines()
        .skip(1)
        .map_while(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| row.split(" | ").map(|c| c.trim_matches('`')).collect())
        .collect()
}

/// Every use in the review is a claim with that outcome and locator, which has the declaration in
/// one of its facts or as its target.
#[test]
fn each_shared_declaration_has_its_documented_uses_in_both_works() {
    let mut works = BTreeSet::new();
    for row in table("| Declaration | Text | Claim | Entry module | Outcome | Role in the claim |")
    {
        let [declaration, locator, name, entry, outcome, _] = row[..] else {
            panic!("{row:?}")
        };
        let report = check(entry);
        let claim = claim(&report, name);
        assert_eq!(claim["outcome"], outcome, "{name}");
        let predicate = json!(format!("{SHARED}.{declaration}"));
        let mut facts = array(&claim["facts"]).iter();
        assert!(
            claim["target"]["predicate"] == predicate
                || facts.any(|f| f["result"]["predicate"] == predicate),
            "{name} does not use {declaration}"
        );

        let (home, _) = claim["claim"].as_str().unwrap().rsplit_once('.').unwrap();
        let mut declarations = array(&module(&report, home)["declarations"]).iter();
        let declared = declarations.find(|d| d["name"] == claim["claim"]).unwrap();
        match declared["source"].as_str() {
            Some(source) => assert_eq!(source.split_once(" — ").unwrap().0, locator),
            None => assert_eq!(locator, "control", "{name}"),
        }
        works.insert((declaration, entry.split_once('/').unwrap().0));
    }
    let expected = [
        ("Distinct", "ethics"),
        ("Distinct", "ship"),
        ("Equal", "ethics"),
        ("Equal", "ship"),
    ];
    assert_eq!(works, BTreeSet::from(expected));
}

#[test]
fn both_works_load_the_same_module_and_nothing_else_in_common() {
    let ethics = check("ethics/WithUnity");
    for entry in ["PrinciplesOnly", "WithSubstitution", "WithAllParthood"] {
        let ship = check(&format!("ship/{entry}"));
        let (left, right) = (modules(&ethics), modules(&ship));
        let common: Vec<_> = left.intersection(&right).copied().collect();
        if entry == "WithAllParthood" {
            assert!(common.is_empty(), "{common:?}");
        } else {
            assert_eq!(common, [SHARED]);
            assert_eq!(module(&ethics, SHARED), module(&ship, SHARED));
        }
    }
    // It has vocabulary only, so there is nothing in it that an entry could enable.
    let shared = array(&module(&ethics, SHARED)["declarations"]).iter();
    let kinds: Vec<_> = shared
        .map(|d| (local(&d["name"]), d["role"].as_str().unwrap()))
        .collect();
    assert_eq!(kinds, [("Equal", "primitive"), ("Distinct", "definition")]);
}

#[test]
fn the_failed_analogies_have_their_documented_outcomes() {
    let report = check("ethics/Analogies");
    assert!(modules(&report).iter().all(|m| !m.contains("Ship")));
    let outcomes: Vec<_> = array(&report["claims"])
        .iter()
        .map(|c| (local(&c["claim"]), c["outcome"].as_str().unwrap()))
        .collect();
    assert_eq!(
        outcomes,
        [
            ("NoCauseToNoProduction", YES),
            ("NoProductionToNoCause", LEAP),
            ("CauseToProduction", LEAP),
            ("ProductionToCause", LEAP),
            ("PartNotFromWhole", YES),
            ("PartsInChain", LEAP),
        ]
    );
    let denied = claim(&report, "PartNotFromWhole");
    let warrant = usize::try_from(denied["warrants"][0].as_u64().unwrap()).unwrap();
    assert_eq!(
        denied["facts"][warrant]["rests_on"]["assumptions"],
        json!(["Readings.UnityBridges.FormedFromWhole"])
    );

    let ship = check("ship/WithAllParthood");
    let heading = "| Move | Parts of a ship, all principles | Causes and production, with *NoCauseNoProduction* |";
    let mut compared = 0;
    for row in table(heading) {
        for (cell, report) in [(row[1], &ship), (row[2], &report)] {
            if let Some((name, outcome)) = cell.split_once("`: ") {
                let expected = outcome.replace("leap", LEAP);
                assert_eq!(claim(report, name)["outcome"], expected, "{name}");
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 6);
}

/// One entry that selects the principles of both works gives each claim exactly what it had.
#[test]
fn the_principles_of_one_work_give_no_grounds_to_the_other() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("shared-library");
    fs::create_dir_all(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    for work in ["ethics", "ship"] {
        for file in fs::read_dir(root.join(work)).unwrap() {
            let file = file.unwrap();
            // The narration is not a module.
            if file.path().extension().is_some_and(|e| e == "hn") {
                fs::copy(file.path(), dir.join(file.file_name())).unwrap();
            }
        }
    }
    let entries = [
        "ethics/WithUnity",
        "ship/PrinciplesOnly",
        "ship/WithAllParthood",
        "ship/WithSubstitution",
    ];
    // The selections keep the order of their entries, because it is the order of the facts.
    let mut lines = vec!["import WithSubstitution".to_owned()];
    for entry in entries {
        let source = fs::read_to_string(root.join(format!("{entry}.hn"))).unwrap();
        for line in source.lines() {
            let selection = line.starts_with("import ") || line.starts_with("enable ");
            if selection && !lines.iter().any(|l| l == line) {
                lines.push(line.to_owned());
            }
        }
    }
    let (imports, enables): (Vec<_>, Vec<_>) =
        lines.into_iter().partition(|l| l.starts_with("import "));
    let text = [vec!["module BothWorks".to_owned()], imports, enables].concat();
    let path = dir.join("BothWorks.hn");
    fs::write(&path, text.join("\n") + "\n").unwrap();

    // Each claim is compared whole: outcome, facts, warrants, grounds and diagnostics.
    let both = check_at(&path);
    let mut compared = 0;
    let mut selected = BTreeSet::new();
    for entry in entries {
        let alone = check(entry);
        for expected in array(&alone["claims"]) {
            let mut found = array(&both["claims"]).iter();
            let found = found.find(|c| c["claim"] == expected["claim"]).unwrap();
            assert_eq!(found, expected);
            compared += 1;
        }
        let names = array(&alone["enabled_assumptions"]).iter();
        selected.extend(names.map(|n| n.as_str().unwrap().to_owned()));
    }
    assert_eq!(compared, array(&both["claims"]).len());
    assert_eq!(selected.len(), array(&both["enabled_assumptions"]).len());
}
