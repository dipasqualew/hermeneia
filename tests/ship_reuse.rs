//! The grounds that each account of the ship can reuse in later claims (E10-05).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

const PASSAGE: &str = include_str!("../fixtures/ship/passage.txt");
const README: &str = include_str!("../fixtures/ship/README.md");
const CLAIMS: &str = "Stories.Ship.Grounds";
const LEAP: &str = "hermeneutical_leap";
const WAIT: &str = "conditional";
const YES: &str = "verified";

const SERVICE_RULES: &[&str] = &["name_goes_with_work", "entry_is_kept"];
const MATERIAL_RULES: &[&str] = &["name_goes_with_timber"];
const SERVICE_PRINCIPLES: &[&str] = &[
    "UnbrokenServiceIsIdentity",
    "ServiceKeepsName",
    "EntryKeepsName",
    "SameShipSameVoyage",
    "SharedNameIsBorne",
];
const MATERIAL_PRINCIPLES: &[&str] = &[
    "TimberGoesWithPlanks",
    "TimberInPlaceIsIdentity",
    "SameShipSameVoyage",
    "SharedNameIsBorne",
];

/// The entries, in the order of the columns of `OUTCOMES`.
const ENTRIES: [&str; 4] = [
    "ServiceAccount",
    "MaterialAccount",
    "PrinciplesOnly",
    "RulesOnly",
];
const OUTCOMES: [(&str, [&str; 4]); 12] = [
    ("RepairedIsOriginal", [YES, LEAP, YES, LEAP]),
    ("RepairedIsNotOriginal", [LEAP; 4]),
    ("TimberOfOriginal", [LEAP, YES, YES, LEAP]),
    ("ReassembledIsOriginal", [LEAP, YES, YES, LEAP]),
    ("ReassembledIsNotOriginal", [LEAP; 4]),
    ("EntryAloneEqual", [LEAP; 4]),
    ("PositionsAloneEqual", [LEAP; 4]),
    ("RepairedIsReassembled", [LEAP; 4]),
    ("SailedInRepaired", [YES, WAIT, YES, LEAP]),
    ("SailedInReassembled", [WAIT, YES, YES, LEAP]),
    ("RepairedKeepsName", [YES, LEAP, YES, LEAP]),
    ("RepairedIsCalled", [YES, WAIT, YES, LEAP]),
];

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "", "{args:?}");
    assert_eq!(output.status.code(), Some(0), "{args:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn fixture(entry: &str) -> PathBuf {
    Path::new("fixtures/ship").join(format!("{entry}.hn"))
}

fn check(entry: &Path) -> Value {
    run(&["check", entry.to_str().unwrap(), "-I", "library"])
}

/// The moves that a rule licenses when `entry` is used as a reading.
fn licensed(entry: &Path) -> Vec<(String, String, String)> {
    let entry = entry.to_str().unwrap();
    let program = "fixtures/ship/program.hn";
    let report = run(&["compile", program, "--hermeneutic", entry, "-I", "library"]);
    let moves = array(&report["relationships"]).iter();
    moves
        .filter(|r| r["rule"].is_string())
        .map(|r| {
            let field = |name: &str| r[name].as_str().unwrap().to_owned();
            (field("from"), field("kind"), field("rule"))
        })
        .collect()
}

/// Writes an entry module that makes exactly the given selections, beside copies of its imports.
fn select(name: &str, extra: &str, enabled: &[&str]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ship-reuse-{name}"));
    fs::create_dir_all(&dir).unwrap();
    for module in [
        "Stories.Ship",
        "Stories.Ship.Grounds",
        "Stories.Ship.Identity",
        "Readings.Service",
        "Readings.Material",
        "Readings.Grounds",
    ] {
        fs::copy(fixture(module), dir.join(format!("{module}.hn"))).unwrap();
    }
    let mut text = format!(
        "module Selection\nimport Stories.Ship\nimport Stories.Ship.Grounds\n\
         import Readings.Service\nimport Readings.Material\nimport Readings.Grounds\n{extra}\
         reading selection 1\n"
    );
    for name in enabled {
        text.extend(["enable ", name, "\n"]);
    }
    let path = dir.join("Selection.hn");
    fs::write(&path, text).unwrap();
    path
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn local(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

fn claim<'a>(report: &'a Value, name: &str) -> &'a Value {
    let claims = array(&report["claims"]);
    claims.iter().find(|c| local(&c["claim"]) == name).unwrap()
}

