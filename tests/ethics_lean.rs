//! Checks the typed reading of *Ethics* I (E19): its quotations and its results in Lean.

mod lean_cache;

use serde_json::Value;

const ENTRY: &str = "fixtures/ethics-lean/PartOne.hn";
const FOLDER: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/ethics-lean");
const PAGE: &str = concat!(env!("CARGO_TARGET_TMPDIR"), "/ethics-lean.html");

fn run(args: &[&str]) -> Value {
    let output = lean_cache::hermeneia()
        .args(args)
        .args(["-I", "library"])
        .output()
        .unwrap();
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!((output.status.code(), messages.as_str()), (Some(0), ""));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// A name without its module.
fn short(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

#[test]
fn the_quotations_are_in_the_edition() {
    let edition = "Elwes=fixtures/ethics/source/part-1.txt";
    let report = run(&["check-sources", ENTRY, "--edition", edition]);
    assert_eq!(report["status"], "passed");
}

#[test]
fn the_reading_covers_part_one_and_shows_what_is_open() {
    // Results of an earlier run must not pass for results of this one.
    let _ = std::fs::remove_dir_all(FOLDER);
    let report = run(&["verify", ENTRY, "--obligations", FOLDER, "--html", PAGE]);
    let moves = array(&report["moves"]);
    let find = |name: &str| moves.iter().find(|m| short(&m["claim"]) == name).unwrap();

    // The propositions are in order, and all but P9 are verified.
    let propositions: Vec<_> = (1..=36).map(|n| format!("P{n}")).collect();
    let found = moves.iter().map(|m| short(&m["claim"]));
    let found: Vec<_> = found
        .filter(|name| propositions.iter().any(|p| p == name))
        .collect();
    assert_eq!(found, propositions);
    for name in found {
        let expected = if name == "P9" {
            "unresolved"
        } else {
            "verified"
        };
        assert_eq!(find(name)["outcome"], expected, "{name}");
    }

    // Two arguments of the Appendix, and one that Spinoza rejects.
    for (name, expected) in [
        ("App6_perfection", "verified"),
        ("App9_authority", "verified"),
        ("App8_stone", "unwarranted_in_scope"),
        ("App2_goal", "unresolved"),
    ] {
        assert_eq!(find(name)["outcome"], expected, "{name}");
    }
    // The opinion that the Appendix refutes is not assumed.
    let assumed = array(&report["assumed"]);
    assert!(!assumed.iter().any(|name| short(name) == "App2_opinion"));

    // A claim without evidence has a file that states it in Lean.
    let open = moves.iter().filter(|m| m["outcome"] != "verified");
    let open: Vec<_> = open.collect();
    for m in &open {
        let target = &m["open_target"];
        assert_eq!(target.is_null(), !array(&m["evidence"]).is_empty());
        if let Some(file) = target["file"].as_str() {
            let lean = std::fs::read_to_string(format!("{FOLDER}/{file}")).unwrap();
            assert!(lean.contains("target := ") && !lean.contains("theorem"));
        }
    }

    // P3 rests on the text alone.
    assert_eq!(
        array(&find("P3")["rests_on"])
            .iter()
            .map(short)
            .collect::<Vec<_>>(),
        ["A5", "A4"]
    );
    // Each proof of P11 is judged by itself, and only the second does without P7.
    let proofs = array(&find("P11")["evidence"]).iter().map(|e| {
        assert_eq!(e["result"], "accepted");
        let uses_p7 = array(&e["used"])
            .iter()
            .any(|u| short(&u["ground"]) == "P7");
        (short(&e["name"]), uses_p7)
    });
    assert_eq!(
        proofs.collect::<Vec<_>>(),
        [("P11_dem1", true), ("P11_dem2", false), ("P11_dem3", true)]
    );
    let page = std::fs::read_to_string(PAGE).unwrap();
    the_rule_totals_are_those_of_the_derivations(&report, &page);
    p11_leads_to_its_grounds_and_back(&page);
    a_word_leads_to_a_sense_its_uses_and_lean(&page);
    late_claims_lead_back_to_early_ones(&page);
    let listed = between(&page, "<p id=\"open-claims\">", "</p>");
    assert_eq!(listed.matches("href=").count(), open.len());
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text.split_once(start).expect(start);
    rest.split_once(end).expect(end).0
}

fn the_rule_totals_are_those_of_the_derivations(report: &Value, page: &str) {
    // Every derivation of this reading is accepted.
    let declarations = array(&report["modules"])
        .iter()
        .flat_map(|m| array(&m["declarations"]));
    let steps: Vec<_> = declarations
        .filter(|d| d["role"] == "derivation")
        .flat_map(|d| array(&d["steps"]))
        .collect();
    for rule in array(&report["enabled_rules"]) {
        let rule = rule.as_str().unwrap();
        let applies = steps.iter().filter(|s| s["reason"]["rule"] == rule);
        let total = applies.count();
        let title = format!("<h3>Rule <code>{rule}</code></h3>");
        let section = between(page, &title, "</section>");
        assert!(section.contains("To write it</dt>") && section.contains("For example"));
        let (_, section) = section.split_once("<p>Applications in").unwrap();
        assert!(total > 1, "{rule}");
        assert!(section.contains(&format!("accepted derivations: {total}</p>")));
        assert_eq!(section.matches("href=\"#step-").count(), total, "{rule}");
        assert_eq!(section.matches("href=\"#lean-").count(), total, "{rule}");
    }
}

fn p11_leads_to_its_grounds_and_back(page: &str) {
    let section = |name: &str| {
        let title = format!("<h3>Claim Ethics.I.{name}</h3>");
        between(page, &title, "</section>")
    };
    let p11 = section("Existence.P11");
    for proof in ["P11_dem1", "P11_dem2", "P11_dem3"] {
        assert!(p11.contains(&format!("<h4>Derivation Proofs.P7toP11.{proof}</h4>")));
    }
    let p7 = between(section("Existence.P7"), "What depends on it</dt>", "</dd>");
    assert!(p7.contains("<code>P11_dem1</code></a> and <a"));
    assert!(p7.contains("<code>P11_dem3</code>") && !p7.contains("P11_dem2"));
    // P8 cites P7, but its derivation does without it.
    assert!(p7.contains("<code>P8</code></a> (only cites it)"));
}

/// `divisible` is in the index, with its module, uses in several sections and a checked step.
fn a_word_leads_to_a_sense_its_uses_and_lean(page: &str) {
    let index = between(page, "<h2 id=\"index\">", "</table>");
    let row = between(index, "<br>divisible</td>", "</tr>");
    assert!(row.contains("<code>import Std.Parts</code>"));
    assert!(row.contains("<code>P12</code>") && row.contains("<code>P15_n_reply</code>"));
    let sense = between(page, "<h3>Std.Parts.Divisible</h3>", "</section>");
    assert!(sense.contains("substance can be divided") && sense.contains("A checked step: <a"));
    let file = "23-Proofs.P12toP15.P13_C_steps.lean";
    assert!(page.contains(&format!("<a href=\"./ethics-lean/{file}\">")));
    assert!(std::path::Path::new(FOLDER).join(file).exists());
}

/// P18 leads to P15 through `P17_dem_in_god`, and a step of the Appendix to its line in Lean.
fn late_claims_lead_back_to_early_ones(page: &str) {
    let section = |name: &str| {
        let title = format!("<h3>Claim Ethics.I.{name}</h3>");
        between(page, &title, "</section>")
    };
    assert!(section("Production.P18").contains("<code>P17_dem_in_god</code>"));
    assert!(section("Production.P17_dem_in_god").contains("<code>P15</code>"));
    let appendix = section("Appendix.App9_authority");
    assert!(appendix.contains("<h4>Derivation Proofs.Appendix.App9_authority_steps</h4>"));
    assert!(appendix.contains("id=\"lean-") && appendix.contains("href=\"#lean-"));
}

#[test]
fn sections_share_a_library_definition() {
    let name = "Std.Causation.CausedFromOutside";
    let report = run(&["vocabulary", name, "-I", "fixtures/ethics-lean", "--json"]);
    let text = report.to_string();
    for claim in [
        "Ethics.I.Propositions.P6_C",
        "Ethics.I.Existence.P8_n2_several",
    ] {
        assert!(text.contains(claim), "{claim}");
    }
}
