//! Follows a broken step through later claims in other files, and tells apart the ways in which a
//! move can go without a verdict (E14-04).

mod lean_cache;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const FIXTURES: &str = "fixtures/broken-steps";
const AWAY: &str = "Voyage.Departure.away";
const MISSED: &str = "Voyage.Absence.missed";
const FAULTY: &str = "impliesElim if_he_sails, ship";
const LAST_STEP: &str = "  step gone: Away(odysseus) by impliesElim if_he_sails, ship\n";

/// A copy of the fixture with passages of its files replaced, each of which must occur once.
fn copy(test: &str, changes: &[(&str, &str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("broken-steps")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for file in fs::read_dir(FIXTURES).unwrap() {
        let path = file.unwrap().path();
        fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap();
    }
    for (module, from, to) in changes {
        let path = dir.join(format!("{module}.hn"));
        let original = fs::read_to_string(&path).unwrap();
        assert_eq!(original.matches(from).count(), 1, "{test}: {from}");
        fs::write(&path, original.replace(from, to)).unwrap();
    }
    dir
}

struct Run {
    report: Value,
    text: String,
    page: String,
}

/// Verifies the entry in `dir`. `programs` comes first in the search path.
fn verify(dir: &Path, code: i32, programs: Option<&Path>) -> Run {
    let mut command = lean_cache::hermeneia();
    command.arg("verify").arg(dir.join("Voyage.hn"));
    let outputs = ["report.json", "report.txt", "report.html"].map(|name| dir.join(name));
    for (option, path) in ["-o", "--text", "--html"].iter().zip(&outputs) {
        command.arg(option).arg(path);
    }
    if let Some(programs) = programs {
        let path = std::env::var_os("PATH").unwrap();
        let all = [programs.to_owned()]
            .into_iter()
            .chain(std::env::split_paths(&path));
        command.env("PATH", std::env::join_paths(all).unwrap());
        command.env("HERMENEIA_NO_CACHE", "1");
    }
    let output = command.output().unwrap();
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(code), "{messages}");
    let [report, text, page] = outputs.map(|path| fs::read_to_string(path).unwrap());
    Run {
        report: serde_json::from_str(&report).unwrap(),
        text,
        page,
    }
}

fn altered(test: &str, changes: &[(&str, &str, &str)]) -> Run {
    verify(&copy(test, changes), 0, None)
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

impl Run {
    fn claim(&self, name: &str) -> &Value {
        let mut moves = array(&self.report["moves"]).iter();
        moves.find(|m| m["claim"] == name).unwrap()
    }

    /// The outcomes, by the last part of each claim's name.
    fn outcomes(&self) -> Vec<(&str, &str)> {
        let moves = array(&self.report["moves"]).iter();
        moves
            .map(|m| {
                let name = m["claim"].as_str().unwrap();
                let local = name.rsplit('.').next().unwrap();
                (local, m["outcome"].as_str().unwrap())
            })
            .collect()
    }
}

/// The line of the program that a problem or diagnostic points to.
fn line_at(dir: &Path, place: &Value) -> String {
    let module = place["module"].as_str().unwrap();
    let text = fs::read_to_string(dir.join(format!("{module}.hn"))).unwrap();
    let line = usize::try_from(place["span"]["line"].as_u64().unwrap()).unwrap();
    text.lines().nth(line - 1).unwrap().to_owned()
}

#[test]
fn a_broken_step_is_followed_across_files() {
    let run = altered("broken", &[]);
    assert_eq!(run.report["status"], "checked");
    assert_eq!(
        run.outcomes(),
        [
            ("away", "rejected_step"),
            ("equipped", "verified"),
            ("missed", "unresolved"),
            ("sought", "unresolved"),
            ("sung", "verified"),
            ("all_are_sought", "unwarranted_in_scope"),
        ]
    );
    let problem = &run.claim(AWAY)["evidence"][0]["problem"];
    assert_eq!(problem["code"], "mismatch");
    assert_eq!(problem["module"], "Voyage.Departure");
    assert_eq!(problem["step"], "gone");
    assert_eq!(
        problem["expected"],
        "Voyage.Terms.Sails(Voyage.Terms.odysseus)"
    );
    assert_eq!(
        problem["actual"],
        "Voyage.Terms.HasAShip(Voyage.Terms.odysseus)"
    );

    // Each dependant names the claim that it waits for, and the one that is broken.
    assert_eq!(run.claim(AWAY)["held_up_by"], json!([]));
    for (name, waits_for) in [(MISSED, AWAY), ("Voyage.sought", MISSED)] {
        let m = run.claim(name);
        assert_eq!(m["evidence"][0]["result"], "waiting");
        assert_eq!(m["evidence"][0]["for"], json!([waits_for]));
        assert_eq!(m["held_up_by"], json!([AWAY]));
        assert_eq!(m["rests_on"], json!([]));
    }
    let (_, sought) = run.text.split_once("Claim sought: UNRESOLVED").unwrap();
    let (sought, _) = sought.split_once("Claim sung").unwrap();
    assert!(sought.contains("The trouble starts at away: REJECTED STEP (at Voyage.Departure:10)"));
    assert!(sought.contains("Problem at Voyage.Departure:18 step gone"));
    let link = "<dt>The trouble starts at</dt>\n<dd><a href=\"#claim-1\">";
    assert_eq!(run.page.matches(link).count(), 2);
}

/// From the broken application forward to what waits for it, and on to a proof that does not.
#[test]
fn the_page_leads_from_the_broken_step_to_an_independent_proof() {
    let page = altered("page", &[]).page;
    let claim = |name: &str| {
        let (_, item) = page.split_once(&format!("<h3>Claim {name}</h3>")).unwrap();
        item.split_once("</section>").unwrap().0
    };
    let field = |name: &str, title: &str| {
        let (_, value) = claim(name).split_once(&format!("<dt>{title}</dt>\n<dd>"))?;
        Some(value.split_once("</dd>").unwrap().0)
    };
    // Only the first broken step has a problem of its own.
    assert_eq!(page.matches("<p class=\"problem\">").count(), 1);
    let away = claim(AWAY);
    assert!(away.contains("<p class=\"problem\">") && away.contains("line 18, column 3"));
    assert!(away.contains("of the Lean file"));
    assert_eq!(field(AWAY, "The trouble starts at"), None);
    for name in [MISSED, "Voyage.sought"] {
        let start = field(name, "The trouble starts at").unwrap();
        assert!(start.starts_with("<a href=\"#claim-1\"><code>away</code></a>"));
        assert!(start.contains(
            "has a problem: step <code>gone</code>, <code>Voyage.Departure</code> line 18, column 3"
        ));
    }
    for (name, evidence, next, outcome) in [
        (AWAY, "by_absence", "missed", "unresolved"),
        (MISSED, "by_loss", "sought", "unresolved"),
        ("Voyage.sought", "by_search", "sung", "verified"),
    ] {
        let waiting = field(name, "Evidence that waits for this claim").unwrap();
        for shown in [evidence, next, outcome] {
            assert!(
                waiting.contains(&format!("<code>{shown}</code>")),
                "{waiting}"
            );
        }
        assert_eq!(waiting.matches("(claim ").count(), 1);
    }
    let settled = field("Voyage.sung", "Settled by").unwrap();
    assert!(settled.contains("<code>by_sailing</code>"));
    assert_eq!(field("Voyage.sung", "The trouble starts at"), None);
}

#[test]
fn another_route_settles_the_claim_without_the_broken_one() {
    let run = altered("route", &[]);
    let sung = run.claim("Voyage.sung");
    assert_eq!(sung["evidence"][0]["result"], "waiting");
    assert_eq!(sung["settled_by"], "Voyage.by_sailing");
    assert_eq!(
        sung["rests_on"],
        json!(["Voyage.Departure.he_sails", "Voyage.sailors_are_sung"])
    );
    assert_eq!(sung["held_up_by"], json!([]));

    // Without it, the claim is as open as the route that is left.
    let program = fs::read_to_string(format!("{FIXTURES}/Voyage.hn")).unwrap();
    let start = program.find("derivation by_sailing").unwrap();
    let end = program.find("claim all_are_sought").unwrap();
    let run = altered("one-route", &[("Voyage", &program[start..end], "")]);
    let sung = run.claim("Voyage.sung");
    assert_eq!(sung["outcome"], "unresolved");
    assert_eq!(sung["held_up_by"], json!([AWAY]));
}

#[test]
fn repairing_the_step_verifies_what_waited_for_it() {
    let repair = [
        ("Voyage.Departure", FAULTY, "impliesElim if_he_sails, sails"),
        (
            "Voyage.Departure",
            "step ship: HasAShip(odysseus) by ground he_has_a_ship\n  step all",
            "step sails: Sails(odysseus) by ground he_sails\n  step all",
        ),
    ];
    let run = altered("repaired", &repair);
    for name in [AWAY, MISSED, "Voyage.sought", "Voyage.sung"] {
        assert_eq!(run.claim(name)["outcome"], "verified", "{name}");
        assert_eq!(run.claim(name)["held_up_by"], json!([]));
    }
    // The leap was never about the broken step. Now it grants nothing unproved.
    let leap = run.claim("Voyage.all_are_sought");
    assert_eq!(leap["outcome"], "unwarranted_in_scope");
    assert_eq!(leap["evidence"][0]["not_verified"], json!([]));
    assert!(!run.text.contains("not verified"));
}

/// A countermodel makes the earlier claims true, so the report says which of them are unproved.
#[test]
fn a_countermodel_says_what_it_grants() {
    let run = altered("granted", &[]);
    let leap = run.claim("Voyage.all_are_sought");
    assert_eq!(leap["settled_by"], "Voyage.someone_at_home");
    assert_eq!(leap["held_up_by"], json!([]));
    let evidence = &leap["evidence"][0];
    assert_eq!(evidence["scope"], json!(["Voyage.sought"]));
    assert_eq!(evidence["not_verified"], json!(["Voyage.sought"]));
    let granted = "True in the model, so it is granted here although it is not verified.";
    assert!(run.text.contains(granted));
    assert!(
        run.page
            .contains("The countermodel grants it all the same.")
    );

    // It makes that claim false if the traveller is not sought, and then it shows nothing.
    let run = altered("no-model", &[("Voyage", "  fact Sought(traveller)\n", "")]);
    let open = run.claim("Voyage.all_are_sought");
    assert_eq!(open["outcome"], "unresolved");
    let problem = &open["evidence"][0]["problem"];
    assert_eq!(problem["code"], "ground_false");
    assert!(
        problem["message"]
            .as_str()
            .unwrap()
            .starts_with("Voyage.sought")
    );
    assert!(!run.text.contains("leap"));
}

/// A step that the conclusion does not need holds nothing up.
#[test]
fn only_a_required_step_waits() {
    let first = "  step sails: Sails(odysseus) by ground he_sails\n";
    let aside = format!("  step aside: Sought(odysseus) by ground sought\n{first}");
    let run = altered("aside", &[("Voyage", first, &aside)]);
    let sung = run.claim("Voyage.sung");
    assert_eq!(sung["settled_by"], "Voyage.by_sailing");
    let used = array(&sung["evidence"][1]["used"]).iter();
    assert!(used.clone().all(|u| u["ground"] != "Voyage.sought"));
    assert_eq!(used.count(), 2);
}

#[test]
fn every_start_of_the_trouble_is_named() {
    // `missed` has a mistake of its own besides the evidence that waits.
    let own = "\nderivation by_guess of missed\n  step he_is: Missed(odysseus) by suppose\n";
    let last = "  step he_is: Missed(odysseus) by impliesElim if_away, gone\n";
    let change = ("Voyage.Absence", last, format!("{last}{own}"));
    let run = altered("two", &[(change.0, change.1, &change.2)]);
    assert_eq!(run.claim(MISSED)["held_up_by"], json!([AWAY]));
    let sought = run.claim("Voyage.sought");
    assert_eq!(sought["held_up_by"], json!([MISSED, AWAY]));

    // A claim that nobody has offered evidence for is where the trouble starts too.
    let program = fs::read_to_string(format!("{FIXTURES}/Voyage.Departure.hn")).unwrap();
    let start = program.find("derivation by_ship").unwrap();
    let end = program.find("claim equipped").unwrap();
    let run = altered("missing", &[("Voyage.Departure", &program[start..end], "")]);
    assert_eq!(run.claim(AWAY)["outcome"], "unresolved");
    assert_eq!(run.claim(AWAY)["evidence"], json!([]));
    assert_eq!(run.claim("Voyage.sought")["held_up_by"], json!([AWAY]));
    assert!(run.text.contains("The trouble starts at away: UNRESOLVED"));
}

/// Each of these spoils one proof. The report still has every other claim.
#[test]
fn a_faulty_proof_is_rejected_where_it_goes_wrong() {
    let ends_early = "";
    let supposes = "  step gone: Away(odysseus) by suppose\n";
    for (test, module, from, to, code, place) in [
        (
            "unfinished",
            "Voyage.Departure",
            LAST_STEP,
            ends_early,
            "wrong_conclusion",
            "step if_he_sails:",
        ),
        (
            "placeholder",
            "Voyage.Departure",
            LAST_STEP,
            supposes,
            "supposition_not_discharged",
            "step gone:",
        ),
        (
            "disabled-rule",
            "Voyage",
            "enable everyElim\n",
            "",
            "rule_not_enabled",
            "step if_he_sails:",
        ),
        (
            "not-assumed",
            "Voyage",
            "assume sailors_are_away\n",
            "",
            "unknown_ground",
            "step all:",
        ),
        (
            "not-cited",
            "Voyage.Departure",
            "he_sails, sailors_are_away\n",
            "he_sails\n",
            "ground_not_cited",
            "step all:",
        ),
    ] {
        let dir = copy(test, &[(module, from, to)]);
        let run = verify(&dir, 0, None);
        let away = run.claim(AWAY);
        assert_eq!(away["outcome"], "rejected_step", "{test}");
        let problem = &away["evidence"][0]["problem"];
        assert_eq!(problem["code"], code, "{test}");
        assert_eq!(problem["module"], "Voyage.Departure");
        assert!(line_at(&dir, problem).contains(place), "{test}");
        if code == "wrong_conclusion" {
            let claim = "Voyage.Terms.Away(Voyage.Terms.odysseus)";
            assert_eq!(problem["expected"], claim);
            assert_ne!(problem["actual"], claim);
        }
        assert_eq!(
            run.claim("Voyage.Departure.equipped")["outcome"],
            "verified"
        );
        for name in [MISSED, "Voyage.sought"] {
            assert_eq!(run.claim(name)["outcome"], "unresolved", "{test}");
        }
    }
}

/// These leave it unclear what is claimed or offered, so nothing is judged and no leap is reported.
#[test]
fn a_faulty_program_is_refused_with_its_place() {
    let step = |reason: &str| format!("  step gone: Away(odysseus) by {reason}\n");
    let terms = "primitive Sails(x: Person)\n";
    for (test, module, from, to, code, place) in [
        (
            "undeclared-rule",
            "Voyage.Departure",
            LAST_STEP,
            step("modusPonens if_he_sails, ship"),
            "unknown_rule",
            "step gone:",
        ),
        (
            "undeclared-axiom",
            "Voyage.Departure",
            LAST_STEP,
            step("ground sailors_vanish"),
            "unbound_name",
            "step gone:",
        ),
        (
            "wrong-number",
            "Voyage.Departure",
            LAST_STEP,
            step("impliesElim ship"),
            "wrong_application",
            "step gone:",
        ),
        (
            "no-reason",
            "Voyage.Departure",
            LAST_STEP,
            "  step gone: Away(odysseus)\n".to_owned(),
            "syntax_error",
            "step gone:",
        ),
        (
            "restricted",
            "Voyage.Terms",
            terms,
            format!("{terms}  only_under dialectical\n"),
            "restricted_sense",
            "commitment he_sails:",
        ),
        (
            "cycle",
            "Voyage.Departure",
            "  from he_has_a_ship, he_sails, sailors",
            "  from away, he_sails, sailors".to_owned(),
            "circular_justification",
            "from away",
        ),
    ] {
        let dir = copy(test, &[(module, from, &to)]);
        let run = verify(&dir, 1, None);
        let status = if code == "syntax_error" {
            code
        } else {
            "declaration_error"
        };
        assert_eq!(run.report["status"], status, "{test}");
        assert!(run.report.get("moves").is_none());
        let diagnostic = &run.report["diagnostics"][0];
        assert_eq!(diagnostic["code"], code, "{test}");
        assert!(
            line_at(&dir, diagnostic).contains(place),
            "{test}: {diagnostic}"
        );
        assert!(run.text.starts_with("No claim was judged.\n"));
        assert!(!run.text.contains("leap") && !run.page.contains("leap"));
    }
}

/// If Lean fails on one proof, only the claims that need it go without a verdict.
#[cfg(unix)]
#[test]
fn a_failure_of_lean_is_isolated_too() {
    use std::os::unix::fs::PermissionsExt;

    let dir = copy("lean-fails", &[]);
    let path = std::env::var_os("PATH").unwrap();
    let real = std::env::split_paths(&path)
        .map(|folder| folder.join("lean"))
        .find(|lean| lean.is_file())
        .unwrap();
    let programs = dir.join("bin");
    fs::create_dir(&programs).unwrap();
    let script = format!(
        "#!/bin/sh\ncase \"$5\" in *Obligation.lean)\n  if grep -q 'by_ship is offered' \"$5\"; \
         then echo 'out of memory' >&2; exit 1; fi;;\nesac\nexec '{}' \"$@\"\n",
        real.display()
    );
    let lean = programs.join("lean");
    fs::write(&lean, script).unwrap();
    fs::set_permissions(&lean, fs::Permissions::from_mode(0o755)).unwrap();

    let run = verify(&dir, 3, Some(&programs));
    assert_eq!(run.report["status"], "backend_error");
    assert_eq!(
        run.outcomes(),
        [
            ("away", "not_judged"),
            ("equipped", "verified"),
            ("missed", "not_judged"),
            ("sought", "not_judged"),
            ("sung", "verified"),
            ("all_are_sought", "unwarranted_in_scope"),
        ]
    );
    let failed = &run.claim(AWAY)["evidence"][0];
    assert_eq!(failed["result"], "backend_error");
    assert!(failed["reason"].as_str().unwrap().contains("out of memory"));
    // The dependant's own evidence was never tried, which is not the same as failing.
    assert_eq!(run.claim(MISSED)["evidence"][0]["result"], "waiting");
    assert_eq!(run.claim("Voyage.sought")["held_up_by"], json!([AWAY]));
}
