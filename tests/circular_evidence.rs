//! Circular evidence is rejected, and everything independent of it is still checked (E9-08).
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{fs, iter};

use serde_json::{Value, json};

const FIXTURES: &str = "fixtures/circular-evidence";

fn hermeneia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap()
}

/// The report and the messages for people. Every run is repeated.
fn check(path: &Path, code: i32) -> (Value, String) {
    let path = path.to_str().unwrap();
    let output = hermeneia(&["check", path, "-I", FIXTURES]);
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(code), "{path}: {messages}");
    let again = hermeneia(&["check", path, "-I", FIXTURES]);
    assert_eq!(output.stdout, again.stdout, "{path}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let status = if code == 0 {
        "compiled"
    } else {
        "declaration_error"
    };
    assert_eq!(report["status"], status, "{path}");
    (report, messages)
}

fn fixture(entry: &str, code: i32) -> (Value, String) {
    check(&Path::new(FIXTURES).join(format!("{entry}.hn")), code)
}

/// Writes modules to a directory of their own and checks the first of them.
fn written(test: &str, modules: &[&str], code: i32) -> (Value, String) {
    let dir: PathBuf = [env!("CARGO_TARGET_TMPDIR"), "circular", test]
        .iter()
        .collect();
    fs::create_dir_all(&dir).unwrap();
    let path = |text: &str| {
        let name = text.lines().next().unwrap().strip_prefix("module ");
        dir.join(format!("{}.hn", name.unwrap()))
    };
    for text in modules {
        fs::write(path(text), text).unwrap();
    }
    check(&path(modules[0]), code)
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn claims(report: &Value) -> BTreeMap<&str, &Value> {
    array(&report["claims"])
        .iter()
        .map(|c| (c["claim"].as_str().unwrap(), c))
        .collect()
}

fn outcomes(report: &Value) -> BTreeMap<&str, &str> {
    claims(report)
        .into_iter()
        .map(|(name, c)| (name, c["outcome"].as_str().unwrap()))
        .collect()
}

/// The outcomes of the claims in `module`, without its name.
fn own<'a>(report: &'a Value, module: &str) -> Vec<(&'a str, &'a str)> {
    let local = |name: &'a str| name.strip_prefix(module)?.strip_prefix('.');
    outcomes(report)
        .into_iter()
        .filter_map(|(name, outcome)| Some((local(name)?, outcome)))
        .collect()
}

