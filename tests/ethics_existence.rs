//! Ethics I, P7–P11 and the three proofs of P11, under several selections (E9-04).
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

const CITATIONS: &str = include_str!("../fixtures/ethics/source/citations.json");
const WORK: &str = "Ethics.I.Existence";

fn check_file(path: &Path) -> Value {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hermeneia"))
            .arg("check")
            .arg(path)
            .args(["-I", "library"])
            .output()
            .unwrap()
    };
    let output = run();
    assert_eq!(output.status.code(), Some(0), "{}", path.display());
    assert_eq!(output.stdout, run().stdout);
    serde_json::from_slice(&output.stdout).unwrap()
}

fn check(entry: &str) -> Value {
    check_file(&Path::new("fixtures/ethics").join(format!("{entry}.hn")))
}

/// `WithExistence` with one principle not selected.
fn without(principle: &str) -> Value {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("existence-{principle}"));
    fs::create_dir_all(&directory).unwrap();
    for file in fs::read_dir("fixtures/ethics").unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|e| e == "hn") {
            fs::copy(&path, directory.join(path.file_name().unwrap())).unwrap();
        }
    }
    let entry = directory.join("WithExistence.hn");
    let text = fs::read_to_string(&entry).unwrap();
    let line = format!("enable {principle}\n");
    assert_eq!(text.matches(&line).count(), 1, "{principle}");
    fs::write(&entry, text.replace(&line, "")).unwrap();
    check_file(&entry)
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

/// The result of each step in a claim, without its hypotheses: declaration, predicate, verified.
fn results<'a>(report: &'a Value, name: &str) -> Vec<(&'a str, &'a str, bool)> {
    array(&claim(report, name)["facts"])
        .iter()
        .filter(|f| f["via"] != "hypothesis")
        .map(|f| {
            (
                local(&f["declaration"]),
                local(&f["result"]["predicate"]),
                f["verified"].as_bool().unwrap(),
            )
        })
        .collect()
}

fn codes<'a>(report: &'a Value, name: &str) -> Vec<&'a str> {
    array(&claim(report, name)["diagnostics"])
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect()
}

fn outcomes(report: &Value) -> BTreeMap<&str, &str> {
    array(&report["claims"])
        .iter()
        .map(|c| (local(&c["claim"]), c["outcome"].as_str().unwrap()))
        .collect()
}

/// The claims whose outcome is not the same in the two reports.
fn changed<'a>(left: &'a Value, right: &'a Value) -> BTreeSet<&'a str> {
    let right = outcomes(right);
    let left = outcomes(left);
    left.into_iter()
        .filter(|(name, outcome)| right[name] != *outcome)
        .map(|(name, _)| name)
        .collect()
}

fn work(report: &Value) -> Vec<&Value> {
    array(&report["library"]["modules"])
        .iter()
        .filter(|m| m["name"].as_str().unwrap().starts_with("Ethics.I."))
        .collect()
}

fn declarations(report: &Value) -> &[Value] {
    let modules = work(report);
    let module = modules.into_iter().find(|m| m["name"] == WORK).unwrap();
    array(&module["declarations"])
}

#[test]
fn the_selection_decides_which_demonstrations_have_support() {
    let (open, leap) = ("indeterminate", "hermeneutical_leap");
    let expected = [
        // Claim, ExistenceAxiomsOnly, WithoutNecessity, WithExistence.
        ("P7_dem", open, open, open),
        ("P7_dem_in_general", open, "verified", "verified"),
        ("P8_dem", open, open, open),
        ("P8_dem_finite", "conditional", "conditional", "conditional"),
        ("P8_n1", leap, "verified", "verified"),
        ("P9_from_D4", leap, leap, leap),
        ("P10_dem", leap, "verified", "verified"),
        ("P11_dem1", open, open, open),
        ("P11_dem1_supposition", open, "verified", "verified"),
        ("P11_dem1_directly", leap, leap, "verified"),
        ("P11_dem2", open, open, open),
        ("P11_dem2_external", leap, "verified", "verified"),
        ("P11_dem3", open, open, open),
        ("P11_dem3_in_itself", open, open, "verified"),
    ];
    let reports = ["ExistenceAxiomsOnly", "WithoutNecessity", "WithExistence"].map(check);
    for report in &reports {
        let names: Vec<&str> = array(&report["claims"])
            .iter()
            .filter(|c| c["claim"].as_str().unwrap().starts_with(WORK))
            .map(|c| local(&c["claim"]))
            .collect();
        assert_eq!(names, expected.map(|e| e.0));
        assert_eq!(work(report), work(&reports[0]));
    }
    for (name, axioms, without, with) in expected {
        let outcomes = [0, 1, 2].map(|i| &claim(&reports[i], name)["outcome"]);
        assert_eq!(outcomes, [axioms, without, with], "{name}");
    }
}

