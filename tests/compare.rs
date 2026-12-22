//! Comparing the proof paths of one work under two readings (E9-07).
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{fs, mem};

use serde_json::{Value, json};

const GARDEN: &str = "fixtures/reading-comparison";
const ETHICS: &str = "fixtures/ethics";

fn hermeneia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap()
}

/// A directory of its own for each test, because tests run at the same time.
fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("compare")
        .join(test);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Saves the report of `check` for one entry module and returns its path.
fn save(test: &str, dir: &str, entry: &str) -> String {
    let report = scratch(test).join(format!("{entry}.json"));
    let report = report.to_str().unwrap().to_owned();
    let program = format!("{dir}/{entry}.hn");
    let output = hermeneia(&["check", &program, "-I", "library", "-o", &report]);
    assert_eq!(output.status.code(), Some(0), "{program}");
    report
}

fn compare_text(before: &str, after: &str) -> String {
    let output = hermeneia(&["compare", before, after]);
    let errors = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{errors}");
    assert_eq!(errors, "");
    String::from_utf8(output.stdout).unwrap()
}

fn compare(before: &str, after: &str) -> Value {
    serde_json::from_str(&compare_text(before, after)).unwrap()
}

fn read(path: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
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

fn named<'a>(list: &'a Value, claim: &str) -> &'a Value {
    let mut claims = array(list).iter();
    claims.find(|c| c["claim"] == claim).unwrap()
}

/// The change to each support of a claim, with the last part of the name of what it uses.
fn changes(claim: &Value) -> Vec<(&str, &str)> {
    let short = |name| text(name).rsplit('.').next().unwrap();
    let changes = array(&claim["changes"]).iter();
    changes
        .map(|c| (text(&c["change"]), short(&c["declaration"])))
        .collect()
}

#[test]
fn the_saved_comparisons_are_current() {
    for (dir, before, after, golden) in [
        (
            ETHICS,
            "WithPriority",
            "ReplacePriority",
            "expected.replace-priority.comparison.json",
        ),
        (
            GARDEN,
            "RainAndWell",
            "WellOnly",
            "expected.comparison.json",
        ),
    ] {
        let reports = [before, after].map(|entry| save("golden", dir, entry));
        let actual = compare_text(&reports[0], &reports[1]);
        let expected = fs::read_to_string(format!("{dir}/{golden}")).unwrap();
        assert_eq!(actual, expected, "{golden}");
        assert_eq!(actual, compare_text(&reports[0], &reports[1]));
    }
}

#[test]
fn replacing_a_principle_changes_the_required_inputs_of_p1() {
    let [before, after] =
        ["WithPriority", "ReplacePriority"].map(|entry| save("replace", ETHICS, entry));
    let comparison = compare(&before, &after);
    assert_eq!(array(&comparison["claims"]).len(), 1);
    let p1 = named(&comparison["claims"], "Ethics.I.Propositions.P1");
    assert_eq!(
        p1["outcome"],
        json!({"before": "verified", "after": "verified"})
    );
    assert_eq!(changes(p1), [("lost", "Priority"), ("added", "OnlyModes")]);
    let depends = "Ethics.I.Definitions.DependsOn(m, s)";
    assert_eq!(p1["changes"][0]["requires"], json!([depends]));
    assert_eq!(
        p1["changes"][1]["requires"],
        json!([depends, "Ethics.I.Definitions.Substance(s)"])
    );
}

