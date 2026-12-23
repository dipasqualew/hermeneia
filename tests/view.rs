//! Opens saved reports as a page with `hermeneia view` (E11-01), alone or in pairs (E11-05).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, EXIT_USAGE, run};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const GLANCE: &str = "fixtures/translations/backward-glance";

/// Runs `hermeneia` and returns the exit code, stdout and stderr.
fn hermeneia(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let (mut out, mut err) = (vec![], vec![]);
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn fixture(path: &str) -> String {
    format!("{ROOT}/{path}")
}

/// A file of the test's own, alone in its directory. Each test uses a different `name`.
fn alone(name: &str, contents: impl AsRef<[u8]>) -> String {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("view")
        .join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("report.json");
    fs::write(&path, contents).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The page for the report at `path`, after checking what holds for every page.
fn view(path: &str) -> String {
    let before = fs::read(path).unwrap();
    let (code, page, err) = hermeneia(&["view", path]);
    assert_eq!((code, err.as_str()), (EXIT_OK, ""), "{path}");
    assert_eq!(fs::read(path).unwrap(), before, "{path} changed");
    check_page(path, &page);
    page
}

/// Checks that a page loads nothing and that each of its links leads to one place in it.
fn check_page(path: &str, page: &str) {
    assert!(page.contains("default-src 'none'"));
    for active in [
        "<script", "<img", "<link", "<iframe", "http://", "https://", "src=",
    ] {
        assert!(!page.contains(active), "{path}: {active}");
    }
    let mut ids = BTreeMap::new();
    for id in page.split(" id=\"").skip(1) {
        *ids.entry(id.split('"').next().unwrap()).or_insert(0) += 1;
    }
    for link in page.split("href=\"").skip(1) {
        let target = link.split('"').next().unwrap();
        let id = target.strip_prefix('#').expect("links stay in the page");
        assert_eq!(ids.get(id), Some(&1), "{path}: {target}");
    }
}

/// The page for a report that is not saved in the repository.
fn view_value(name: &str, report: &Value) -> String {
    view(&alone(name, report.to_string()))
}

/// Follows the link called `name` in a list, checks that its item leads back there, and returns the
/// row and the item.
fn select<'a>(page: &'a str, name: &str) -> (&'a str, &'a str) {
    let end = format!("\">{name}</a>");
    let row = page
        .lines()
        .find(|line| line.starts_with("<li id=") && line.contains(&end))
        .unwrap_or_else(|| panic!("no row for {name}"));
    let id = between(row, "href=\"#", "\"");
    let item = between(
        page,
        &format!("<section class=\"item\" id=\"{id}\">"),
        "</section>",
    );
    let back = between(item, "<p><a href=\"#", "\">Back to the list");
    let back = back.rsplit("href=\"#").next().unwrap();
    assert!(row.starts_with(&format!("<li id=\"{back}\">")), "{name}");
    (row, item)
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text
        .split_once(start)
        .unwrap_or_else(|| panic!("no {start}"));
    rest.split_once(end).unwrap().0
}

/// The value of a field, as HTML.
fn field<'a>(part: &'a str, name: &str) -> &'a str {
    between(part, &format!("<dt>{name}</dt>\n<dd>"), "</dd>")
}

/// Checks that `path` is refused with a message that names it, and returns the message.
fn refused(path: &str) -> String {
    let (code, out, err) = hermeneia(&["view", path]);
    assert_eq!((code, out.as_str()), (EXIT_USAGE, ""), "{path}");
    let message = err.split_once("hermeneia: error: ").unwrap().1.trim_end();
    assert!(message.contains(path), "{message}");
    message.to_owned()
}

#[test]
fn the_leap_can_be_selected_in_the_narration() {
    // A copy with nothing beside it, so the page can only come from the report.
    let report = fs::read(fixture(&format!("{GLANCE}/report.json"))).unwrap();
    let page = view(&alone("narration", report));
    assert!(field(&page, "Status").starts_with("<code>compiled</code>"));
    assert!(field(&page, "Reading").starts_with("<code>orpheus</code>"));
    assert_eq!(field(&page, "Version"), "<code>1</code>");
    assert_eq!(field(&page, "Disabled rules"), "None");
    assert!(field(&page, "Scope").starts_with("<code>adjacent_forward</code>"));
    assert!(page.contains("<h2>Diagnostics</h2>\n<p>None.</p>"));

    let (row, item) = select(&page, "A2 → A3");
    assert!(row.contains("hermeneutical_leap"));
    assert!(item.contains("He lost her again."));
    assert!(item.contains("Therefore love always destroys what it loves."));
    assert_eq!(field(item, "Outcome"), "<code>hermeneutical_leap</code>");
    assert_eq!(field(item, "Reason"), "No matching rule in orpheus v1");

    let (_, licensed) = select(&page, "A1 → A2");
    assert_eq!(field(licensed, "Rule"), "<code>return_condition</code>");
    assert!(!page.contains("A1 → A3"));

    let (_, atom) = select(&page, "A3");
    assert_eq!(
        field(atom, "Expression"),
        "<code>universal_claim(&quot;love always destroys what it loves&quot;)</code>"
    );
    assert_eq!(field(atom, "In the program"), "line 8, column 1");
}

#[test]
fn the_claim_can_be_selected_in_the_reconstruction() {
    let claim = "LoveDestroys.Argument.LoveAlwaysDestroys";
    for (entry, enabled, outcome) in [
        ("Argument", "None", "hermeneutical_leap"),
        (
            "WithProposal",
            "<a href=\"#assumption-1\"><code>LoveDestroys.WithProposal.LossCountsAsDestruction\
             </code></a>, <a href=\"#assumption-2\"><code>LoveDestroys.WithProposal.\
             OneCaseShowsAll</code></a>",
            "verified",
        ),
    ] {
        let page = view(&fixture(&format!("{GLANCE}/expected.{entry}.check.json")));
        assert_eq!(
            field(&page, "Entry module"),
            format!("<code>LoveDestroys.{entry}</code>")
        );
        assert_eq!(field(&page, "Enabled assumptions"), enabled);
        assert!(field(&page, "Scope").starts_with("<code>explicit_steps</code>"));
        let (row, item) = select(&page, claim);
        assert!(row.contains(outcome), "{row}");
        assert_eq!(field(item, "Outcome"), format!("<code>{outcome}</code>"));
        assert_eq!(
            field(item, "Target"),
            "<code>LoveDestroys.Terms.LoveDestroys(x, y)</code>"
        );
    }
}