#[test]
fn earlier_propositions_keep_their_results() {
    for (old, new) in [
        ("AxiomsOnly", "ExistenceAxiomsOnly"),
        ("WithBridges", "WithExistence"),
    ] {
        let (old, new) = (check(old), check(new));
        let new = outcomes(&new);
        for (name, outcome) in outcomes(&old) {
            assert_eq!(new[name], outcome, "{name}");
        }
    }
}

#[test]
fn printed_grounds_match_the_source_record() {
    let report = check("WithExistence");
    let locator = |d: &Value| {
        let source = d["source"].as_str().unwrap();
        source.split_once(" — ").unwrap().0.to_owned()
    };
    let locators: BTreeMap<&str, String> = work(&report)
        .into_iter()
        .flat_map(|m| array(&m["declarations"]))
        .filter(|d| d["source"].is_string())
        .map(|d| (d["name"].as_str().unwrap(), locator(d)))
        .collect();
    let record: Value = serde_json::from_str(CITATIONS).unwrap();

    let mut seen = BTreeSet::new();
    for d in declarations(&report) {
        let name = local(&d["name"]);
        let at = locator(d);
        let entry = array(&record["passages"])
            .iter()
            .find(|p| p["locator"] == at.as_str())
            .unwrap_or_else(|| panic!("{name}: {at}"));
        let cited: Vec<&str> = array(&d["cited_grounds"])
            .iter()
            .map(|c| locators[c.as_str().unwrap()].as_str())
            .collect();
        if d["role"] != "proposition" && !d["demonstrates"].is_string() {
            // One part of a demonstration, with its place in the text but no citations of its own.
            assert!(name.starts_with("P8_dem_") || name.starts_with("P11_dem"));
            assert!(cited.is_empty() && d["note"].is_string(), "{name}");
            continue;
        }
        let mut printed: Vec<&str> = Vec::new();
        for to in array(&entry["citations"])
            .iter()
            .flat_map(|c| array(&c["to"]))
        {
            let to = to.as_str().unwrap();
            if !printed.contains(&to) {
                printed.push(to);
            }
        }
        assert_eq!(cited, printed, "{name}");
        if d["demonstrates"].is_string() {
            let proposition = &locators[d["demonstrates"].as_str().unwrap()];
            // P9 has no demonstration in this edition, so its statement stands in for one.
            assert!(
                entry["of"] == proposition.as_str() || at == "I P9",
                "{name}"
            );
            assert!(d["note"].is_string(), "{name}");
            seen.insert(at);
        }
    }
    let expected = [
        "I P7 dem",
        "I P8 dem",
        "I P8 n1",
        "I P9",
        "I P10 dem",
        "I P11 dem 1",
        "I P11 dem 2",
        "I P11 dem 3",
    ];
    assert_eq!(seen, expected.map(str::to_owned).into());
}

#[test]
fn p7_shows_how_far_the_corollary_goes() {
    let report = check("WithExistence");
    // Two supports for one result about one given thing. Only the second argument is verified.
    assert_eq!(
        results(&report, "P7_dem"),
        [
            ("P6_C_dem1", "ProducedBy", false),
            ("P6_C_dem2", "ProducedBy", true)
        ]
    );
    let facts = array(&claim(&report, "P7_dem")["facts"]);
    assert_eq!(facts[2]["result"]["args"], json!(["s", "x"]));
    assert_eq!(codes(&report, "P7_dem"), ["unsupported_inference"]);

    // Every later move has a ground of its own.
    assert_eq!(
        results(&report, "P7_dem_in_general"),
        [
            ("NoExternalProducer", "ProducedExternally", true),
            ("OwnCause", "SelfCaused", true),
            ("SelfCaused", "EssenceInvolvesExistence", true)
        ]
    );
    for principle in ["NoExternalProducer", "OwnCause"] {
        let report = without(principle);
        let outcome = &claim(&report, "P7_dem_in_general")["outcome"];
        assert_eq!(outcome, "indeterminate", "{principle}");
        assert!(codes(&report, "P7_dem_in_general").contains(&"missing_premise"));
    }
}

#[test]
fn the_first_note_to_p8_does_not_need_p5() {
    let report = check("WithExistence");
    let used = |name| -> Vec<&str> { results(&report, name).iter().map(|r| r.0).collect() };
    assert!(used("P8_dem_finite").contains(&"P5_dem"));
    assert_eq!(used("P8_n1")[0], "P7_dem_in_general");
    assert!(!used("P8_n1").contains(&"P5_dem"));
    let without = without("UnlimitedAffirmation");
    assert_eq!(changed(&report, &without), ["P8_n1"].into());
}

