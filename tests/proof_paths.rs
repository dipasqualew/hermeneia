//! Following a proof path back to its grounds, within a claim and across modules (E9-06).
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

const ENTRY: &str = include_str!("../fixtures/proof-paths/Paths.hn");
const EARLIER: &str = include_str!("../fixtures/proof-paths/Paths.Earlier.hn");

fn check(path: &Path) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .arg("check")
        .arg(path)
        .args(["-I", "library"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", path.display());
    serde_json::from_slice(&output.stdout).unwrap()
}

fn paths() -> Value {
    check(Path::new("fixtures/proof-paths/Paths.hn"))
}

/// The example with one piece of its entry module replaced.
fn edited(name: &str, from: &str, to: &str) -> Value {
    assert_eq!(ENTRY.matches(from).count(), 1, "{from}");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Paths.Earlier.hn"), EARLIER).unwrap();
    fs::write(dir.join("Paths.hn"), ENTRY.replace(from, to)).unwrap();
    check(&dir.join("Paths.hn"))
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn ids(value: &Value) -> Vec<usize> {
    let id = |v: &Value| usize::try_from(v.as_u64().unwrap()).unwrap();
    array(value).iter().map(id).collect()
}

fn claims(report: &Value) -> BTreeMap<&str, &Value> {
    let claims = array(&report["claims"]).iter();
    claims.map(|c| (text(&c["claim"]), c)).collect()
}

fn declarations(report: &Value) -> BTreeMap<&str, &Value> {
    let modules = array(&report["library"]["modules"]).iter();
    modules
        .flat_map(|m| array(&m["declarations"]))
        .map(|d| (text(&d["name"]), d))
        .collect()
}

fn instantiate(pattern: &Value, bindings: &Value) -> Value {
    let args: Vec<_> = array(&pattern["args"])
        .iter()
        .map(|a| &bindings[text(a)])
        .collect();
    json!({"predicate": pattern["predicate"], "args": args, "negative": pattern["negative"]})
}

/// Follows every route from `start` in `claim`, continuing through the warrants of the claims it
/// applies. Visits each fact once and gives the assumptions met and the claims without a warrant.
fn walk(report: &Value, claim: &str, start: &[usize]) -> Value {
    let claims = claims(report);
    let mut open: Vec<(&str, usize)> = start.iter().map(|&id| (claim, id)).collect();
    let (mut seen, mut assumptions, mut unresolved) =
        (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    while let Some((at, id)) = open.pop() {
        let at = *claims.get_key_value(at).unwrap().0;
        if !seen.insert((at, id)) {
            continue;
        }
        let fact = &claims[at]["facts"][id];
        for group in array(&fact["inputs"]) {
            open.extend(ids(group).into_iter().map(|id| (at, id)));
        }
        match text(&fact["via"]) {
            "assumption" => {
                assumptions.insert(text(&fact["declaration"]));
            }
            "claim" => {
                let name = text(&fact["declaration"]);
                let warrants = ids(&claims[name]["warrants"]);
                if warrants.is_empty() {
                    unresolved.insert(name);
                }
                open.extend(warrants.into_iter().map(|id| (name, id)));
            }
            _ => {}
        }
    }
    json!({"assumptions": assumptions, "unresolved": unresolved})
}

/// Checks that every link from a fact resolves, and that its summary matches the routes behind it.
fn verify_links(report: &Value) {
    let (claims, declarations) = (claims(report), declarations(report));
    for (&name, claim) in &claims {
        let own = declarations[name];
        let facts = array(&claim["facts"]);
        for (id, fact) in facts.iter().enumerate() {
            assert_eq!(fact["id"], id);
            assert_eq!(fact["rests_on"], walk(report, name, &[id]), "{name} {id}");
            let groups = array(&fact["inputs"]);
            if fact["via"] == "hypothesis" {
                assert_eq!(fact["result"], own["premises"][id]);
                assert_eq!(fact["line"], own["span"]["line"]);
                assert_eq!(fact["inputs"], json!([]));
                continue;
            }
            let mut steps = array(&own["steps"]).iter();
            let step = steps.find(|s| s["span"]["line"] == fact["line"]).unwrap();
            let used = declarations[text(&fact["declaration"])];
            let bindings = &fact["bindings"];
            let results = if fact["via"] == "definition" {
                assert_eq!(step["operation"], "unfold");
                assert_eq!(groups.len(), 1);
                array(&used["expansion"]).to_vec()
            } else {
                assert_eq!(step["operation"], "apply");
                assert!(step["rule"] == "*" || step["rule"] == fact["declaration"]);
                assert_eq!(groups.len(), array(&used["premises"]).len());
                vec![used["conclusion"].clone()]
            };
            assert!(
                results
                    .iter()
                    .any(|r| instantiate(r, bindings) == fact["result"])
            );
            for (position, group) in groups.iter().enumerate() {
                assert_ne!(ids(group), [] as [usize; 0]);
                for input in ids(group) {
                    assert!(input < id);
                    if fact["via"] != "definition" {
                        let premise = instantiate(&used["premises"][position], bindings);
                        assert_eq!(facts[input]["result"], premise);
                    }
                }
            }
            if fact["via"] == "claim" {
                // Input group i supports hypothesis i of the earlier claim.
                let earlier = claims[text(&fact["declaration"])];
                for position in 0..groups.len() {
                    let hypothesis = &earlier["facts"][position];
                    assert_eq!(hypothesis["via"], "hypothesis");
                    assert_eq!(hypothesis["result"], used["premises"][position]);
                }
            }
            if fact["verified"] == false {
                assert_ne!(fact["rests_on"]["unresolved"], json!([]), "{name} {id}");
            }
        }
    }
}

#[test]
fn every_link_resolves_and_every_summary_matches_its_routes() {
    verify_links(&paths());
    for entry in ["WithUnity", "UnityWithoutNecessity", "WithPriority"] {
        verify_links(&check(Path::new(&format!("fixtures/ethics/{entry}.hn"))));
    }
}

#[test]
fn a_joint_step_keeps_the_supports_of_each_premise_apart() {
    let report = paths();
    let joint = claims(&report)["Paths.Joint"];
    assert_eq!(joint["outcome"], "verified");
    assert_eq!(joint["warrants"], json!([6]));
    assert_eq!(joint["facts"][6]["inputs"], json!([[2, 3], [4, 5]]));
    let rests_on = |id: usize| &joint["facts"][id]["rests_on"];
    let gap = json!(["Paths.Earlier.Gap"]);
    assert_eq!(
        *rests_on(2),
        json!({"assumptions": ["Paths.Earlier.Grows"], "unresolved": []})
    );
    assert_eq!(*rests_on(3), json!({"assumptions": [], "unresolved": gap}));
    // Tall is verified. The gap behind one of its routes is still shown.
    assert_eq!(joint["facts"][4]["verified"], true);
    assert_eq!(rests_on(4)["unresolved"], gap);
    // Pending is conditional and has no gap of its own, so the route leads on to Gap.
    assert_eq!(joint["facts"][5]["verified"], false);
    assert_eq!(rests_on(5)["unresolved"], gap);
}

#[test]
fn each_required_premise_needs_a_verified_support() {
    for (name, step) in [
        ("first-premise", "  apply Grows from Seed(p)\n"),
        ("second-premise", "  apply Tall from Seed(q)\n"),
    ] {
        let report = edited(name, step, "");
        verify_links(&report);
        for claim in ["Paths.Joint", "Paths.Reuse"] {
            let claim = claims(&report)[claim];
            assert_eq!(claim["outcome"], "conditional", "{name}");
            let warrant = &claim["facts"][ids(&claim["warrants"])[0]];
            assert_eq!(
                warrant["rests_on"]["unresolved"],
                json!(["Paths.Earlier.Gap"])
            );
        }
    }
    // Without the unresolved supports, one verified support for each premise is enough.
    let report = edited("one-each", "  apply Gap from Seed(p)\n", "");
    let joint = claims(&report)["Paths.Joint"];
    assert_eq!(joint["facts"][5]["inputs"], json!([[2], [3, 4]]));
    assert_eq!(joint["outcome"], "verified");
}

#[test]
fn a_reused_proof_is_followed_by_name_and_bindings() {
    let report = paths();
    let reuse = &claims(&report)["Paths.Reuse"]["facts"][2];
    assert_eq!(reuse["declaration"], "Paths.Joint");
    assert_eq!(reuse["bindings"], json!({"p": "b", "q": "a"}));
    // The first premise is about b, which is fact 1 here and fact 0 in Joint.
    assert_eq!(reuse["inputs"], json!([[1], [0]]));
    let joint = claims(&report)["Paths.Joint"];
    assert_eq!(reuse["rests_on"], joint["facts"][6]["rests_on"]);
    // Shared is assessed once, however many routes lead to it.
    let named = |c: &&Value| c["claim"] == "Paths.Earlier.Shared";
    assert_eq!(array(&report["claims"]).iter().filter(named).count(), 1);
}

#[test]
fn what_a_result_does_not_use_is_not_among_its_grounds() {
    let report = paths();
    let unused = "Paths.Earlier.Unused";
    assert!(array(&report["enabled_assumptions"]).contains(&json!(unused)));
    let tall = claims(&report)["Paths.Earlier.Tall"];
    assert_eq!(
        declarations(&report)["Paths.Earlier.Tall"]["cited_grounds"],
        json!([unused])
    );
    assert_eq!(tall["facts"][1]["declaration"], unused);
    for claim in claims(&report).values() {
        for warrant in ids(&claim["warrants"]) {
            let used = &claim["facts"][warrant]["rests_on"]["assumptions"];
            assert!(!array(used).contains(&json!(unused)));
        }
    }

    // Without the selection the route is the same.
    let report = edited("not-selected", "enable Unused\n", "");
    let after = claims(&report)["Paths.Earlier.Tall"];
    assert_eq!(after["diagnostics"][0]["code"], "inactive_assumption");
    let summary = |claim: &Value| {
        let warrant = ids(&claim["warrants"])[0];
        claim["facts"][warrant]["rests_on"].clone()
    };
    assert_eq!(summary(after), summary(tall));
}

#[test]
fn the_ethics_shows_the_gaps_behind_p15_and_a_verified_p13() {
    let report = check(Path::new("fixtures/ethics/WithUnity.hn"));
    let unresolved = |name: &str| {
        let claim = claims(&report)[format!("Ethics.I.Unity.{name}").as_str()];
        let warrant = ids(&claim["warrants"])[0];
        let ends = &claim["facts"][warrant]["rests_on"]["unresolved"];
        (claim["outcome"].clone(), ends.clone())
    };
    let (p4, dem1, dem2) = (
        "Ethics.I.Substance.P4_dem",
        "Ethics.I.Existence.P11_dem1",
        "Ethics.I.Existence.P11_dem2",
    );
    assert_eq!(
        unresolved("P15_dem_mode_being"),
        (json!("conditional"), json!([dem1, dem2, p4]))
    );
    assert_eq!(
        unresolved("P13_dem_lost_nature"),
        (json!("verified"), json!([dem1, dem2]))
    );
}