/// The page for what `check` says of an entry module, with its exit code.
fn view_check(name: &str, entry: &str) -> (u8, String) {
    let library = fixture("library");
    let (code, report, _) = hermeneia(&["check", &fixture(entry), "-I", &library]);
    (code, view(&alone(name, report)))
}

/// `html` without its tags.
fn text(html: &str) -> String {
    let pieces = html.split('<').enumerate();
    let pieces = pieces.map(|(n, piece)| match piece.split_once('>') {
        Some((_, text)) if n > 0 => text,
        _ => piece,
    });
    pieces.collect()
}

#[test]
fn a_claim_shows_its_words_and_the_principles_behind_its_warrant() {
    let argument = view(&fixture(&format!("{GLANCE}/expected.Argument.check.json")));
    let proposal = view(&fixture(&format!(
        "{GLANCE}/expected.WithProposal.check.json"
    )));
    assert!(field(&argument, "Checker").contains("Lean has not judged these claims"));

    let step = "LoveDestroys.Argument.LossIsDestructionByLove";
    let conclusion = "LoveDestroys.Argument.LoveAlwaysDestroys";
    for page in [&argument, &proposal] {
        let (_, item) = select(page, step);
        assert!(item.contains("The module quotes no words for this."));
        assert!(field(item, "Note").starts_with(
            "An intermediate step supplied by the translator. Missing: that love was at work"
        ));
        let (_, item) = select(page, conclusion);
        assert!(item.contains(
            "<blockquote dir=\"auto\">Therefore love always destroys what it loves.</blockquote>"
        ));
        assert_eq!(
            field(item, "Declared at"),
            "<code>LoveDestroys.Argument</code> line 9, column 1"
        );
        assert_eq!(
            field(item, "Hypotheses"),
            "<code>Stories.BackwardGlance.loses_again(a, b)</code>, \
             <code>LoveDestroys.Terms.Loves(x, y)</code>"
        );
        // There are no propositions here for it to demonstrate.
        assert!(!item.contains("Demonstrates"));
    }

    let (_, leap) = select(&argument, conclusion);
    assert!(part(leap, "Warrants").contains("None. No written step gives the target."));
    let steps = part(leap, "Written steps");
    assert!(steps.contains("not verified, because it relies on a claim that is not"));
    assert!(steps.contains("Gives nothing. No enabled assumption applies to these premises."));

    let (_, verified) = select(&proposal, conclusion);
    let warrants = part(verified, "Warrants");
    assert_eq!(warrants.matches("<dl>").count(), 1);
    assert_eq!(
        text(field(warrants, "Fact 3, from line 13")),
        "LoveDestroys.Terms.LoveDestroys(x, y) by the assumption \
         LoveDestroys.WithProposal.OneCaseShowsAll: verified"
    );
    assert_eq!(
        text(field(warrants, "Assumptions used")),
        "LoveDestroys.WithProposal.LossCountsAsDestruction, \
         LoveDestroys.WithProposal.OneCaseShowsAll"
    );
    assert_eq!(field(warrants, "Unresolved claims on its routes"), "None");
    let (row, assumption) = select(&proposal, "LoveDestroys.WithProposal.OneCaseShowsAll");
    assert!(row.contains("</a> enabled: "));
    assert!(field(assumption, "Note").starts_with("PROPOSED by the translator."));
}

#[test]
fn a_proposition_leads_to_its_demonstrations_and_has_no_verdict() {
    let (code, page) = view_check("unity", "fixtures/ethics/WithUnity.hn");
    assert_eq!(code, EXIT_OK);
    let whole = "Ethics.I.Unity.P15_dem";
    let being = "Ethics.I.Unity.P15_dem_mode_being";

    let (row, proposition) = select(&page, "Ethics.I.Unity.P15");
    for verdict in ["verified", "conditional", "indeterminate", "leap"] {
        assert!(!row.contains(verdict), "{row}");
    }
    assert!(!proposition.contains("<dt>Outcome</dt>"));
    assert!(proposition.contains("A proposition as a whole has no outcome."));
    let demonstrations = text(part(proposition, "Demonstrations"));
    assert_eq!(demonstrations.matches("Ethics.I.Unity.").count(), 1);
    assert!(demonstrations.contains(&format!("{whole} indeterminate I P15 dem — therefore")));
    let others = text(part(proposition, "Other claims from the same place"));
    assert_eq!(others.matches("Ethics.I.Unity.").count(), 9);
    assert!(others.contains(&format!("{being} conditional I P15 dem — modes")));
    // `I P6 C dem 1` belongs to the corollary, and `I P15` is not a part of `I P1`.
    let (_, sixth) = select(&page, "Ethics.I.Substance.P6");
    assert!(!sixth.contains("P6_C"));

    let (row, item) = select(&page, whole);
    assert!(row.contains("indeterminate"));
    assert_eq!(
        field(item, "Target"),
        "None. The statement was not translated."
    );
    assert!(part(item, "Warrants").contains("Without a target, nothing can be a warrant."));
    assert_eq!(text(field(item, "Demonstrates")), "Ethics.I.Unity.P15");
    assert_eq!(
        text(field(item, "Cited by the text")),
        "Ethics.I.Unity.P14, Ethics.I.Definitions.Substance, Ethics.I.Definitions.ModeOf, \
         Ethics.I.Axioms.A1. A citation is not a step and supports nothing by itself."
    );
    assert!(!part(item, "Written steps").contains("P14"));

    let (row, item) = select(&page, being);
    assert!(row.contains("conditional"));
    assert!(field(item, "Demonstrates").starts_with("No proposition."));
    let warrants = part(item, "Warrants");
    assert!(field(warrants, "Fact 9, from line 112").contains("not verified"));
    assert_eq!(
        text(field(warrants, "Unresolved claims on its routes")),
        "Ethics.I.Existence.P11_dem1, Ethics.I.Existence.P11_dem2, Ethics.I.Substance.P4_dem"
    );
    assert!(
        text(part(item, "Written steps")).contains("apply Ethics.I.Unity.P14_dem_granted from")
    );
}

#[test]
fn what_a_report_leaves_out_is_said_to_be_missing() {
    let path = fixture(&format!("{GLANCE}/expected.WithProposal.check.json"));
    let mut report: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    report["claims"][0]["claim"] = json!("Elsewhere.Claim");
    report["claims"][1]["warrants"] = json!([99]);
    let page = view_value("missing-parts", &report);
    let (_, item) = select(&page, "Elsewhere.Claim");
    assert!(item.contains("The report does not declare this claim"));
    let (_, item) = select(&page, "LoveDestroys.Argument.LoveAlwaysDestroys");
    assert_eq!(
        text(field(item, "Missing")),
        "Fact 99, which is missing from LoveDestroys.Argument.LoveAlwaysDestroys"
    );
}

