//! Ethics I, P12–P15, and the whole sequence P1–P15 under two selections (E9-05).
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    process::Command,
};

const CITATIONS: &str = include_str!("../fixtures/ethics/source/citations.json");
/// Claim, its outcome in each of `ENTRIES`, the grounds of the result, and its diagnostics.
type Expected<'a> = (&'a str, [&'a str; 2], Vec<&'a str>, Vec<&'a str>);

const WORK: &str = "Ethics.I.Unity";
const ENTRIES: [&str; 2] = ["UnityWithoutNecessity", "WithUnity"];

fn check(entry: &str) -> Value {
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hermeneia"))
            .arg("check")
            .arg(format!("fixtures/ethics/{entry}.hn"))
            .args(["-I", "library"])
            .output()
            .unwrap()
    };
    let output = run();
    assert_eq!(output.status.code(), Some(0), "{entry}");
    assert_eq!(output.stdout, run().stdout);
    serde_json::from_slice(&output.stdout).unwrap()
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

fn codes<'a>(report: &'a Value, name: &str) -> Vec<&'a str> {
    array(&claim(report, name)["diagnostics"])
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect()
}

/// The declarations that the warrants of a claim depend on within that claim. A step that leads
/// nowhere is left out.
fn grounds<'a>(report: &'a Value, name: &str) -> BTreeSet<&'a str> {
    let claim = claim(report, name);
    let facts = array(&claim["facts"]);
    let id = |v: &Value| usize::try_from(v.as_u64().unwrap()).unwrap();
    let mut open: Vec<usize> = array(&claim["warrants"]).iter().map(id).collect();
    let mut found = BTreeSet::new();
    while let Some(at) = open.pop() {
        if facts[at]["declaration"].is_string() {
            found.insert(local(&facts[at]["declaration"]));
        }
        let inputs = array(&facts[at]["inputs"]);
        open.extend(inputs.iter().flat_map(array).map(id));
    }
    found
}

/// The claims that a claim depends on, directly or through others.
fn route<'a>(report: &'a Value, name: &str) -> BTreeSet<&'a str> {
    let claims: BTreeSet<&str> = array(&report["claims"])
        .iter()
        .map(|c| local(&c["claim"]))
        .collect();
    let mut found = BTreeSet::new();
    let mut open = vec![name.to_owned()];
    while let Some(at) = open.pop() {
        for ground in grounds(report, &at) {
            if claims.contains(ground) && found.insert(ground) {
                open.push(ground.to_owned());
            }
        }
    }
    found
}

fn declarations(report: &Value) -> Vec<&Value> {
    array(&report["library"]["modules"])
        .iter()
        .filter(|m| m["name"].as_str().unwrap().starts_with("Ethics.I."))
        .flat_map(|m| array(&m["declarations"]))
        .collect()
}

fn locator(declaration: &Value) -> Option<&str> {
    let source = declaration["source"].as_str()?;
    Some(source.split_once(" — ").unwrap().0)
}

fn parts_up_to_p14() -> Vec<Expected<'static>> {
    let (verified, conditional, open) = ("verified", "conditional", "indeterminate");
    let stop = "unsupported_inference";
    let p11 = ["P11_dem1", "P11_dem1_directly", "P11_dem2"];
    vec![
        ("P12_dem", [open, open], vec![], vec![stop]),
        (
            "P12_dem_substance",
            [conditional, conditional],
            vec![
                "P6_dem",
                "FormedFromWhole",
                "P5_dem",
                "P2_dem",
                "PartInCommon",
            ],
            vec![],
        ),
        (
            "P12_dem_not_substance",
            [verified, verified],
            vec!["P7_dem_in_general", "NoCeasing", "LostSubstance"],
            vec![],
        ),
        ("P13_dem", [open, open], vec![], vec![stop]),
        (
            "P13_dem_same_nature",
            [conditional, conditional],
            vec!["God", "P5_dem", "SameNatureShares"],
            vec![],
        ),
        (
            "P13_dem_lost_nature",
            [conditional, verified],
            [&p11[..], &["NecessaryNoCeasing", "LostInfinity"]].concat(),
            vec![],
        ),
        (
            "P14_dem_granted",
            [conditional, conditional],
            [&p11[..], &["God", "P5_dem", "NoAttributeLeft"]].concat(),
            vec![],
        ),
        (
            "P14_dem_conceived",
            [conditional, conditional],
            vec![
                "P14_dem_granted",
                "P7_dem_in_general",
                "ConceivedAsExistent",
            ],
            vec![],
        ),
    ]
}