#[test]
fn an_appeal_to_a_definition_alone_is_a_leap() {
    let report = check("WithExistence");
    let p9 = claim(&report, "P9_from_D4");
    assert_eq!(p9["outcome"], "hermeneutical_leap");
    assert_eq!(p9["diagnostics"], json!([]));
    let declared = declarations(&report);
    let declared = declared.iter().find(|d| local(&d["name"]) == "P9_from_D4");
    assert_eq!(
        declared.unwrap()["cited_grounds"],
        json!(["Ethics.I.Definitions.AttributeOf"])
    );
}

#[test]
fn the_proofs_of_p11_stop_where_their_method_is_missing() {
    let report = check("WithExistence");
    let p11 = array(&report["propositions"])
        .iter()
        .find(|p| local(&p["proposition"]) == "P11")
        .unwrap();
    let demonstrations: Vec<&str> = array(&p11["demonstrations"]).iter().map(local).collect();
    assert_eq!(
        demonstrations,
        ["P11_dem1", "P11_dem1_directly", "P11_dem2", "P11_dem3"]
    );

    let god = [
        ("God", "Substance", true),
        ("God", "AbsolutelyInfinite", true),
    ];
    let p7 = [("P7_dem_in_general", "EssenceInvolvesExistence", true)];
    let prefix = [&god[..], &p7[..]].concat();
    assert_eq!(results(&report, "P11_dem1"), prefix);
    assert_eq!(results(&report, "P11_dem2"), prefix);
    assert_eq!(results(&report, "P11_dem3"), god);
    assert_eq!(codes(&report, "P11_dem1"), ["unsupported_inference"]);
    for (name, missing) in [
        ("P11_dem2", "Prevented(g)"),
        ("P11_dem3", "NecessarilyExists(w)"),
    ] {
        assert_eq!(
            codes(&report, name),
            ["unsupported_inference", "missing_premise"]
        );
        let message = &claim(&report, name)["diagnostics"][1]["message"];
        assert!(message.as_str().unwrap().contains(missing), "{message}");
    }

    // The supposition and P7 lead to opposite results. Nothing puts them together.
    let supposed = &claim(&report, "P11_dem1_supposition")["target"];
    let found = &array(&claim(&report, "P11_dem1")["facts"])[3]["result"];
    assert_eq!(supposed["predicate"], found["predicate"]);
    assert_eq!(supposed["args"], found["args"]);
    assert_ne!(supposed["negative"], found["negative"]);
}

#[test]
fn support_for_one_proof_of_p11_never_completes_another() {
    let with = check("WithExistence");
    // No claim about P11 applies another.
    for c in array(&with["claims"]) {
        let name = local(&c["claim"]);
        let facts = array(&c["facts"]);
        let uses_p11 = facts
            .iter()
            .filter(|f| f["via"] == "claim")
            .any(|f| local(&f["declaration"]).starts_with("P11"));
        assert!(!uses_p11, "{name}");
    }
    for (principle, affected) in [
        ("A7", &["P11_dem1_supposition"][..]),
        ("ConceivableIfNot", &["P11_dem1_supposition"]),
        ("NoPowerToPrevent", &["P11_dem2_external"]),
        ("SufficientReason", &[]),
        ("GreaterPower", &["P11_dem3_in_itself"]),
        (
            "EssenceToNecessity",
            &["P11_dem1_directly", "P11_dem3_in_itself"],
        ),
    ] {
        let report = without(principle);
        let expected: BTreeSet<&str> = affected.iter().copied().collect();
        assert_eq!(changed(&with, &report), expected, "{principle}");
    }
}

#[test]
fn essence_actual_and_necessary_existence_stay_apart() {
    let (senses, with) = (check("SensesOfExistence"), check("WithExistence"));
    assert_eq!(senses["enabled_assumptions"], with["enabled_assumptions"]);
    for (name, outcome) in outcomes(&senses) {
        let expected = if name == "NecessaryFromEssence" {
            "verified"
        } else {
            "hermeneutical_leap"
        };
        assert_eq!(outcome, expected, "{name}");
    }

    // Without the one link, P7 still holds and no proof reaches necessary existence.
    let report = check("WithoutNecessity");
    assert_eq!(claim(&report, "P7_dem_in_general")["outcome"], "verified");
    for c in array(&report["claims"]) {
        for fact in array(&c["facts"]) {
            assert_ne!(local(&fact["result"]["predicate"]), "NecessarilyExists");
        }
    }
}