/// The fact with this number in the item of a claim. Its anchor must be in that item.
fn fact<'a>(page: &'a str, claim: &str, id: usize) -> &'a str {
    let (_, item) = select(page, claim);
    let start = format!("<h5>Fact {id}: ");
    let mut facts = item.split("<div class=\"fact\" ");
    let found = facts.find(|part| part.contains(&start));
    let found = found.unwrap_or_else(|| panic!("no fact {id} in {claim}"));
    between(found, "\">", "</div>")
}

/// Follows the link with this text in `part` to a fact.
fn follow<'a>(page: &'a str, part: &str, name: &str) -> &'a str {
    let (before, _) = part.split_once(&format!("\">{name}</a>")).unwrap();
    let id = before.rsplit("href=\"#").next().unwrap();
    between(page, &format!("<div class=\"fact\" id=\"{id}\">"), "</div>")
}

/// The required premises of a fact, each with its standing and its alternatives, without tags.
fn premises(fact: &str) -> Vec<(String, Vec<String>)> {
    let list = between(fact, "<ol>\n", "</ol>");
    let groups = list.split("</ul>\n</li>\n").filter(|g| !g.is_empty());
    let groups = groups.map(|group| {
        let (premise, supports) = group.split_once("<ul>\n").unwrap();
        let supports = supports.split("</li>\n").filter(|s| !s.is_empty());
        (
            text(premise).trim().to_owned(),
            supports.map(text).collect(),
        )
    });
    groups.collect()
}

#[test]
fn a_part_of_p15_is_followed_to_p4_and_back_to_the_alternatives() {
    let (_, page) = view_check("walk", "fixtures/ethics/WithUnity.hn");
    let being = "Ethics.I.Unity.P15_dem_mode_being";
    let warrants = part(select(&page, being).1, "Warrants");
    assert!(text(field(warrants, "Definitions used")).contains("Ethics.I.Definitions.ModeOf"));
    let ninth = follow(&page, field(warrants, "Follow the proof"), "Fact 9");
    let steps = part(select(&page, being).1, "Written steps");
    assert_eq!(ninth, follow(&page, steps, "Fact 9"));
    assert!(field(ninth, "Written at").contains("line 112"));

    let eighth = follow(&page, field(ninth, "Required premises"), "Fact 8");
    assert_eq!(
        field(eighth, "Bindings"),
        "<code>g = g</code>, <code>s = s</code>"
    );
    let earlier = field(eighth, "Earlier claim");
    assert!(text(earlier).starts_with("Ethics.I.Unity.P14_dem_granted, conditional."));

    // P14 needs four premises. Only the second has alternatives.
    let p14 = follow(&page, earlier, "Fact 9");
    assert!(field(p14, "Written at").contains("line 77"));
    let groups = premises(p14);
    let counts: Vec<_> = groups.iter().map(|(_, supports)| supports.len()).collect();
    assert_eq!(counts, [1, 3, 1, 1]);
    let (premise, alternatives) = &groups[1];
    assert_eq!(
        premise,
        "Ethics.I.Definitions.NecessarilyExists(g): satisfied by a verified support. \
         3 alternative supports:"
    );
    for (support, name, standing) in [
        (&alternatives[0], "P11_dem1", "not verified"),
        (&alternatives[1], "P11_dem1_directly", "verified"),
        (&alternatives[2], "P11_dem2", "not verified"),
    ] {
        let expected = format!("by the claim Ethics.I.Existence.{name}: {standing}");
        assert!(support.contains(&expected), "{support}");
        let ends = support.contains("ends at a claim without a warrant");
        assert_eq!(ends, standing == "not verified");
    }
    assert!(groups[3].0.contains("not satisfied by a verified support"));

    // One branch stops at P4, which says why.
    let p5 = follow(&page, field(p14, "Required premises"), "Fact 8");
    let p5 = follow(&page, field(p5, "Earlier claim"), "Fact 5");
    let p4 = follow(&page, field(p5, "Required premises"), "Fact 4");
    let end = text(field(p4, "Earlier claim"));
    assert!(end.starts_with("Ethics.I.Substance.P4_dem, indeterminate. The route ends there"));
    assert!(end.contains("The checker has no cases and no such exhaustive claims."));

    // The way back, from claim to claim and to the verified alternative.
    let back = part(select(&page, "Ethics.I.Substance.P4_dem").1, "Applied by");
    assert_eq!(follow(&page, back, "Fact 4"), p4);
    let back = part(
        select(&page, "Ethics.I.Unity.P14_dem_granted").1,
        "Applied by",
    );
    assert_eq!(follow(&page, back, "Fact 8"), eighth);
    let direct = follow(&page, field(p14, "Required premises"), "Fact 6");
    assert!(text(field(direct, "Earlier claim")).contains("P11_dem1_directly, verified."));
}

#[test]
fn a_joint_step_shows_its_premises_and_not_the_combinations() {
    let (_, page) = view_check("joint", "fixtures/proof-paths/Paths.hn");
    let joint = fact(&page, "Paths.Joint", 6);
    let groups = premises(joint);
    assert_eq!(groups.len(), 2);
    for ((premise, supports), name) in groups.iter().zip(["Root(p)", "Stem(q)"]) {
        assert!(premise.contains(name) && premise.contains(": satisfied by a verified support"));
        assert_eq!(supports.len(), 2);
        assert!(supports[0].contains(": verified"));
        assert!(supports[1].contains(": not verified"));
    }
    // One verified route, down to a hypothesis.
    let grows = follow(&page, joint, "Fact 2");
    let end = follow(&page, field(grows, "Required premises"), "Fact 0");
    assert!(field(end, "Required premises").contains("ends at this hypothesis"));
    // One that ends at the gap, through a claim that has none of its own.
    let pending = follow(&page, joint, "Fact 5");
    let pending = follow(&page, field(pending, "Earlier claim"), "Fact 2");
    let gap = follow(&page, field(pending, "Required premises"), "Fact 1");
    assert!(field(gap, "Earlier claim").contains("The route ends there"));

    // An unused step, and a shared proof that is described once.
    let unused = fact(&page, "Paths.Earlier.Tall", 1);
    assert!(field(unused, "Used by").starts_with("None. It is on no route to the target"));
    let tall = select(&page, "Paths.Earlier.Tall").1;
    assert!(!field(tall, "Assumptions used").contains("Unused"));
    assert_eq!(
        page.matches("<h3>Claim Paths.Earlier.Shared</h3>").count(),
        1
    );
    let reuse = fact(&page, "Paths.Reuse", 2);
    assert_eq!(
        field(reuse, "Bindings"),
        "<code>p = b</code>, <code>q = a</code>"
    );
    assert_eq!(
        follow(&page, field(reuse, "Earlier claim"), "Fact 6"),
        joint
    );
}