#[test]
fn losing_one_of_two_warrants_is_followed_without_a_change_of_verdict() {
    let [before, after] = ["RainAndWell", "WellOnly"].map(|entry| save("branch", GARDEN, entry));
    let comparison = compare(&before, &after);
    let claims = &comparison["claims"];
    let affected: Vec<_> = array(claims).iter().map(|c| text(&c["claim"])).collect();
    // Unrelated and Cites are absent, and so is Gap.
    assert_eq!(
        affected,
        ["Garden.Rooted", "Garden.Sprouted", "Garden.Waiting"]
    );

    let rooted = named(claims, "Garden.Rooted");
    assert_eq!(rooted["outcome"]["after"], "verified");
    assert_eq!(changes(rooted), [("lost", "Rain")]);
    let kept = &rooted["unchanged_warrants"][0];
    assert_eq!(kept["declaration"], "Waterings.Well");
    assert_eq!(kept["after"]["verified"], true);

    let sprouted = named(claims, "Garden.Sprouted");
    assert_eq!(sprouted["outcome"]["after"], "verified");
    assert_eq!(
        changes(sprouted),
        [("changed", "Rooted"), ("changed", "Grows")]
    );

    let waiting = named(claims, "Garden.Waiting");
    assert_eq!(
        waiting["outcome"],
        json!({"before": "conditional", "after": "conditional"})
    );
    assert_eq!(changes(waiting), [("lost", "Rain"), ("changed", "Gap")]);

    // Shade was added and gives facts in several claims, but no result uses it.
    assert_eq!(
        comparison["commitments"]["added"],
        json!(["Waterings.Shade"])
    );
    for claim in array(claims) {
        assert_eq!(claim["because"], json!(["Waterings.Rain"]));
    }
}

#[test]
fn facts_with_other_numbers_and_modules_in_another_order_are_no_difference() {
    let dir = scratch("renumbered");
    for file in ["Garden.hn", "Waterings.hn"] {
        // A comment moves every line.
        let source = fs::read_to_string(format!("{GARDEN}/{file}")).unwrap();
        let (first, rest) = source.split_once('\n').unwrap();
        fs::write(dir.join(file), format!("{first}\n# A comment.\n{rest}")).unwrap();
    }
    fs::write(dir.join("Aside.hn"), "module Aside\nprimitive Other(x)\n").unwrap();
    let entry = fs::read_to_string(format!("{GARDEN}/RainAndWell.hn")).unwrap();
    let entry = entry
        .replace(
            "import Garden\nimport Waterings\n",
            "import Waterings\nimport Aside\nimport Garden\nenable Shade\nenable Well\n",
        )
        .replace("enable Rain\nenable Well\n", "enable Rain\n");
    fs::write(dir.join("RainAndWell.hn"), entry).unwrap();

    let before = save("renumbered-before", GARDEN, "RainAndWell");
    let after = save("renumbered-after", dir.to_str().unwrap(), "RainAndWell");
    let warrants =
        |path: &str, claim: &str| named(&read(path)["claims"], claim)["warrants"].clone();
    assert_ne!(
        warrants(&before, "Garden.Unrelated"),
        warrants(&after, "Garden.Unrelated")
    );
    let comparison = compare(&before, &after);
    assert_eq!(
        comparison["commitments"]["added"],
        json!(["Waterings.Shade"])
    );
    assert_eq!(comparison["claims"], json!([]));
}

/// Exchanges the two sides of a comparison.
fn reversed(comparison: &Value) -> Value {
    fn exchange(value: &mut Value, a: &str, b: &str) {
        if let Some(object) = value.as_object_mut() {
            let mut first = object[a].take();
            mem::swap(&mut first, &mut object[b]);
            object[a] = first;
        }
    }
    let mut result = comparison.clone();
    exchange(&mut result, "before", "after");
    exchange(&mut result["commitments"], "lost", "added");
    for claim in result["claims"].as_array_mut().unwrap() {
        exchange(&mut claim["outcome"], "before", "after");
        for list in ["changes", "unchanged_warrants"] {
            for support in claim[list].as_array_mut().unwrap() {
                exchange(support, "before", "after");
                let other = match support["change"].as_str() {
                    Some("lost") => "added",
                    Some("added") => "lost",
                    _ => continue,
                };
                support["change"] = json!(other);
            }
        }
    }
    result
}

/// Gives a number to everything behind each fact, so that two facts get the same number exactly
/// when all their routes agree. Unlike the comparison, this ignores `rests_on` and follows links.
#[derive(Default)]
struct Routes {
    numbers: BTreeMap<String, usize>,
}

impl Routes {
    fn number(&mut self, content: &Value) -> usize {
        let next = self.numbers.len();
        *self.numbers.entry(content.to_string()).or_insert(next)
    }