fn outcomes(report: &Value) -> Vec<(&str, &str)> {
    let claims = array(&report["claims"]).iter();
    claims
        .map(|c| (local(&c["claim"]), c["outcome"].as_str().unwrap()))
        .collect()
}

fn fact<'a>(claim: &'a Value, id: &Value) -> &'a Value {
    &claim["facts"][usize::try_from(id.as_u64().unwrap()).unwrap()]
}

fn warrants(claim: &Value) -> Vec<&Value> {
    let ids = array(&claim["warrants"]).iter();
    ids.map(|id| fact(claim, id)).collect()
}

/// The predicates of the facts that a fact was derived from, one for each premise.
fn premises<'a>(claim: &'a Value, of: &Value) -> Vec<&'a str> {
    let groups = array(&of["inputs"]).iter();
    groups
        .map(|group| {
            assert_eq!(array(group).len(), 1);
            local(&fact(claim, &group[0])["result"]["predicate"])
        })
        .collect()
}

fn grounds(fact: &Value) -> (Vec<&str>, Vec<&str>) {
    let names = |field: &str| array(&fact["rests_on"][field]).iter().map(local).collect();
    (names("assumptions"), names("unresolved"))
}

#[test]
fn every_claim_has_its_documented_outcome_under_every_entry() {
    for (at, entry) in ENTRIES.iter().enumerate() {
        let report = check(&fixture(entry));
        let expected = OUTCOMES.map(|(name, row)| (name, row[at]));
        assert_eq!(outcomes(&report), expected, "{entry}");
        // Every step had its inputs, so what is missing is a principle.
        for claim in array(&report["claims"]) {
            assert_eq!(claim["diagnostics"], json!([]), "{entry}");
        }
    }
    for (name, row) in OUTCOMES {
        let row = format!("| `{name}` | {} |", row.join(" | ")).replace(LEAP, "leap");
        assert!(README.contains(&row), "the README has no row {row}");
    }
}

#[test]
fn each_account_supports_its_own_identity_claim_and_no_denial() {
    let service = check(&fixture("ServiceAccount"));
    let own = claim(&service, "RepairedIsOriginal");
    let [warrant] = warrants(own)[..] else {
        panic!("one warrant is expected");
    };
    assert_eq!(local(&warrant["declaration"]), "UnbrokenServiceIsIdentity");
    assert_eq!(premises(own, warrant), ["continues_service"]);

    let material = check(&fixture("MaterialAccount"));
    let own = claim(&material, "ReassembledIsOriginal");
    let [warrant] = warrants(own)[..] else {
        panic!("one warrant is expected");
    };
    assert_eq!(local(&warrant["declaration"]), "TimberInPlaceIsIdentity");
    assert_eq!(
        premises(own, warrant),
        ["has_timber_of", "restores_positions"]
    );
    assert_eq!(
        grounds(warrant),
        (
            vec!["TimberGoesWithPlanks", "TimberInPlaceIsIdentity"],
            vec![]
        )
    );

    for report in [&service, &material] {
        for claim in array(&report["claims"]) {
            for fact in array(&claim["facts"]) {
                assert_eq!(fact["result"]["negative"], false, "{}", claim["claim"]);
            }
        }
    }
}