#[test]
fn a_broken_link_is_named_in_its_own_claim() {
    let entry = fixture("fixtures/proof-paths/Paths.hn");
    let (_, report, _) = hermeneia(&["check", &entry]);
    let mut report: Value = serde_json::from_str(&report).unwrap();
    let claims = report["claims"].as_array_mut().unwrap();
    let find = |claims: &[Value], name: &str| claims.iter().position(|c| c["claim"] == name);
    let joint = find(claims, "Paths.Joint").unwrap();
    // `Tall` has a fact 2 as well, which must not stand in for the missing one.
    claims[joint]["facts"].as_array_mut().unwrap().remove(2);
    let tall = find(claims, "Paths.Earlier.Tall").unwrap();
    claims[tall]["warrants"] = json!([7]);
    let page = view_value("broken-link", &report);

    let missing = "Fact 2, which is missing from Paths.Joint";
    let sixth = fact(&page, "Paths.Joint", 6);
    let (premise, supports) = &premises(sixth)[0];
    assert!(premise.contains("no verified support found, and the report is missing one"));
    assert_eq!(supports[0], missing);
    // The numbers after the gap still lead to the right facts.
    assert!(follow(&page, sixth, "Fact 3").contains("<h5>Fact 3: "));
    let fourth = text(field(fact(&page, "Paths.Joint", 4), "Earlier claim"));
    assert!(fourth.ends_with("Fact 7, which is missing from Paths.Earlier.Tall"));
}

/// The part of an item under a heading, such as the atom that a move goes `From`.
fn part<'a>(item: &'a str, heading: &str) -> &'a str {
    let rest = item
        .split("<h4>")
        .find(|part| part.starts_with(heading))
        .unwrap_or_else(|| panic!("no {heading}"));
    rest.split_once("</h4>").unwrap().1
}

/// The names of the moves in the list, in order.
fn listed_moves(page: &str) -> Vec<&str> {
    page.lines()
        .filter(|line| line.starts_with("<li id=\"move-"))
        .map(|line| between(line, "\">", "</a>").rsplit('>').next().unwrap())
        .collect()
}

fn unassessed(page: &str) -> &str {
    between(page, "<h2>Unassessed pairs</h2>", "<section")
}

#[test]
fn a_marked_leap_and_a_licensed_move_show_their_evidence() {
    let page = view(&fixture(&format!("{GLANCE}/report.json")));

    let (_, licensed) = select(&page, "A1 → A2");
    assert!(!licensed.contains("Inference markers"));
    let warrant = part(licensed, "Assessment");
    for (name, value) in [
        ("Kind", "<code>narrative_consequence</code>"),
        ("Rule", "<code>return_condition</code>"),
        (
            "Gloss",
            "Looking back at the person being rescued before reaching daylight causes the rescuer \
             to lose that person again.",
        ),
        (
            "Condition",
            "<code>looks_back_before_daylight(x, y) =&gt; loses_again(x, y)</code>",
        ),
        (
            "Bindings",
            "<code>x = Orpheus</code>, <code>y = Eurydice</code>",
        ),
        (
            "Supporting atoms",
            "<a href=\"#atom-1\">A1</a> <q dir=\"auto\">Orpheus looked back at Eurydice before \
             they reached daylight.</q>",
        ),
    ] {
        assert_eq!(field(warrant, name), value);
    }

    let (_, leap) = select(&page, "A2 → A3");
    assert!(!part(leap, "From").contains("Inference markers"));
    let markers = field(part(leap, "To"), "Inference markers");
    assert!(markers.starts_with("<q dir=\"auto\">Therefore</q>."));
    assert!(!part(leap, "Assessment").contains("<dt>Rule</dt>"));

    assert_eq!(listed_moves(&page), ["A1 → A2", "A2 → A3"]);
    assert!(unassessed(&page).contains("<li>From A1 to <a href=\"#atom-3\">A3</a></li>"));
    assert_eq!(unassessed(&page).matches("<li>").count(), 1);

    let (_, atom) = select(&page, "A2");
    assert!(atom.contains(
        "<p>Moves: <a href=\"#move-1\">A1 → A2</a>, <a href=\"#move-2\">A2 → A3</a></p>"
    ));
}

#[test]
fn disabling_the_rule_changes_only_the_assessment() {
    let program = fixture(&format!("{GLANCE}/program.hn"));
    let compile = ["compile", &program, "--hermeneutic", "orpheus"];
    let (_, report, _) =
        hermeneia(&[&compile[..], &["--disable-rule", "return_condition"]].concat());
    let control = view(&alone("disabled-rule", report));
    assert_eq!(
        field(&control, "Disabled rules"),
        "<code>return_condition</code>"
    );
    let page = view(&fixture(&format!("{GLANCE}/report.json")));
    for atom in ["A1", "A2", "A3"] {
        assert_eq!(select(&control, atom), select(&page, atom));
    }
    for name in ["A1 → A2", "A2 → A3"] {
        let (_, item) = select(&control, name);
        for end in ["From", "To"] {
            assert_eq!(part(item, end), part(select(&page, name).1, end));
        }
        let assessment = part(item, "Assessment");
        assert_eq!(
            field(assessment, "Outcome"),
            "<code>hermeneutical_leap</code>"
        );
        assert_eq!(
            field(assessment, "Reason"),
            "No matching rule in orpheus v1"
        );
    }
}