fn p14_and_p15() -> Vec<Expected<'static>> {
    let (verified, conditional, open) = ("verified", "conditional", "indeterminate");
    let (stop, missing, opaque) = (
        "unsupported_inference",
        "missing_premise",
        "opaque_translation",
    );
    vec![
        ("P14_dem", [open, open], vec![], vec![opaque]),
        (
            "P15_dem_substance_being",
            [conditional, conditional],
            vec!["D3_backwards", "P14_dem_granted"],
            vec![],
        ),
        (
            "P15_dem_substance_conception",
            [conditional, conditional],
            vec!["D3_backwards", "P14_dem_conceived"],
            vec![],
        ),
        (
            "P15_dem_mode_being",
            [conditional, conditional],
            vec!["ModeOf", "DependsOn", "P14_dem_granted", "NotWithoutGround"],
            vec![],
        ),
        (
            "P15_dem_mode_conception",
            [conditional, conditional],
            vec![
                "ModeOf",
                "DependsOn",
                "P14_dem_conceived",
                "NotConceivedWithoutGround",
            ],
            vec![],
        ),
        (
            "P15_dem_mode_in_god",
            [verified, verified],
            vec!["ModeOf", "DependsOn"],
            vec![],
        ),
        (
            "P15_dem_mode_through_god",
            [verified, verified],
            vec!["ModeOf", "DependsOn"],
            vec![],
        ),
        ("P15_dem_in", [open, open], vec![], vec![stop, missing]),
        (
            "P15_dem_conceived",
            [open, open],
            vec![],
            vec![stop, missing],
        ),
        ("P15_dem_without", [open, open], vec![], vec![opaque]),
        ("P15_dem", [open, open], vec![], vec![opaque]),
    ]
}

#[test]
fn each_claim_has_its_expected_outcome_grounds_and_gaps() {
    let expected = [parts_up_to_p14(), p14_and_p15()].concat();
    let reports = ENTRIES.map(check);
    for (report, column) in reports.iter().zip(0..) {
        let names: Vec<&str> = array(&report["claims"])
            .iter()
            .filter(|c| c["claim"].as_str().unwrap().starts_with(WORK))
            .map(|c| local(&c["claim"]))
            .collect();
        assert_eq!(names, expected.iter().map(|e| e.0).collect::<Vec<_>>());
        for (name, outcomes, used, gaps) in &expected {
            assert_eq!(claim(report, name)["outcome"], outcomes[column], "{name}");
            assert_eq!(
                grounds(report, name),
                used.iter().copied().collect(),
                "{name}"
            );
            assert_eq!(codes(report, name), *gaps, "{name}");
        }
    }
}

#[test]
fn both_runs_cover_the_whole_source_record() {
    let reports = ENTRIES.map(check);
    // Text, locators, cited grounds and steps are the same. Only the selection differs.
    assert_eq!(declarations(&reports[0]), declarations(&reports[1]));
    let selected = |report: &Value| -> BTreeSet<String> {
        let enabled = array(&report["enabled_assumptions"]).iter();
        enabled.map(|e| local(e).to_owned()).collect()
    };
    let (without, with) = (selected(&reports[0]), selected(&reports[1]));
    assert!(without.is_subset(&with));
    assert_eq!(
        with.difference(&without).collect::<Vec<_>>(),
        ["EssenceToNecessity"]
    );

    let record: Value = serde_json::from_str(CITATIONS).unwrap();
    let declared = declarations(&reports[0]);
    let mut left_out = Vec::new();
    // This reading ends at P15. The record goes on to the end of Part I.
    let passages = array(&record["passages"]).iter();
    for passage in passages.take_while(|p| p["locator"] != "I P16") {
        let at = passage["locator"].as_str().unwrap();
        let here = || declared.iter().filter(|d| locator(d) == Some(at));
        match passage["kind"].as_str().unwrap() {
            // P1 is one claim for both the statement and its demonstration.
            "demonstration" if at == "I P1 dem" => {
                assert!(
                    declared
                        .iter()
                        .any(|d| local(&d["name"]) == "P1" && d["steps"].is_array())
                );
            }
            "demonstration" => {
                assert!(here().any(|d| d["demonstrates"].is_string()), "{at}");
            }
            "proposition" => assert!(here().count() > 0, "{at}"),
            "note" | "corollary" if here().count() == 0 => left_out.push(at),
            _ => {}
        }
    }
    assert_eq!(
        left_out,
        [
            "I P8 n2", "I P10 n", "I P11 n", "I P13 C", "I P13 n", "I P14 C1", "I P14 C2",
            "I P15 n"
        ]
    );

    // Every claim has a result that can be inspected, or says where assessment stopped.
    for report in &reports {
        for c in array(&report["claims"]) {
            let name = local(&c["claim"]);
            match c["outcome"].as_str().unwrap() {
                "verified" | "conditional" => assert_ne!(c["warrants"], json!([])),
                "indeterminate" => assert!(!codes(report, name).is_empty(), "{name}"),
                "hermeneutical_leap" => assert!(c["reason"].is_string(), "{name}"),
                other => panic!("{name}: {other}"),
            }
        }
    }
}

