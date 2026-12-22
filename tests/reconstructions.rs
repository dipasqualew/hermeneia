//! Run the same executable against different module graphs.
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

fn check(path: &Path, code: i32) -> Value {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hermeneia"))
            .arg("check")
            .arg(path)
            .args(["-I", "library"])
            .output()
            .unwrap()
    };
    let result = run();
    assert_eq!(
        result.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, run().stdout);
    serde_json::from_slice(&result.stdout).unwrap()
}

fn ethics(name: &str) -> Value {
    check(&Path::new("fixtures/ethics").join(format!("{name}.hn")), 0)
}

fn propositions(report: &Value) -> &Value {
    report["library"]["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["name"] == "Ethics.I.Propositions")
        .unwrap()
}

#[test]
fn definitions_alone_then_priority_then_removal_and_reversal() {
    let base = ethics("Ethics.I.Propositions");
    let plus = ethics("WithPriority");
    let removed = ethics("RemovePriority");
    let reverse = ethics("Reverse");
    assert_eq!(propositions(&base), propositions(&plus));
    assert_eq!(propositions(&base), propositions(&removed));
    assert_eq!(
        propositions(&base)["declarations"][0]["cited_grounds"],
        json!([
            "Ethics.I.Definitions.Substance",
            "Ethics.I.Definitions.ModeOf"
        ])
    );
    let gap = &base["claims"][0];
    assert_eq!(gap["outcome"], "hermeneutical_leap");
    assert_eq!(removed["claims"], base["claims"]);
    assert_eq!(
        gap["facts"][2]["result"]["predicate"],
        "Ethics.I.Definitions.DependsOn"
    );
    assert_eq!(gap["facts"][8]["declaration"], "Std.Identity.Distinct");
    assert_eq!(gap["facts"][8]["result"]["negative"], true);
    assert!(
        gap["reason"]
            .as_str()
            .unwrap()
            .contains("PriorByNature(s, m)")
    );
    let proof = &plus["claims"][0];
    assert_eq!(proof["outcome"], "verified");
    assert_eq!(proof["warrants"], json!([9]));
    let step = &proof["facts"][9];
    assert_eq!(step["via"], "assumption");
    assert_eq!(step["declaration"], "Readings.DependencePriority.Priority");
    assert_eq!(step["bindings"], json!({"a":"m","b":"s"}));
    assert_eq!(step["inputs"], json!([[2]]));
    assert_eq!(step["result"], proof["target"]);
    let wrong = &reverse["claims"][0];
    assert_eq!(wrong["outcome"], "hermeneutical_leap");
    assert_eq!(wrong["target"]["args"], json!(["m", "s"]));
    assert_eq!(wrong["facts"][3]["result"], proof["target"]);
}

#[test]
fn switching_the_import_changes_the_required_support() {
    let original = ethics("WithPriority");
    let variant = ethics("ReplacePriority");
    assert_eq!(propositions(&original), propositions(&variant));
    let proof = &variant["claims"][0];
    assert_eq!(proof["outcome"], "verified");
    assert_eq!(
        proof["facts"][9]["declaration"],
        "Readings.Restricted.OnlyModes"
    );
    assert_eq!(proof["facts"][9]["inputs"], json!([[2], [1]]));
}

#[test]
fn unresolved_prior_claim_remains_visible_across_files() {
    let report = ethics("Later");
    let later = &report["claims"][1];
    assert_eq!(later["outcome"], "conditional");
    assert_eq!(later["facts"][1]["declaration"], "Ethics.I.Propositions.P1");
    assert_eq!(later["facts"][1]["verified"], false);
    assert_eq!(later["facts"][1]["bindings"], json!({"s":"y","m":"x"}));
}

fn custom(name: &str, source: &str, code: i32) -> Value {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, source).unwrap();
    check(&path, code)
}

#[test]
fn joint_matching_respects_every_binding_and_preserves_alternatives() {
    let report = custom(
        "links.hn",
        r"module Links
primitive Link(left,right)
assumption Chain(a,b,c): Link(a,b) and Link(b,c) => Link(a,c)
assumption Rival(x,y,z): Link(x,y) and Link(y,z) => Link(x,z)
enable Chain
enable Rival
claim Good(p,q,r): Link(p,q) and Link(q,r) => Link(p,r)
  apply * from Link(p,q) and Link(q,r)
claim Bad(p,q,r): Link(p,q) and Link(p,r) => Link(q,r)
  apply * from Link(p,q) and Link(p,r)
claim Later(a,b,c): Link(a,b) and Link(b,c) => Link(a,c)
  apply Good from Link(a,b) and Link(b,c)
",
        0,
    );
    assert_eq!(report["claims"][0]["warrants"], json!([2, 3]));
    assert_eq!(report["claims"][1]["outcome"], "hermeneutical_leap");
    assert_eq!(report["claims"][1]["facts"].as_array().unwrap().len(), 2);
    assert_eq!(report["claims"][2]["outcome"], "verified");
}

#[test]
fn translation_and_method_limits_are_indeterminate_and_bad_names_are_diagnostics() {
    let report = custom(
        "limits.hn",
        r#"module Limits
primitive A(x)
primitive B(x)
claim First(x): A(x) => B(x)
  opaque "ambiguous image"
claim Second(x): A(x) => B(x)
  unsupported "induction"
claim Third(x): A(x) => B(x)
  apply * from B(x)
"#,
        0,
    );
    for (i, code) in [
        "opaque_translation",
        "unsupported_inference",
        "missing_premise",
    ]
    .iter()
    .enumerate()
    {
        let claim = &report["claims"][i];
        assert_eq!(claim["outcome"], "indeterminate");
        assert_eq!(claim["diagnostics"][0]["code"], *code);
    }
    for (source, code) in [
        ("import Missing", "missing_import"),
        ("define Q(x) := R(x)", "unbound_name"),
    ] {
        let report = custom("error.hn", &format!("module Work\n{source}"), 1);
        assert_eq!(report["status"], "declaration_error");
        assert_eq!(report["diagnostics"][0]["code"], code);
        assert_eq!(report["claims"], json!([]));
    }
}