#[test]
fn doubts_and_warnings_stay_with_their_atoms() {
    let page = view(&fixture("fixtures/translations/encheiridion/report.json"));
    let atoms = ["A1", "A2", "A3", "A4", "A5"].map(|id| select(&page, id).1);
    let having = |name: &str| atoms.map(|atom| atom.contains(&format!("<dt>{name}</dt>")));
    assert_eq!(having("Uncertainties"), [true, false, true, true, true]);
    assert_eq!(having("Warnings"), [true; 5]);
    assert_eq!(
        having("Inference markers"),
        [false, false, false, true, true]
    );
    for atom in atoms {
        assert_eq!(atom.matches("<code>W001</code>").count(), 1);
    }
    assert!(field(atoms[3], "Uncertainties").contains(
        "<li>reference: &quot;it&quot; is taken to be death and &quot;so&quot; to be terrible.</li>"
    ));
    assert_eq!(
        field(atoms[0], "Expression"),
        "<code>not(disturbed_by(Men, &quot;the things which happen&quot;))</code>"
    );

    let moves = listed_moves(&page);
    assert_eq!(moves, ["A1 → A2", "A2 → A3", "A3 → A4", "A4 → A5"]);
    for name in moves {
        assert!(select(&page, name).0.contains("hermeneutical_leap"));
    }
    let (_, item) = select(&page, "A3 → A4");
    assert!(!part(item, "From").contains("Inference markers"));
    let marker = field(part(item, "To"), "Inference markers");
    assert!(marker.starts_with("<q dir=\"auto\">for</q>. The report does not say which atom"));
    assert!(!page.contains("Supporting atoms"));
    assert!(!page.contains("A4 → A3"));
    assert!(
        unassessed(&page).contains("No later atom is assessed as a ground for an earlier one.")
    );
}

#[test]
fn opaque_words_explain_an_indeterminate_move() {
    let page = view(&fixture("fixtures/opaque/expected.report.json"));
    for name in ["A1 → A2", "A2 → A3"] {
        let (row, item) = select(&page, name);
        assert!(row.contains("indeterminate"));
        let assessment = part(item, "Assessment");
        assert_eq!(field(assessment, "Outcome"), "<code>indeterminate</code>");
        assert_eq!(
            field(assessment, "Opaque atoms"),
            "<a href=\"#atom-2\">A2</a> <q dir=\"auto\">The dark closed like water.</q>"
        );
        assert_eq!(
            field(assessment, "Reason"),
            "Cannot be assessed: A2 contains opaque text"
        );
    }
    let (_, atom) = select(&page, "A2");
    assert_eq!(
        field(atom, "Expression"),
        "<code>opaque(&quot;the dark closed like water&quot;)</code>"
    );
    assert!(
        unassessed(&page)
            .contains("<li>From A1 to <a href=\"#atom-3\">A3</a>, <a href=\"#atom-4\">A4</a></li>")
    );
}

#[test]
fn a_move_with_two_warrants_is_one_item() {
    let page = view(&fixture("fixtures/ship/expected.service.report.json"));
    assert_eq!(page.matches("<li id=\"move-").count(), 14);
    let (_, item) = select(&page, "A9 → A10");
    let warrants: Vec<_> = part(item, "Assessment").split("<dl>").skip(1).collect();
    assert_eq!(warrants.len(), 2);
    for (warrant, kind, rule, gloss) in [
        (
            warrants[0],
            "continuity_of_service",
            "name_goes_with_work",
            "The ground is the work.",
        ),
        (
            warrants[1],
            "continuity_of_record",
            "entry_is_kept",
            "The ground is what the clerks do.",
        ),
    ] {
        assert_eq!(field(warrant, "Kind"), format!("<code>{kind}</code>"));
        assert_eq!(field(warrant, "Rule"), format!("<code>{rule}</code>"));
        assert!(field(warrant, "Gloss").starts_with(gloss));
        assert_eq!(
            field(warrant, "Bindings"),
            "<code>x = Repaired</code>, <code>y = Original</code>"
        );
        assert!(field(warrant, "Supporting atoms").contains("without missing a season."));
    }
    // The two locations are told apart.
    let from = part(item, "From");
    assert_eq!(
        field(from, "In the passage"),
        "from character 395 up to, but not including, 473, counted from 0"
    );
    assert_eq!(field(from, "In the program"), "line 22, column 1");
}

#[test]
fn moves_follow_the_atoms_and_not_the_file() {
    let text = fs::read_to_string(fixture("fixtures/ship/expected.service.report.json")).unwrap();
    let mut report: Value = serde_json::from_str(&text).unwrap();
    report["relationships"].as_array_mut().unwrap().reverse();
    // What a later version might leave out or not know.
    report.as_object_mut().unwrap().remove("unassessed");
    report["hermeneutic"]["rules"].as_array_mut().unwrap().pop();
    let page = view_value("reversed", &report);
    let original = view(&fixture("fixtures/ship/expected.service.report.json"));
    assert_eq!(listed_moves(&page), listed_moves(&original));
    assert_eq!(unassessed(&page), unassessed(&original));
    let (_, item) = select(&page, "A9 → A10");
    let first = part(item, "Assessment");
    assert_eq!(field(first, "Rule"), "<code>entry_is_kept</code>");
    assert_eq!(
        field(first, "Gloss"),
        "The report does not describe this rule."
    );
}