#[test]
fn a_later_use_leads_to_the_principle_or_to_the_unresolved_claim() {
    let service = (
        "RepairedIsOriginal",
        vec!["UnbrokenServiceIsIdentity"],
        "SailedInRepaired",
    );
    let material = (
        "ReassembledIsOriginal",
        vec!["TimberGoesWithPlanks", "TimberInPlaceIsIdentity"],
        "SailedInReassembled",
    );
    for (entry, own, rival) in [
        ("ServiceAccount", &service, &material),
        ("MaterialAccount", &material, &service),
    ] {
        let report = check(&fixture(entry));
        for (identity, verified) in [(own, true), (rival, false)] {
            let later = claim(&report, identity.2);
            let [warrant] = warrants(later)[..] else {
                panic!("one warrant is expected");
            };
            assert_eq!(warrant["verified"], verified);
            assert_eq!(local(&warrant["declaration"]), "SameShipSameVoyage");
            assert_eq!(premises(later, warrant), ["Equal", "sails_home_in"]);
            let equality = fact(later, &warrant["inputs"][0][0]);
            assert_eq!(equality["via"], "claim");
            assert_eq!(local(&equality["declaration"]), identity.0);
            assert_eq!(equality["verified"], verified);
            let (mut assumptions, unresolved) = if verified {
                (identity.1.clone(), vec![])
            } else {
                (vec![], vec![identity.0])
            };
            assert_eq!(grounds(equality), (assumptions.clone(), unresolved.clone()));
            assumptions.insert(0, "SameShipSameVoyage");
            assert_eq!(grounds(warrant), (assumptions, unresolved));
        }
    }
}

#[test]
fn the_service_account_reuses_one_ground_of_the_name_for_identity_and_not_the_other() {
    let report = check(&fixture("ServiceAccount"));
    let name = claim(&report, "RepairedKeepsName");
    let routes: Vec<_> = warrants(name)
        .into_iter()
        .map(|w| (local(&w["declaration"]), premises(name, w)))
        .collect();
    assert_eq!(
        routes,
        [
            ("ServiceKeepsName", vec!["continues_service"]),
            ("EntryKeepsName", vec!["shares_entry"]),
        ]
    );
    let accepted = claim(&report, "RepairedIsOriginal");
    assert_eq!(
        premises(accepted, warrants(accepted)[0]),
        ["continues_service"]
    );
    // The entry gives the name here too, and nothing leads from it to identity.
    let rejected = claim(&report, "EntryAloneEqual");
    let results: Vec<_> = array(&rejected["facts"])
        .iter()
        .map(|f| local(&f["result"]["predicate"]))
        .collect();
    assert_eq!(results, ["shares_entry", "shares_name"]);
    assert_eq!(rejected["outcome"], LEAP);
}

#[test]
fn removing_either_ground_of_the_name_leaves_the_other_and_reaches_the_later_use() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ship-reuse-comparison");
    fs::create_dir_all(&dir).unwrap();
    let save = |name: &str, entry: &Path| {
        let path = dir.join(name);
        fs::write(&path, check(entry).to_string()).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let before = save("before.json", &fixture("NameByServiceAndEntry"));
    let by_entry = select("by-entry", "", &["EntryKeepsName", "SharedNameIsBorne"]);
    for (after, lost, lost_premise, kept, kept_premise) in [
        (
            fixture("NameByService"),
            "EntryKeepsName",
            "shares_entry",
            "ServiceKeepsName",
            "continues_service",
        ),
        (
            by_entry,
            "ServiceKeepsName",
            "continues_service",
            "EntryKeepsName",
            "shares_entry",
        ),
    ] {
        let after = save("after.json", &after);
        let comparison = run(&["compare", &before, &after]);
        let lost_name = format!("Readings.Grounds.{lost}");
        assert_eq!(
            comparison["commitments"],
            json!({"lost": [lost_name], "added": []})
        );
        let [name, later] = array(&comparison["claims"]) else {
            panic!("two claims are expected");
        };
        for claim in [name, later] {
            assert_eq!(claim["outcome"], json!({"before": YES, "after": YES}));
            assert_eq!(claim["because"], json!([lost_name]));
        }
        assert_eq!(local(&name["claim"]), "RepairedKeepsName");
        let [change] = array(&name["changes"]) else {
            panic!("one change is expected");
        };
        assert_eq!(change["change"], "lost");
        assert_eq!(local(&change["declaration"]), lost);
        let requires = |premise: &str| json!([format!("Stories.Ship.{premise}(later, earlier)")]);
        assert_eq!(change["requires"], requires(lost_premise));
        let [survivor] = array(&name["unchanged_warrants"]) else {
            panic!("one surviving warrant is expected");
        };
        assert_eq!(local(&survivor["declaration"]), kept);
        assert_eq!(survivor["requires"], requires(kept_premise));

        assert_eq!(local(&later["claim"]), "RepairedIsCalled");
        let changes: Vec<_> = array(&later["changes"])
            .iter()
            .map(|c| (c["change"].as_str().unwrap(), local(&c["declaration"])))
            .collect();
        assert_eq!(
            changes,
            [
                ("changed", "RepairedKeepsName"),
                ("changed", "SharedNameIsBorne")
            ]
        );
    }
}