/// Code, module and line of each diagnostic.
fn places(diagnostics: &Value) -> Vec<(&str, &str, u64)> {
    array(diagnostics)
        .iter()
        .map(|d| {
            (
                d["code"].as_str().unwrap(),
                d["module"].as_str().unwrap(),
                d["span"]["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

const CIRCULAR: [&str; 4] = [
    "SelfReference",
    "MutualClaims",
    "CircularDefinitions",
    "CircularImports",
];

#[test]
fn independent_claims_are_assessed_as_in_the_acyclic_control() {
    let (control, messages) = fixture("Acyclic", 0);
    assert_eq!(messages, "");
    assert!(control.get("diagnostics").is_none());
    let expected = claims(&control);
    assert_eq!(expected.len(), 3);
    assert_eq!(
        expected["Rumour.Witness.Listener"]["outcome"],
        "hermeneutical_leap"
    );
    for entry in CIRCULAR {
        let (report, _) = fixture(entry, 1);
        let found = claims(&report);
        for (name, claim) in &expected {
            assert_eq!(found[name], *claim, "{entry}");
        }
        // The control has the only honest leap. Rejected evidence never makes another.
        for (name, claim) in found {
            if claim["outcome"] == "hermeneutical_leap" {
                assert_eq!(name, "Rumour.Witness.Listener", "{entry}");
            }
        }
    }
}

#[test]
fn a_self_reference_leaves_the_other_demonstration_standing() {
    let (report, messages) = fixture("SelfReference", 1);
    assert_eq!(
        messages.trim(),
        "SelfReference:10:3: circular_justification: \
         SelfReference.P1_dem1 -> SelfReference.P1_dem1"
    );
    assert_eq!(
        own(&report, "SelfReference"),
        [
            ("P1_dem1", "indeterminate"),
            ("P1_dem2", "verified"),
            ("UsesFirst", "conditional"),
            ("UsesSecond", "verified"),
        ]
    );
    assert_eq!(
        report["propositions"][0]["demonstrations"],
        json!(["SelfReference.P1_dem1", "SelfReference.P1_dem2"])
    );
    let claims = claims(&report);
    let circular = claims["SelfReference.P1_dem1"];
    assert_eq!(circular["warrants"], json!([]));
    assert_eq!(
        places(&circular["diagnostics"]),
        [("rejected_evidence", "SelfReference", 10)]
    );
    assert_eq!(
        claims["SelfReference.UsesFirst"]["facts"][1]["rests_on"]["unresolved"],
        json!(["SelfReference.P1_dem1"])
    );
}

#[test]
fn mutual_claims_support_each_other_in_neither_direction() {
    let (report, _) = fixture("MutualClaims", 1);
    assert_eq!(
        places(&report["diagnostics"]),
        [
            ("circular_justification", "MutualClaims", 7),
            ("circular_justification", "MutualClaims", 16),
        ]
    );
    assert_eq!(
        report["diagnostics"][0]["message"],
        "MutualClaims.Baker -> MutualClaims.Miller -> MutualClaims.Baker"
    );
    let rejected: Vec<_> = array(&report["diagnostics"][0]["rejected"])
        .iter()
        .map(|link| (&link["from"], &link["to"], &link["span"]["line"]))
        .collect();
    let (baker, miller) = (json!("MutualClaims.Baker"), json!("MutualClaims.Miller"));
    assert_eq!(
        rejected,
        [(&baker, &miller, &json!(7)), (&miller, &baker, &json!(9))]
    );
    assert_eq!(
        own(&report, "MutualClaims"),
        [
            ("Baker", "indeterminate"),
            ("Captain", "verified"),
            ("Gossip", "conditional"),
            ("Guard", "verified"),
            ("Miller", "indeterminate"),
            ("Porter", "indeterminate"),
        ]
    );
    // The rejected step stays visible beside the support that verifies the claim.
    let guard = claims(&report)["MutualClaims.Guard"];
    assert_eq!(guard["facts"].as_array().unwrap().len(), 2);
    assert_eq!(guard["facts"][1]["declaration"], "Rumour.Grounds.Sight");
    assert_eq!(
        places(&guard["diagnostics"]),
        [("rejected_evidence", "MutualClaims", 16)]
    );
}

#[test]
fn nothing_can_rest_on_a_circular_definition() {
    let (report, _) = fixture("CircularDefinitions", 1);
    let entry = "CircularDefinitions";
    assert_eq!(
        places(&report["diagnostics"]),
        [
            ("circular_justification", entry, 7),
            ("rejected_evidence", entry, 9),
            ("rejected_evidence", entry, 11),
        ]
    );
    assert_eq!(
        report["enabled_assumptions"],
        json!(["Rumour.Grounds.Sight"])
    );
    assert_eq!(
        own(&report, entry),
        [
            ("States", "indeterminate"),
            ("Tries", "indeterminate"),
            ("Unfolds", "indeterminate"),
        ]
    );
    for (name, line) in [("Unfolds", 13), ("States", 15), ("Tries", 19)] {
        let claim = claims(&report)[format!("{entry}.{name}").as_str()];
        assert_eq!(claim["warrants"], json!([]));
        assert_eq!(
            places(&claim["diagnostics"]),
            [("rejected_evidence", entry, line)]
        );
    }
}

#[test]
fn a_circular_import_carries_no_support() {
    let (report, _) = fixture("CircularImports", 1);
    let loops = &report["diagnostics"];
    assert_eq!(places(loops), [("circular_import", "Rumour.East", 2)]);
    assert_eq!(
        loops[0]["message"],
        "Rumour.East -> Rumour.West -> Rumour.East"
    );
    assert_eq!(
        own(&report, "Rumour.East"),
        [("Bystander", "verified"), ("Eastern", "indeterminate")]
    );
    assert_eq!(
        own(&report, "Rumour.West"),
        [("Cites", "verified"), ("Western", "verified")]
    );
    assert_eq!(
        own(&report, "CircularImports"),
        [("Reuses", "verified"), ("Waits", "conditional")]
    );
    let claims = claims(&report);
    let western = claims["Rumour.West.Western"];
    assert_eq!(western["warrants"], json!([1]));
    assert_eq!(
        places(&western["diagnostics"]),
        [("rejected_evidence", "Rumour.West", 6)]
    );
    assert_eq!(claims["Rumour.West.Cites"]["diagnostics"], json!([]));
}

#[test]
fn circular_citations_are_allowed_and_support_nothing() {
    let (report, messages) = fixture("CircularCitations", 0);
    assert_eq!(messages, "");
    assert!(report.get("diagnostics").is_none());
    assert_eq!(
        own(&report, "CircularCitations"),
        [("First", "verified"), ("Second", "hermeneutical_leap")]
    );
}

#[test]
fn the_order_of_branches_does_not_change_what_survives() {
    for entry in CIRCULAR {
        let source = fs::read_to_string(format!("{FIXTURES}/{entry}.hn")).unwrap();
        let (header, body) = source.split_once('\n').unwrap();
        let (imports, rest): (Vec<_>, Vec<_>) =
            body.lines().partition(|line| line.starts_with("import "));
        let reversed: Vec<_> = iter::once(header)
            .chain(imports.into_iter().rev())
            .chain(rest)
            .collect();
        assert_ne!(reversed.join("\n"), source.trim_end());
        let (original, _) = fixture(entry, 1);
        let (report, _) = written("reversed", &[&reversed.join("\n")], 1);
        assert_eq!(claims(&report), claims(&original), "{entry}");
    }

    // The same for the claims of one module, around a cycle and in it.
    let blocks = [
        "claim Before(p, e): Saw(p, e) => Believes(p, e)\n  apply Sight from Saw(p, e)",
        "claim One(p, e): Saw(p, e) => Believes(p, e)\n  apply Two from Saw(p, e)\n  \
         apply Sight from Saw(p, e)",
        "claim Two(p, e): Saw(p, e) => Believes(p, e)\n  apply One from Saw(p, e)",
        "claim After(p, e): Saw(p, e) => Believes(p, e)\n  apply Sight from Saw(p, e)",
    ];
    let text = |blocks: Vec<&str>| {
        let head = "module Order\nimport Rumour.Grounds\nenable Sight\n";
        head.to_owned() + &blocks.join("\n")
    };
    let (forward, _) = written("order", &[&text(blocks.to_vec())], 1);
    let (backward, _) = written("order", &[&text(blocks.into_iter().rev().collect())], 1);
    assert_eq!(outcomes(&forward), outcomes(&backward));
    assert_eq!(
        own(&forward, "Order"),
        [
            ("After", "verified"),
            ("Before", "verified"),
            ("One", "verified"),
            ("Two", "indeterminate"),
        ]
    );
}

#[test]
fn a_selection_through_a_circular_import_is_not_active() {
    let (report, _) = written(
        "selection",
        &[
            "module Entry\nimport Principles\nimport Rumour.Grounds\nenable Trust\n\
             claim C(p, e): Told(p, e) => Believes(p, e)\n  apply * from Told(p, e)",
            "module Principles\nimport Entry\nimport Rumour.Grounds\n\
             assumption Trust(p, e): Told(p, e) => Believes(p, e)",
        ],
        1,
    );
    assert_eq!(report["enabled_assumptions"], json!([]));
    assert_eq!(
        places(&report["diagnostics"]),
        [
            ("circular_import", "Entry", 2),
            ("rejected_evidence", "Entry", 4),
        ]
    );
    let claim = &report["claims"][0];
    assert_eq!(claim["outcome"], "indeterminate");
    assert_eq!(
        places(&claim["diagnostics"]),
        [("rejected_evidence", "Entry", 6)]
    );
}

#[test]
fn vocabulary_from_a_circular_import_cannot_state_a_claim() {
    let (report, _) = written(
        "vocabulary",
        &[
            "module Words\nimport Claims\nprimitive P(x)\nclaim Kept(x): P(x) => P(x)",
            "module Claims\nimport Words\nclaim Stated(x): P(x) => P(x)",
        ],
        1,
    );
    let claims = claims(&report);
    assert_eq!(claims["Words.Kept"]["outcome"], "verified");
    let stated = claims["Claims.Stated"];
    assert_eq!(stated["outcome"], "indeterminate");
    assert_eq!(
        (&stated["facts"], &stated["warrants"]),
        (&json!([]), &json!([]))
    );
}

#[test]
fn a_module_that_imports_itself_keeps_its_own_claims() {
    let (report, _) = written(
        "itself",
        &["module Alone\nimport Alone\nprimitive P(x)\nclaim C(x): P(x) => P(x)"],
        1,
    );
    assert_eq!(report["diagnostics"][0]["message"], "Alone -> Alone");
    assert_eq!(report["claims"][0]["outcome"], "verified");
}

#[test]
fn joined_loops_are_one_diagnostic_with_every_rejected_link() {
    let claim = |name: &str, uses: &[&str]| {
        uses.iter()
            .fold(format!("claim {name}(x): P(x) => Q(x)\n"), |text, used| {
                text + &format!("  apply {used} from P(x)\n")
            })
    };
    let text = format!(
        "module Joined\nprimitive P(x)\nprimitive Q(x)\n{}{}{}",
        claim("A", &["B"]),
        claim("B", &["C", "A"]),
        claim("C", &["B"]),
    );
    let (report, _) = written("joined", &[&text], 1);
    let [found] = array(&report["diagnostics"]) else {
        panic!("one cycle: {}", report["diagnostics"]);
    };
    assert_eq!(found["message"], "Joined.A -> Joined.B -> Joined.A");
    assert_eq!(array(&found["rejected"]).len(), 4);
    assert!(outcomes(&report).values().all(|o| *o == "indeterminate"));
}

#[test]
fn a_partial_report_cannot_be_compared() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("partial.json");
    let path = path.to_str().unwrap();
    let entry = format!("{FIXTURES}/SelfReference.hn");
    let output = hermeneia(&["check", &entry, "-o", path]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(hermeneia(&["compare", path, path]).status.code(), Some(2));
}