#[test]
fn a_single_atom_can_be_inspected_without_moves() {
    let program = alone("one-atom-program", "A1 loses_again(Orpheus, Eurydice)\n");
    let (code, report, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    assert_eq!(code, EXIT_OK);
    let page = view(&alone("one-atom", report));
    assert!(page.contains("The report has no moves."));
    let (_, atom) = select(&page, "A1");
    assert_eq!(
        field(atom, "Expression"),
        "<code>loses_again(Orpheus, Eurydice)</code>"
    );
    assert!(atom.contains("quotes no words"));
}

#[test]
fn a_syntax_error_is_shown_without_an_assessment() {
    let program = fixture("fixtures/backward-glance/malformed.hn");
    let (code, report, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    assert_eq!(code, EXIT_SYNTAX);
    let page = view(&alone("syntax-error", report));
    assert!(field(&page, "Status").starts_with("<code>syntax_error</code>"));
    assert_eq!(field(&page, "Version"), "<code>1</code>");
    assert_eq!(field(&page, "Scope"), "None. Nothing was assessed.");
    assert!(page.contains(
        "<li>error <code>E003</code> at line 4, column 33: \
         missing `)` to close the argument list opened at column 15</li>"
    ));
    for absent in ["<h2>Moves", "<h2>Atoms", "<h2>Claims", "leap"] {
        assert!(!page.contains(absent), "{absent}");
    }
}

#[test]
fn every_other_failure_can_be_opened() {
    let entry = fixture(&format!("{GLANCE}/LoveDestroys.Argument.hn"));
    let (_, missing_import, _) = hermeneia(&["check", &entry]);
    let page = view(&alone("missing-import", missing_import));
    assert!(field(&page, "Status").starts_with("<code>declaration_error</code>"));
    assert!(page.contains(
        "<code>missing_import</code> at <code>LoveDestroys.Argument</code> line 2, column 1"
    ));

    let (_, unread, _) = hermeneia(&["check", "no-such-file.hn"]);
    let page = view(&alone("read-error", unread));
    assert!(field(&page, "Status").starts_with("<code>read_error</code>"));

    let program = alone("mismatch-program", "hermeneutic orpheus 2\nA1 p(X)\n");
    let (_, mismatch, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    let page = view(&alone("mismatch", mismatch));
    assert!(page.contains("<code>H001</code> at line 1, column 1"));

    let reading = fixture("fixtures/circular-evidence/SelfReference.hn");
    let (_, faulty, _) = hermeneia(&["compile", &program, "--hermeneutic", &reading]);
    let page = view(&alone("hermeneutic-error", faulty));
    assert_eq!(field(&page, "Reading"), "Not named in the report.");

    let page = view_value(
        "internal-error",
        &json!({"status": "internal_error", "atoms": [], "relationships": [], "diagnostics": [
            {"code": "I001", "severity": "error", "message": "broken", "span": null}
        ]}),
    );
    assert!(page.contains("<li>error <code>I001</code> with no location: broken</li>"));
}

#[test]
fn a_partial_report_says_so_and_keeps_its_claims() {
    let (code, page) = view_check("partial", "fixtures/circular-evidence/MutualClaims.hn");
    assert_eq!(code, EXIT_SYNTAX);
    assert!(field(&page, "Status").contains("This report is partial."));
    assert!(page.contains(
        "<li>Rejected: <code>MutualClaims.Baker</code> → <code>MutualClaims.Miller</code>"
    ));

    let (row, item) = select(&page, "MutualClaims.Baker");
    assert!(row.contains("indeterminate"));
    assert!(field(item, "Diagnostics").contains("rejected_evidence"));
    assert!(part(item, "Warrants").contains("None. No written step gives the target."));
    assert!(part(item, "Written steps").contains("<li><code>rejected_evidence</code>: "));

    let (row, item) = select(&page, "MutualClaims.Guard");
    assert!(row.contains("verified"));
    assert!(field(item, "Diagnostics").contains("line 16, column 3"));
    let warrants = part(item, "Warrants");
    assert_eq!(warrants.matches("<dl>").count(), 1);
    assert!(field(warrants, "Fact 1, from line 17").ends_with(": verified"));
    assert_eq!(
        text(field(warrants, "Assumptions used")),
        "Rumour.Grounds.Sight"
    );

    // Here the statements themselves are rejected.
    let (_, page) = view_check(
        "partial-definitions",
        "fixtures/circular-evidence/CircularDefinitions.hn",
    );
    assert!(page.contains("Not tried, because the statement itself cannot be used."));
}

#[test]
fn files_that_are_not_reports_are_refused_by_name() {
    let missing = refused("no-such-report.json");
    assert!(missing.starts_with("cannot read no-such-report.json: "));
    assert!(refused(&alone("not-text", b"\xff\xfe")).contains("UTF-8"));
    for (name, text) in [("empty", ""), ("cut", "{\"status\": \"compiled\",")] {
        assert!(refused(&alone(name, text)).contains("not valid JSON"));
    }
    for (name, text, found) in [
        ("list", "[1]", "it has no `status`"),
        ("package", "{\"name\": \"left-pad\"}", "it has no `status`"),
        (
            "source-check",
            "{\"status\": \"passed\", \"atoms\": []}",
            "its status is `passed`",
        ),
        (
            "source-check-error",
            "{\"status\": \"syntax_error\", \"diagnostics\": []}",
            "its status is `syntax_error`",
        ),
        (
            "later-scope",
            "{\"status\": \"compiled\", \"scope\": \"all_pairs\"}",
            "its scope `all_pairs`",
        ),
    ] {
        let message = refused(&alone(name, text));
        assert!(message.contains(found), "{message}");
        assert!(message.contains("saved by `compile`, `check` or `verify`"));
    }
    let comparison = fixture("fixtures/reading-comparison/expected.comparison.json");
    assert!(refused(&comparison).contains("its status is `compared`"));

    let incomplete = json!({"status": "compiled", "scope": "adjacent_forward", "atoms": []});
    let message = refused(&alone("incomplete", incomplete.to_string()));
    assert!(message.contains("missing field `hermeneutic`"), "{message}");
}

#[test]
fn text_from_a_report_stays_text() {
    const HOSTILE: &str = "\"'></code></title><script>alert(1)</script>&lt;\u{1b}[2J\u{202e}";
    const SHOWN: &str = "&quot;&#39;&gt;&lt;/code&gt;&lt;/title&gt;&lt;script&gt;alert(1)\
                         &lt;/script&gt;&amp;lt;\\u{1b}[2J\\u{202e}";
    /// Puts [`HOSTILE`] in place of every string, except those that say what the report or a
    /// declaration is.
    fn poison(value: &mut Value) {
        match value {
            Value::String(text) => HOSTILE.clone_into(text),
            Value::Array(values) => values.iter_mut().for_each(poison),
            Value::Object(fields) => {
                for (key, value) in fields {
                    if !["status", "scope", "role"].contains(&key.as_str()) {
                        poison(value);
                    }
                }
            }
            _ => {}
        }
    }

    let (_, partial, _) = hermeneia(&[
        "check",
        &fixture("fixtures/circular-evidence/MutualClaims.hn"),
    ]);
    let (_, propositions, _) = hermeneia(&["check", &fixture("fixtures/demonstrations/Lamp.hn")]);
    let read = |path: &str| fs::read_to_string(fixture(path)).unwrap();
    for (name, text) in [
        (
            "hostile-narration",
            read("fixtures/opaque/expected.report.json"),
        ),
        (
            "hostile-warnings",
            read("fixtures/translations/encheiridion/report.json"),
        ),
        (
            "hostile-check",
            read(&format!("{GLANCE}/expected.WithProposal.check.json")),
        ),
        ("hostile-partial", partial),
        ("hostile-propositions", propositions),
    ] {
        let mut report: Value = serde_json::from_str(&text).unwrap();
        poison(&mut report);
        let page = view_value(name, &report);
        assert!(page.contains(SHOWN), "{name}");
        assert!(!page.contains(['\u{1b}', '\u{202e}']), "{name}");
        assert_eq!(page.matches("</title>").count(), 1, "{name}");
    }

    // The message about a refused file goes to a terminal.
    let message = refused(&alone(
        "hostile-status",
        json!({"status": HOSTILE}).to_string(),
    ));
    assert!(!message.contains(['\u{1b}', '\u{202e}']), "{message}");
}

#[test]
fn the_page_goes_to_a_file_but_never_over_the_report() {
    let text = fs::read_to_string(fixture(&format!("{GLANCE}/report.json"))).unwrap();
    let report = alone("output", &text);
    let page = report.replace("report.json", "page.html");
    let (code, out, err) = hermeneia(&["view", &report, "-o", &page]);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, "", ""));
    assert_eq!(fs::read_to_string(&page).unwrap(), view(&report));

    let same = report.replace("report.json", "./report.json");
    let (code, _, err) = hermeneia(&["view", &report, "-o", &same]);
    assert_eq!(code, EXIT_USAGE);
    assert!(err.contains("would overwrite the report"), "{err}");
    assert_eq!(fs::read_to_string(&report).unwrap(), text);
}

#[test]
fn arguments_are_checked() {
    for (args, expected) in [
        (&["view"][..], "REPORT.json is required"),
        (&["view", "a", "b", "c"], "one report, or two to compare"),
        (&["view", "a", "--json"], "unrecognized argument: --json"),
        (&["view", "a", "-o"], "-o needs a value"),
    ] {
        let (code, _, err) = hermeneia(args);
        assert_eq!(code, EXIT_USAGE);
        assert!(err.contains(expected), "{err}");
    }
}

/// Saves the reports of two entry modules, and returns their paths.
fn pair(name: &str, directory: &str, entries: [&str; 2]) -> [String; 2] {
    entries.map(|entry| {
        let program = fixture(&format!("fixtures/{directory}/{entry}.hn"));
        let (code, report, err) = hermeneia(&["check", &program, "-I", &fixture("library")]);
        assert_eq!((code, err.as_str()), (EXIT_OK, ""), "{entry}");
        alone(&format!("{name}-{entry}"), report)
    })
}

/// The page that compares two reports, after checking what holds for every page.
fn view_pair([before, after]: &[String; 2]) -> String {
    let saved = [before, after].map(|path| fs::read(path).unwrap());
    let (code, page, err) = hermeneia(&["view", before, after]);
    assert_eq!((code, err.as_str()), (EXIT_OK, ""));
    assert_eq!(saved, [before, after].map(|path| fs::read(path).unwrap()));
    check_page(before, &page);
    page
}

/// Follows the first link in `part` whose text is `name` to a section or a fact.
fn go<'a>(page: &'a str, part: &str, name: &str) -> &'a str {
    let (before, _) = part
        .split_once(&format!("\">{name}</a>"))
        .unwrap_or_else(|| panic!("no link to {name}"));
    let id = before.rsplit("href=\"#").next().unwrap();
    let (_, rest) = page.split_once(&format!(" id=\"{id}\">")).unwrap();
    let end = if id.contains("fact-") || id.starts_with("change-") {
        "</div>"
    } else {
        "</section>"
    };
    rest.split_once(end).unwrap().0
}