#[test]
fn earlier_propositions_keep_their_results() {
    for (old, new) in [
        ("WithoutNecessity", ENTRIES[0]),
        ("WithExistence", ENTRIES[1]),
    ] {
        let (old, new) = (check(old), check(new));
        for c in array(&old["claims"]) {
            let name = local(&c["claim"]);
            assert_eq!(claim(&new, name)["outcome"], c["outcome"], "{name}");
            assert_eq!(grounds(&new, name), grounds(&old, name), "{name}");
        }
    }
}

#[test]
fn printed_grounds_match_the_source_record() {
    let report = check("WithUnity");
    let declared = declarations(&report);
    let locators: BTreeMap<&str, &str> = declared
        .iter()
        .filter_map(|d| Some((d["name"].as_str().unwrap(), locator(d)?)))
        .collect();
    let record: Value = serde_json::from_str(CITATIONS).unwrap();
    for d in &declared {
        let name = local(&d["name"]);
        if !d["name"].as_str().unwrap().starts_with(WORK) {
            continue;
        }
        let at = locator(d).unwrap();
        let cited: Vec<&str> = array(&d["cited_grounds"])
            .iter()
            .map(|c| locators[c.as_str().unwrap()])
            .collect();
        assert!(
            d["note"].is_string() || d["role"] == "proposition",
            "{name}"
        );
        if d["role"] == "claim" && !d["demonstrates"].is_string() {
            // One part of a demonstration. The citations are with the whole.
            assert!(at.ends_with(" dem") && cited.is_empty(), "{name}");
            continue;
        }
        let entry = array(&record["passages"])
            .iter()
            .find(|p| p["locator"] == at)
            .unwrap();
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
            assert_eq!(entry["of"], locators[d["demonstrates"].as_str().unwrap()]);
        }
    }
}

#[test]
fn the_cases_of_a_division_stay_apart() {
    let report = check("WithUnity");
    for (whole, first, second, kept) in [
        (
            "P12_dem",
            "P12_dem_substance",
            "P12_dem_not_substance",
            "Substance",
        ),
        (
            "P13_dem",
            "P13_dem_same_nature",
            "P13_dem_lost_nature",
            "God",
        ),
    ] {
        // Both cases reach one conclusion, from opposite hypotheses about the part.
        let (a, b) = (claim(&report, first), claim(&report, second));
        assert_eq!(a["target"], b["target"]);
        let supposes = |c: &Value, negative: bool| {
            array(&c["facts"]).iter().any(|f| {
                f["via"] == "hypothesis"
                    && local(&f["result"]["predicate"]) == kept
                    && f["result"]["args"] == json!(["p"])
                    && f["result"]["negative"] == negative
            })
        };
        assert!(supposes(a, false) && !supposes(a, true), "{first}");
        assert!(supposes(b, true) && !supposes(b, false), "{second}");
        // The whole has neither hypothesis, says nothing about p, and applies neither case.
        let facts = array(&claim(&report, whole)["facts"]);
        assert!(facts.iter().all(|f| {
            !array(&f["result"]["args"]).contains(&json!("p"))
                && ![&a["claim"], &b["claim"]].contains(&&f["declaration"])
        }));
        assert_eq!(codes(&report, whole), ["unsupported_inference"]);
    }
    // The text gives two arguments in the first case of P12. Each is a warrant.
    let first = claim(&report, "P12_dem_substance");
    let by: Vec<&str> = array(&first["warrants"])
        .iter()
        .map(|w| &first["facts"][usize::try_from(w.as_u64().unwrap()).unwrap()])
        .map(|f| local(&f["declaration"]))
        .collect();
    assert_eq!(by, ["FormedFromWhole", "PartInCommon"]);
}