    /// For each claim, its facts on a route or off it, by step, declaration and result.
    fn facts(&mut self, report: &Value) -> BTreeMap<String, BTreeMap<String, (usize, bool)>> {
        let (mut all, mut results) = (BTreeMap::new(), BTreeMap::new());
        for claim in array(&report["claims"]) {
            let mut numbers: Vec<usize> = vec![];
            let mut keys = vec![];
            for fact in array(&claim["facts"]) {
                let groups: Vec<BTreeSet<usize>> = array(&fact["inputs"])
                    .iter()
                    .map(|group| ids(group).into_iter().map(|id| numbers[id]).collect())
                    .collect();
                let earlier = fact["declaration"].as_str().and_then(|d| results.get(d));
                let key = json!([fact["line"], fact["declaration"], fact["result"]]);
                numbers.push(self.number(&json!([key, groups, earlier, fact["verified"]])));
                keys.push(key.to_string());
            }
            let mut used: BTreeSet<_> = ids(&claim["warrants"]).into_iter().collect();
            for (id, fact) in array(&claim["facts"]).iter().enumerate().rev() {
                if used.contains(&id) {
                    used.extend(array(&fact["inputs"]).iter().flat_map(ids));
                }
            }
            let warrants: BTreeSet<_> = ids(&claim["warrants"])
                .into_iter()
                .map(|id| numbers[id])
                .collect();
            let name = text(&claim["claim"]);
            results.insert(name.to_owned(), warrants);
            let facts = keys.into_iter().zip(numbers).enumerate();
            let facts = facts.map(|(id, (key, number))| (key, (number, used.contains(&id))));
            all.insert(name.to_owned(), facts.collect());
        }
        all
    }
}

/// Checks a comparison against the routes in the reports, and that each part of it leads back.
fn verify(before: &str, after: &str) {
    let comparison = compare(before, after);
    assert_eq!(compare(after, before), reversed(&comparison));
    let reports = [read(before), read(after)];
    let mut routes = Routes::default();
    let facts = reports.each_ref().map(|report| routes.facts(report));
    let mut expected = BTreeSet::new();
    for (claim, before) in &facts[0] {
        let after = &facts[1][claim];
        for key in before.keys().chain(after.keys()) {
            let (a, b) = (before.get(key), after.get(key));
            let used = a.is_some_and(|f| f.1) || b.is_some_and(|f| f.1);
            if used && a.map(|f| f.0) != b.map(|f| f.0) {
                expected.insert((claim.clone(), key.clone()));
            }
        }
    }

    let commitments: Vec<_> = ["lost", "added"]
        .iter()
        .flat_map(|k| array(&comparison["commitments"][k]))
        .collect();
    let mut found = BTreeSet::new();
    for claim in array(&comparison["claims"]) {
        let name = text(&claim["claim"]);
        assert_ne!(claim["because"], json!([]), "{name}");
        for change in array(&claim["changes"]) {
            let because = array(&change["because"]);
            assert!(!because.is_empty(), "{name}");
            assert!(because.iter().all(|c| commitments.contains(&c)));
            for (side, report) in ["before", "after"].iter().zip(&reports) {
                let side = &change[side];
                if side.is_null() {
                    continue;
                }
                let fact = &named(&report["claims"], name)["facts"][ids(&json!([side["fact"]]))[0]];
                for key in ["line", "inputs", "verified", "rests_on"] {
                    assert_eq!(side[key], fact[key]);
                }
                assert_eq!(change["declaration"], fact["declaration"]);
                assert_eq!(change["bindings"], fact["bindings"]);
                let key = json!([fact["line"], fact["declaration"], fact["result"]]);
                found.insert((name.to_owned(), key.to_string()));
            }
        }
    }
    assert_eq!(found, expected, "{before} {after}");
}