/// The changed supports of a difference, in order.
fn changed(difference: &str) -> Vec<&str> {
    let supports = part(difference, "Changed supports");
    let supports = supports.split("<div class=\"fact\"").skip(1);
    supports
        .map(|s| s.split_once("</div>").unwrap().0)
        .collect()
}

#[test]
fn a_replaced_principle_is_found_behind_the_same_verdict() {
    let page = view_pair(&pair(
        "replaced",
        "ethics",
        ["WithPriority", "ReplacePriority"],
    ));
    assert!(field(&page, "Before").contains("<code>WithPriority</code>"));
    assert!(field(&page, "After").contains("<code>ReplacePriority</code>"));
    let (row, p1) = select(&page, "Ethics.I.Propositions.P1");
    assert!(text(row).ends_with("verified in both, on changed grounds"));

    let supports = changed(p1);
    let [lost, added] = supports[..] else {
        panic!("{} changes", supports.len())
    };
    let depends = "Ethics.I.Definitions.DependsOn(m, s)";
    assert!(lost.contains("<h5>Lost: "));
    assert_eq!(text(field(lost, "Required premises")), depends);
    assert!(added.contains("<h5>Added: "));
    assert_eq!(
        text(field(added, "Required premises")),
        format!("{depends}, Ethics.I.Definitions.Substance(s)")
    );

    // Both are fact 9, each in its own report.
    for (support, side, other, name) in [
        (
            lost,
            "Before",
            "After",
            "Readings.DependencePriority.Priority",
        ),
        (added, "After", "Before", "Readings.Restricted.OnlyModes"),
    ] {
        assert!(field(support, other).starts_with("This support is missing. The claim is not: "));
        let fact = go(&page, field(support, side), "Fact 9");
        assert!(text(field(fact, "Result")).contains(name), "{side}");
        let cause = field(support, "Follow the change");
        assert!(text(cause).contains(&format!("It starts here, with {name}")));
        let principle = go(&page, cause, &format!("<code>{name}</code>"));
        assert!(principle.contains(&format!("<h3>{side} · {name}</h3>")));
        assert!(principle.contains("enabled: "));
    }
}