#[test]
fn narrative_rules_and_formal_principles_vary_independently() {
    let rules = [
        ("no-rules", vec![]),
        ("service-rules", SERVICE_RULES.to_vec()),
        ("material-rules", MATERIAL_RULES.to_vec()),
        ("all-rules", [SERVICE_RULES, MATERIAL_RULES].concat()),
    ];
    let principles = [
        ("no-principles", &[][..]),
        ("service-principles", SERVICE_PRINCIPLES),
        ("material-principles", MATERIAL_PRINCIPLES),
    ];
    let mut moves_by_rules: Vec<Option<Vec<_>>> = vec![None; rules.len()];
    for (principle_set, assumptions) in principles {
        let mut claims: Option<Value> = None;
        for (at, (rule_set, narrative)) in rules.iter().enumerate() {
            let name = format!("{rule_set}-{principle_set}");
            let entry = select(&name, "", &[narrative, assumptions].concat());
            // The claims include every fact, warrant and ground.
            let report = check(&entry);
            let expected = claims.get_or_insert_with(|| report["claims"].clone());
            assert_eq!(report["claims"], *expected, "{name}");
            let moves = licensed(&entry);
            let used: Vec<_> = moves.iter().map(|(_, _, rule)| rule.as_str()).collect();
            assert_eq!(used, *narrative, "{name}");
            let expected = moves_by_rules[at].get_or_insert_with(|| moves.clone());
            assert_eq!(moves, *expected, "{name}");
        }
    }
}

#[test]
fn the_entries_license_the_moves_of_their_rules() {
    let by = |from: &str, kind: &str, rule: &str| (from.into(), kind.into(), rule.into());
    let service = vec![
        by("A9", "continuity_of_service", "name_goes_with_work"),
        by("A9", "continuity_of_record", "entry_is_kept"),
    ];
    let material = vec![by("A13", "continuity_of_material", "name_goes_with_timber")];
    let all = [service.clone(), material.clone()].concat();
    for (entry, expected) in ENTRIES.iter().zip([service, material, vec![], all]) {
        assert_eq!(licensed(&fixture(entry)), expected, "{entry}");
    }
}

#[test]
fn the_name_and_substitution_controls_hold_under_both_accounts() {
    let baseline = check(&fixture("Stories.Ship.Identity"));
    for (name, principles) in [
        ("service", SERVICE_PRINCIPLES),
        ("material", MATERIAL_PRINCIPLES),
    ] {
        let entry = select(
            &format!("identity-{name}"),
            "import Stories.Ship.Identity\n",
            principles,
        );
        let report = check(&entry);
        for (control, outcome) in outcomes(&baseline) {
            assert_eq!(claim(&report, control)["outcome"], outcome, "{control}");
        }
    }
}

#[test]
fn every_claim_quotes_the_passage_or_is_marked_as_hypothetical() {
    let report = check(&fixture("RulesOnly"));
    let modules = array(&report["library"]["modules"]);
    let module = modules.iter().find(|m| m["name"] == CLAIMS).unwrap();
    for (name, _) in OUTCOMES {
        let declarations = array(&module["declarations"]);
        let declaration = declarations
            .iter()
            .find(|d| local(&d["name"]) == name)
            .unwrap();
        let note = declaration["note"].as_str().unwrap();
        if let Some(source) = declaration["source"].as_str() {
            let (locator, words) = source.split_once(" — ").unwrap();
            let sentence = PASSAGE
                .lines()
                .find_map(|line| line.strip_prefix(&format!("[{locator}] ")))
                .unwrap();
            assert!(sentence.contains(words), "{source}");
        } else {
            assert!(note.starts_with("Hypothetical test."), "{note}");
        }
    }
}