#[test]
fn p14_uses_p5_and_every_form_of_p11_that_applies() {
    for (entry, directly) in ENTRIES.into_iter().zip([false, true]) {
        let report = check(entry);
        let facts = array(&claim(&report, "P14_dem_granted")["facts"]);
        let last = facts.last().unwrap();
        // One group per premise: D6, P11, that s is a substance, P5.
        assert_eq!(last["inputs"], json!([[4], [5, 6, 7], [1], [8]]));
        let support: Vec<(&str, bool)> = facts[5..=8]
            .iter()
            .map(|f| (local(&f["declaration"]), f["verified"] == true))
            .collect();
        assert_eq!(
            support,
            [
                ("P11_dem1", false),
                ("P11_dem1_directly", directly),
                ("P11_dem2", false),
                ("P5_dem", false)
            ]
        );
    }
}

#[test]
fn a_reader_can_go_back_from_p15() {
    let uses = [
        ("P15_dem_substance_being", "P14_dem_granted"),
        ("P15_dem_substance_conception", "P14_dem_conceived"),
        ("P15_dem_mode_being", "P14_dem_granted"),
        ("P15_dem_mode_conception", "P14_dem_conceived"),
    ];
    for entry in ENTRIES {
        let report = check(entry);
        // P15 refers to P14 as a proposition. That is no use of it.
        let declared = declarations(&report);
        let p15 = declared.iter().find(|d| local(&d["name"]) == "P15_dem");
        let cited = array(&p15.unwrap()["cited_grounds"]);
        assert!(cited.contains(&json!("Ethics.I.Unity.P14")));
        assert_eq!(claim(&report, "P15_dem")["facts"], json!([]));

        // Each use names the part of P14 that it applies.
        let mut found = Vec::new();
        for c in array(&report["claims"]) {
            for f in array(&c["facts"]).iter().filter(|f| f["via"] == "claim") {
                let (by, applied) = (local(&c["claim"]), local(&f["declaration"]));
                if by.starts_with("P15") {
                    found.push((by, applied));
                }
            }
        }
        assert_eq!(found, uses);

        for (name, _) in uses {
            let route = route(&report, name);
            for step in ["P14_dem_granted", "P11_dem1_directly", "P5_dem", "P4_dem"] {
                assert!(route.contains(step), "{name}: {step}");
            }
            // P12 and P13 come before P15 in the text, and nothing here rests on them.
            assert!(
                !route
                    .iter()
                    .any(|r| r.starts_with("P12") || r.starts_with("P13")),
                "{name}"
            );
        }
        // The route ends in P4 under both selections, and in P11 under one.
        assert_eq!(codes(&report, "P4_dem"), ["unsupported_inference"]);
        let p11 = &claim(&report, "P11_dem1_directly")["outcome"];
        let expected = ["hermeneutical_leap", "verified"][usize::from(entry == ENTRIES[1])];
        assert_eq!(p11, expected);
    }
}

#[test]
fn a_checked_part_never_verifies_a_compound_statement() {
    let report = check("WithUnity");
    for (proposition, demonstration) in [
        ("P12", "P12_dem"),
        ("P13", "P13_dem"),
        ("P14", "P14_dem"),
        ("P15", "P15_dem"),
    ] {
        let entry = array(&report["propositions"])
            .iter()
            .find(|p| local(&p["proposition"]) == proposition)
            .unwrap();
        let listed: Vec<&str> = array(&entry["demonstrations"]).iter().map(local).collect();
        assert_eq!(listed, [demonstration]);
        assert_eq!(claim(&report, demonstration)["outcome"], "indeterminate");
    }
    for name in ["P14_dem", "P15_dem", "P15_dem_without"] {
        assert_eq!(claim(&report, name)["target"], Value::Null);
    }
    // The modes of God are in him, but nothing says that whatever exists is one.
    let message = &claim(&report, "P15_dem_in")["diagnostics"][1]["message"];
    assert!(message.as_str().unwrap().contains("ModeOf(x, g)"));
}