#[test]
fn a_changed_ground_of_p15_is_followed_to_the_principle() {
    let page = view_pair(&pair(
        "unity",
        "ethics",
        ["WithUnity", "UnityWithoutNecessity"],
    ));
    let necessity = "Readings.ExistenceBridges.EssenceToNecessity";
    let directly = "Ethics.I.Existence.P11_dem1_directly";
    let p14 = "Ethics.I.Unity.P14_dem_granted";
    let (row, p15) = select(&page, "Ethics.I.Unity.P15_dem_mode_being");
    assert!(text(row).ends_with("conditional in both, on changed grounds"));

    // From the warrant to its premise, and from there through the earlier claims.
    let supports = changed(p15);
    let warrant = supports.last().unwrap();
    assert!(field(warrant, "After").contains("a warrant for the target"));
    assert!(
        text(field(warrant, "Claims it waits for")).contains(&format!("only after: {directly}"))
    );
    let premise = go(
        &page,
        field(warrant, "Follow the change"),
        "not Ethics.I.Definitions.Exists(s)",
    );
    assert!(field(premise, "Support").contains(p14));
    let p14_change = go(
        &page,
        field(premise, "Follow the change"),
        &format!("<code>{p14}</code>"),
    );
    assert!(p14_change.contains(&format!("<h3>Difference in {p14}</h3>")));
    let applied = changed(p14_change)[0];
    let p11 = go(
        &page,
        field(applied, "Follow the change"),
        &format!("<code>{directly}</code>"),
    );
    assert!(p11.contains(&format!("<h3>Difference in {directly}</h3>")));
    assert!(text(field(p11, "Before")).ends_with("verified"));
    let after = text(field(p11, "After"));
    assert!(after.contains("hermeneutical_leap. It has no warrant here. Reason: "));
    let supports = changed(p11);
    assert_eq!(supports.len(), 1);
    assert!(field(supports[0], "Follow the change").contains("It starts here"));
    assert!(field(supports[0], "Support").contains(necessity));

    // The same claim on either side, and back.
    let link = format!("<code>{directly}</code>");
    let before = go(&page, field(p11, "Before"), &link);
    assert!(before.contains(&format!("<h3>Before · Claim {directly}</h3>")));
    let after = go(&page, before, &link);
    assert!(after.contains(&format!("<h3>After · Claim {directly}</h3>")));
    assert_eq!(field(after, "Outcome"), "<code>hermeneutical_leap</code>");
    assert_eq!(go(&page, after, &link), before);
    let (_, switch) = after.split_once("What differs: ").unwrap();
    assert_eq!(go(&page, switch, &link), p11);
}

#[test]
fn an_independent_warrant_stands_and_an_unused_commitment_explains_nothing() {
    let page = view_pair(&pair(
        "garden",
        "reading-comparison",
        ["RainAndWell", "WellOnly"],
    ));
    let added = field(&page, "Added, enabled only after");
    assert_eq!(text(added).trim(), "Waterings.Shade: explains no change");
    let (_, rooted) = select(&page, "Garden.Rooted");
    let supports = changed(rooted);
    assert_eq!(supports.len(), 1);
    assert!(supports[0].contains("<h5>Lost: "));
    assert!(field(supports[0], "Support").contains("Waterings.Rain"));
    let well = part(rooted, "Unchanged warrants");
    assert_eq!(well.matches("<dl>").count(), 1);
    assert!(field(well, "Support").contains("Waterings.Well"));
    for side in ["Before", "After"] {
        let fact = go(&page, field(well, side), "Fact 2");
        assert!(field(fact, "Result").contains("Waterings.Well"));
    }
    // Claims that do not differ can be switched too, and are not among the differences.
    let (row, gap) = select(&page, "Garden.Gap");
    assert!(row.contains("before-claim-"));
    assert!(gap.contains("The outcome and supports are the same in both reports."));
    assert!(!page.contains("Difference in Garden.Gap"));
}

#[test]
fn an_outcome_can_differ_without_a_warrant_on_either_side() {
    let page = view_pair(&pair(
        "no-route",
        "ethics",
        ["AxiomsOnly", "WithoutProduction"],
    ));
    let (row, claim) = select(&page, "Ethics.I.Substance.P6_C_dem2");
    assert!(text(row).ends_with("indeterminate → hermeneutical_leap"));
    assert!(claim.contains("Neither report has a route to the target"));
    for side in ["Before", "After"] {
        let value = field(claim, side);
        assert!(value.contains("It has no warrant here. Reason: "), "{side}");
        assert!(!value.trim_end().ends_with("Reason:"), "{side}");
    }
    assert!(field(claim, "Before").contains("<li><code>"));
}

#[test]
fn identical_reports_show_no_differences() {
    let [report, _] = pair(
        "identical",
        "reading-comparison",
        ["WellOnly", "RainAndWell"],
    );
    let page = view_pair(&[report.clone(), report]);
    assert!(page.contains("<h2>Differences</h2>\n<p>No differences. "));
    assert!(!page.contains("id=\"difference-"));
    assert_eq!(field(&page, "Lost, enabled only before"), "None");
    assert_eq!(field(&page, "Added, enabled only after"), "None");
}

#[test]
fn reports_that_cannot_be_compared_have_no_page() {
    let [garden, _] = pair("refused", "reading-comparison", ["WellOnly", "RainAndWell"]);
    let [ethics, _] = pair("refused", "ethics", ["WithPriority", "ReplacePriority"]);
    let (_, partial, _) = hermeneia(&[
        "check",
        &fixture("fixtures/circular-evidence/MutualClaims.hn"),
    ]);
    let partial = alone("refused-partial", partial);
    let narration = fixture(&format!("{GLANCE}/report.json"));
    let successful = "not the report of a successful `check`";
    for (other, reason) in [
        (&ethics, "only one of the reports checks "),
        (&partial, successful),
        (&narration, successful),
    ] {
        for (before, after) in [(&garden, other), (other, &garden)] {
            let output = garden.replace("report.json", "page.html");
            let (code, out, err) = hermeneia(&["view", before, after, "-o", &output]);
            assert_eq!((code, out.as_str()), (EXIT_USAGE, ""));
            assert!(err.contains("cannot compare "), "{err}");
            assert!(
                err.contains(other.as_str()) && err.contains(reason),
                "{err}"
            );
            assert!(!Path::new(&output).exists());
        }
    }

    // Neither report is ever overwritten.
    let saved = fs::read(&garden).unwrap();
    let [other, _] = pair(
        "refused-over",
        "reading-comparison",
        ["RainAndWell", "WellOnly"],
    );
    for (before, after) in [(&garden, &other), (&other, &garden)] {
        let (code, _, err) = hermeneia(&["view", before, after, "-o", &garden]);
        assert_eq!(code, EXIT_USAGE);
        assert!(err.contains("would overwrite the report"), "{err}");
        assert_eq!(fs::read(&garden).unwrap(), saved);
    }
}

#[test]
fn text_in_compared_reports_stays_text() {
    let hostile = "Garden.<script>\u{1b}\u{202e}";
    let paths = pair(
        "hostile-pair",
        "reading-comparison",
        ["RainAndWell", "WellOnly"],
    );
    for path in &paths {
        let mut report: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let text = report.to_string();
        let name = json!(hostile).to_string();
        let text = text.replace("Garden.Rooted", name.trim_matches('"'));
        report = serde_json::from_str(&text).unwrap();
        fs::write(path, report.to_string()).unwrap();
    }
    let page = view_pair(&paths);
    assert!(page.contains("Difference in Garden.&lt;script&gt;\\u{1b}\\u{202e}"));
    assert!(!page.contains(['\u{1b}', '\u{202e}']));
}