#[test]
fn every_affected_route_is_found_and_no_other() {
    for (dir, entries) in [
        (GARDEN, &["RainAndWell", "WellOnly"][..]),
        (
            ETHICS,
            &["WithPriority", "RemovePriority", "ReplacePriority"],
        ),
        (ETHICS, &["AxiomsOnly", "WithoutProduction", "WithBridges"]),
        (
            ETHICS,
            &["ExistenceAxiomsOnly", "WithoutNecessity", "WithExistence"],
        ),
        (ETHICS, &["WithUnity", "UnityWithoutNecessity"]),
    ] {
        let reports: Vec<_> = entries.iter().map(|e| save("routes", dir, e)).collect();
        for (n, before) in reports.iter().enumerate() {
            assert_eq!(compare(before, before)["claims"], json!([]));
            for after in &reports[n + 1..] {
                verify(before, after);
            }
        }
    }
}

#[test]
fn a_change_in_p11_reaches_p15_through_conditional_claims() {
    let [before, after] =
        ["WithUnity", "UnityWithoutNecessity"].map(|entry| save("unity", ETHICS, entry));
    let comparison = compare(&before, &after);
    let claim = |name: &str| named(&comparison["claims"], &format!("Ethics.I.Unity.{name}"));
    assert_eq!(
        claim("P13_dem_lost_nature")["outcome"],
        json!({"before": "verified", "after": "conditional"})
    );
    let p15 = claim("P15_dem_mode_being");
    assert_eq!(
        p15["outcome"],
        json!({"before": "conditional", "after": "conditional"})
    );
    assert_eq!(
        changes(p15),
        [
            ("changed", "P14_dem_granted"),
            ("changed", "NotWithoutGround")
        ]
    );
    assert_eq!(
        p15["because"],
        json!(["Readings.ExistenceBridges.EssenceToNecessity"])
    );
}

#[test]
fn a_verdict_can_change_before_any_route_reaches_the_target() {
    let [before, after] =
        ["AxiomsOnly", "WithoutProduction"].map(|entry| save("no-route", ETHICS, entry));
    let comparison = compare(&before, &after);
    let claim = named(&comparison["claims"], "Ethics.I.Substance.P6_C_dem2");
    assert_eq!(
        claim["outcome"],
        json!({"before": "indeterminate", "after": "hermeneutical_leap"})
    );
    assert_eq!(claim["demonstrates"], "Ethics.I.Substance.P6_C");
    assert_eq!(claim["changes"], json!([]));
    assert!(array(&claim["because"]).contains(&json!("Readings.SubstanceBridges.A4_backwards")));
}

#[test]
fn reports_that_cannot_be_compared_are_refused() {
    let test = "refused";
    let garden = save(test, GARDEN, "RainAndWell");
    let priority = save(test, ETHICS, "WithPriority");
    let dir = scratch(test);
    let write = |name: &str, content: &str| {
        let path = dir.join(name);
        fs::write(&path, content).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let original = fs::read_to_string(&garden).unwrap();
    let mut other = read(&garden);
    for module in other["library"]["modules"].as_array_mut().unwrap() {
        for d in module["declarations"].as_array_mut().unwrap() {
            if d["name"] == "Waterings.Rain" {
                d["conclusion"]["negative"] = json!(true);
            }
        }
    }
    let mut broken = read(&garden);
    broken["claims"][0]["warrants"] = json!([99]);
    let cases = [
        (priority, "only one of the reports checks Garden.Cites"),
        (
            write("other.json", &other.to_string()),
            "the reports declare Waterings.Rain differently",
        ),
        (
            write("broken.json", &broken.to_string()),
            "the links of Garden.Rooted do not resolve",
        ),
        (
            write("failed.json", &original.replace("compiled", "syntax_error")),
            "not the report of a successful `check`",
        ),
        (write("text.json", "module Garden"), "cannot compare"),
        (write("list.json", "[]"), "not the report"),
        ("missing.json".to_owned(), "cannot read missing.json"),
    ];
    for (path, message) in &cases {
        let output = hermeneia(&["compare", &garden, path]);
        let errors = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(2), "{path}");
        assert!(errors.contains(message), "{errors}");
        assert_eq!(output.stdout, [] as [u8; 0]);
    }
    for args in [
        &["compare", garden.as_str()][..],
        &["compare", &garden, &garden, &garden],
        &["compare", &garden, &garden, "--json"],
    ] {
        assert_eq!(hermeneia(args).status.code(), Some(2));
    }
}
