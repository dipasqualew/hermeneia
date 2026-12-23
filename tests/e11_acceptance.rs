//! Follows the recorded walk through the reader, link by link, and compares its pages with the
//! saved reports (E11-06).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use serde_json::Value;

const DEMO: &str = include_str!("../docs/demo/E11.md");
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const BINARY: &str = "target/debug/hermeneia ";

type Checked = Result<(), String>;

/// The pages and reports of the demo, by the paths that it gives them.
struct Walk {
    dir: PathBuf,
    /// Each page with the reports it was made from.
    pages: BTreeMap<String, Vec<String>>,
}

impl Walk {
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.dir.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn report(&self, path: &str) -> Value {
        serde_json::from_str(&self.read(path)).unwrap()
    }

    /// The page with this short name, and its reports.
    fn page(&self, name: &str) -> (String, Vec<Value>) {
        let path = format!("target/e11-{name}.html");
        let reports = self.pages[&path].iter().map(|r| self.report(r));
        (self.read(&path), reports.collect())
    }
}

/// Runs the commands of the demo once. `view` runs in a directory that has only reports, with no
/// other program in reach.
static WALK: LazyLock<Walk> = LazyLock::new(|| {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e11");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("target")).unwrap();
    let mut pages = BTreeMap::new();

    let blocks = DEMO.split("```sh\n").skip(1);
    let commands = blocks.flat_map(|b| b.split("```").next().unwrap().lines());
    for command in commands {
        let args = command.strip_prefix(BINARY).expect("only our binary");
        let args: Vec<_> = args.split_whitespace().collect();
        let mut run = Command::new(env!("CARGO_BIN_EXE_hermeneia"));
        let mut reports = Vec::new();
        if args[0] == "view" {
            let [inputs @ .., "-o", page] = &args[1..] else {
                panic!("{command}")
            };
            for input in inputs {
                if input.starts_with("fixtures/") {
                    let copy = dir.join(input);
                    fs::create_dir_all(copy.parent().unwrap()).unwrap();
                    fs::copy(Path::new(ROOT).join(input), copy).unwrap();
                }
                reports.push((*input).to_owned());
            }
            pages.insert((*page).to_owned(), reports.clone());
            run.args(&args).current_dir(&dir).env("PATH", "");
        } else {
            let moved = args.iter().map(|arg| match arg.strip_prefix("target/") {
                Some(name) => dir.join("target").join(name),
                None => PathBuf::from(arg),
            });
            run.args(moved).current_dir(ROOT);
        }
        let read = |reports: &[String]| -> Vec<_> {
            let bytes = reports.iter().map(|r| fs::read(dir.join(r)).unwrap());
            bytes.collect()
        };
        let before = read(&reports);
        let output = run.output().unwrap();
        assert!(output.status.success(), "{command}: {output:?}");
        assert!(output.stderr.is_empty(), "{command}: {output:?}");
        assert!(before == read(&reports), "{command} changed a report");
    }
    Walk { dir, pages }
});

/// `html` as a reader sees it, on one line.
fn text(html: &str) -> String {
    let mut out = String::new();
    for (n, piece) in html.split('<').enumerate() {
        let (tag, words) = match piece.split_once('>') {
            Some(parts) if n > 0 => parts,
            _ => ("", piece),
        };
        // An inline tag does not separate words.
        let name = tag.trim_start_matches('/').split(' ').next().unwrap();
        if !["a", "code", "q", ""].contains(&name) {
            out.push(' ');
        }
        out.push_str(words);
    }
    for (from, to) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&amp;", "&"),
    ] {
        out = out.replace(from, to);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The element with this `id`, with everything inside it.
fn element<'a>(page: &'a str, id: &str) -> Result<&'a str, String> {
    let at = page
        .find(&format!(" id=\"{id}\""))
        .ok_or_else(|| format!("no place called {id}"))?;
    let start = page[..at].rfind('<').unwrap();
    let rest = &page[start..];
    let tag = rest[1..].split([' ', '>']).next().unwrap();
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let (mut depth, mut from) = (0, 0);
    loop {
        let end = from + rest[from..].find(&close).ok_or("an open element")?;
        let opened = rest[from..end].match_indices(&open);
        // `<li` also starts `<link`.
        depth += opened
            .filter(|(i, _)| rest[from + i + open.len()..].starts_with([' ', '>']))
            .count();
        depth -= 1;
        from = end + close.len();
        if depth == 0 {
            return Ok(&rest[..from]);
        }
    }
}

/// The links in `part`: the `id` that each leads to, and its text.
fn links(part: &str) -> impl Iterator<Item = (&str, String)> {
    part.split("<a href=\"#").skip(1).map(|link| {
        let (id, rest) = link.split_once('"').unwrap();
        let (_, rest) = rest.split_once('>').unwrap();
        (id, text(rest.split_once("</a>").unwrap().0))
    })
}

/// What a row says to select.
#[derive(Debug, PartialEq)]
enum Action {
    Back(usize),
    /// The heading to look under, if any, and the text of the link.
    Link(Option<String>, String),
}

struct Row {
    action: Action,
    /// What the reader then sees.
    shown: Vec<String>,
}

/// The parts of `text` between `open` and `close`.
fn quoted(text: &str, open: char, close: char) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once(open) {
        let (inside, after) = after.split_once(close).unwrap();
        found.push(inside.to_owned());
        rest = after;
    }
    found
}

/// Each table of steps with the page it starts on.
fn trails() -> Vec<(String, Vec<Row>)> {
    let mut trails = Vec::new();
    let mut page = String::new();
    let mut open = false;
    for line in DEMO.lines() {
        if (line.starts_with("Open `") || line.starts_with("Go to the top"))
            && let Some(path) = quoted(line, '`', '`')
                .into_iter()
                .find(|p| p.starts_with("target/"))
        {
            page = path;
        }
        if line == "| Select | What you see |" {
            trails.push((page.clone(), Vec::new()));
            open = true;
            continue;
        }
        let row = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |"));
        let Some((select, see)) = row.filter(|_| open).and_then(|r| r.split_once(" | ")) else {
            open = false;
            continue;
        };
        if select == "-" {
            continue;
        }
        let action = if let Some(times) = select.strip_prefix("Back button") {
            let digits: String = times.chars().filter(char::is_ascii_digit).collect();
            Action::Back(digits.parse().unwrap_or(1))
        } else {
            let under = select
                .strip_prefix("**")
                .map(|s| s.split_once("**").unwrap().0);
            let [link] = &quoted(select, '`', '`')[..] else {
                panic!("{line}")
            };
            Action::Link(under.map(str::to_owned), link.clone())
        };
        let mut shown = quoted(see, '`', '`');
        shown.extend(quoted(see, '“', '”'));
        assert!(!shown.is_empty(), "{line}");
        trails.last_mut().unwrap().1.push(Row { action, shown });
    }
    trails
}

/// Follows a table of steps from the top of a page.
fn follow(page: &str, rows: &[Row]) -> Checked {
    let mut history = vec![page];
    for Row { action, shown } in rows {
        match action {
            Action::Back(times) => history.truncate(history.len() - times),
            Action::Link(under, name) => {
                let mut place = *history.last().unwrap();
                // A row of a list is on the page with its other rows.
                if place.starts_with("<li") && links(place).all(|(_, text)| text != *name) {
                    place = page;
                }
                if let Some(heading) = under {
                    place = [format!(">{heading}</dt>"), format!(">{heading}</h4>")]
                        .iter()
                        .find_map(|h| place.split_once(h))
                        .or_else(|| place.split_once(&format!("{heading}: ")))
                        .ok_or_else(|| format!("{name}: no {heading}"))?
                        .1;
                }
                let (id, _) = links(place)
                    .find(|(_, text)| text == name)
                    .ok_or_else(|| format!("no link to {name} under {under:?}"))?;
                history.push(element(page, id)?);
            }
        }
        let seen = text(history.last().unwrap());
        for words in shown {
            if !seen.contains(words.as_str()) {
                return Err(format!("{action:?} does not show {words}"));
            }
        }
    }
    Ok(())
}

#[test]
fn every_documented_selection_leads_to_what_the_page_says() {
    let trails = trails();
    let steps: usize = trails.iter().map(|(_, rows)| rows.len()).sum();
    assert_eq!((trails.len(), steps), (9, 49));
    for path in WALK.pages.keys() {
        assert!(trails.iter().any(|(page, _)| page == path), "{path}");
    }
    for (page, rows) in &trails {
        if let Err(problem) = follow(&WALK.read(page), rows) {
            panic!("{page}: {problem}");
        }
    }
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn string(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("not text: {value}"))
}

fn ensure(holds: bool, problem: impl FnOnce() -> String) -> Checked {
    if holds { Ok(()) } else { Err(problem()) }
}

/// The section with this heading.
fn item<'a>(page: &'a str, heading: &str) -> Result<&'a str, String> {
    let mut sections = page.split("<section class=\"item\" id=\"").skip(1);
    let found = sections.find_map(|section| {
        let (id, rest) = section.split_once('"')?;
        let (_, rest) = rest.split_once("<h3>")?;
        (text(rest.split_once("</h3>")?.0) == heading).then_some(id)
    });
    element(page, found.ok_or_else(|| format!("no item {heading}"))?)
}

/// The value of a field, as HTML.
fn field<'a>(part: &'a str, name: &str) -> Result<&'a str, String> {
    let start = part.split_once(&format!("<dt>{name}</dt>\n<dd>"));
    let (_, rest) = start.ok_or_else(|| format!("no field {name}"))?;
    Ok(rest.split_once("</dd>").unwrap().0)
}

/// Checks that a field starts with `expected`.
fn says(part: &str, name: &str, expected: &str, at: &str) -> Checked {
    let shown = text(field(part, name)?);
    ensure(shown.starts_with(expected), || {
        format!("{at}: {name} is {shown}, not {expected}")
    })
}

/// Compares a page with the reports it was made from: every outcome, and every link from a result
/// to its evidence.
fn agrees(page: &str, reports: &[Value]) -> Checked {
    let sides: &[&str] = if reports.len() == 2 {
        &["Before · ", "After · "]
    } else {
        &[""]
    };
    for (report, side) in reports.iter().zip(sides) {
        if !report["relationships"].is_null() {
            agrees_on_moves(page, report)?;
        } else if !report["moves"].is_null() {
            agrees_on_verdicts(page, report, side)?;
        } else {
            agrees_on_proofs(page, report, side)?;
        }
    }
    Ok(())
}

fn agrees_on_moves(page: &str, report: &Value) -> Checked {
    let strings = |value: &Value| -> Vec<String> {
        let values = value.as_array().into_iter().flatten();
        values.map(|v| string(v).to_owned()).collect()
    };
    for atom in array(&report["atoms"]) {
        let id = string(&atom["id"]);
        let part = item(page, &format!("Atom {id}"))?;
        let shown = text(part);
        let mut expected = strings(&atom["markers"]);
        expected.extend(atom["source"].as_str().map(str::to_owned));
        for doubt in atom["uncertainties"].as_array().into_iter().flatten() {
            expected.push(string(&doubt["note"]).to_owned());
        }
        for words in expected {
            ensure(shown.contains(&words), || format!("{id} lacks {words}"))?;
        }
        ensure(
            part.contains("<dt>Inference markers</dt>") != atom["markers"].is_null(),
            || format!("{id}: markers"),
        )?;
    }
    for relationship in array(&report["relationships"]) {
        let [from, to, kind] = ["from", "to", "kind"].map(|k| string(&relationship[k]));
        let name = format!("{from} → {to}");
        let part = item(page, &format!("Move {name}"))?;
        let (_, assessment) = part.split_once("<h4>Assessment").ok_or("no assessment")?;
        let Some(rule) = relationship["rule"].as_str() else {
            says(assessment, "Outcome", kind, &name)?;
            says(assessment, "Reason", string(&relationship["reason"]), &name)?;
            continue;
        };
        // One warrant of several.
        let mut warrants = assessment.split("<dl>").skip(1);
        let warrant = warrants
            .find(|w| field(w, "Rule").is_ok_and(|r| text(r) == rule))
            .ok_or_else(|| format!("{name}: no warrant by {rule}"))?;
        says(warrant, "Kind", kind, &name)?;
        let atoms = field(warrant, "Supporting atoms")?;
        let shown: Vec<_> = links(atoms).collect();
        let expected = strings(&relationship["supporting_atoms"]);
        ensure(shown.iter().map(|(_, a)| a).eq(&expected), || {
            format!("{name}: supported by {shown:?}, not {expected:?}")
        })?;
        for (id, atom) in shown {
            let heading = text(element(page, id)?);
            ensure(heading.starts_with(&format!("Atom {atom} ")), || {
                format!("{name}: the link to {atom} is broken")
            })?;
        }
    }
    Ok(())
}

fn agrees_on_proofs(page: &str, report: &Value, side: &str) -> Checked {
    for claim in array(&report["claims"]) {
        let name = string(&claim["claim"]);
        let part = item(page, &format!("{side}Claim {name}"))?;
        says(part, "Outcome", string(&claim["outcome"]), name)?;
        let (_, proofs) = part.split_once("<h4>Proof").unwrap_or(("", ""));
        let facts: Vec<_> = proofs.split("<div class=\"fact\"").skip(1).collect();
        ensure(facts.len() == array(&claim["facts"]).len(), || {
            format!("{name}: {} facts", facts.len())
        })?;
        for (fact, shown) in array(&claim["facts"]).iter().zip(facts) {
            let at = format!("{side}{name}, fact {}", fact["id"]);
            ensure(
                text(shown).contains(&format!("Fact {}: ", fact["id"])),
                || format!("{at}: another fact"),
            )?;
            let result = text(field(shown, "Result")?);
            let verified = fact["verified"] == true;
            ensure(result.contains(": not verified") != verified, || {
                format!("{at}: {result}")
            })?;
            // Each number leads to the fact with that number in the same claim.
            let premises = between_premises(shown)?;
            let shown: Vec<_> = links(premises)
                .filter(|(_, text)| text.starts_with("Fact "))
                .collect();
            let expected: Vec<_> = array(&fact["inputs"])
                .iter()
                .flat_map(array)
                .map(|n| format!("Fact {n}"))
                .collect();
            ensure(shown.iter().map(|(_, text)| text).eq(&expected), || {
                format!("{at}: rests on {shown:?}, not {expected:?}")
            })?;
            for (id, number) in shown {
                let target = element(part, id).map_err(|e| format!("{at}: {e}"))?;
                ensure(text(target).contains(&format!("{number}: ")), || {
                    format!("{at}: the link to {number} is broken")
                })?;
            }
        }
    }
    Ok(())
}

/// The required premises of a fact. The field ends where the next one starts.
fn between_premises(fact: &str) -> Result<&str, String> {
    let (_, rest) = fact
        .split_once("<dt>Required premises</dt>")
        .ok_or("no required premises")?;
    Ok(rest
        .split_once("<dt>")
        .map_or(rest, |(premises, _)| premises))
}

fn agrees_on_verdicts(page: &str, report: &Value, side: &str) -> Checked {
    let short = |name: &Value| string(name).rsplit('.').next().unwrap().to_owned();
    for verdict in array(&report["moves"]) {
        let name = string(&verdict["claim"]);
        let part = item(page, &format!("{side}Claim {name}"))?;
        says(part, "Outcome", string(&verdict["outcome"]), name)?;
        says(part, "Reason", string(&verdict["reason"]), name)?;
        says(part, "Settled by", &short(&verdict["settled_by"]), name)?;
        let grounds: Vec<_> = array(&verdict["rests_on"]).iter().map(short).collect();
        if !grounds.is_empty() {
            let shown = field(part, "In the end it rests on")?;
            ensure(links(shown).map(|(_, text)| text).eq(grounds), || {
                format!("{name}: rests on {}", text(shown))
            })?;
        }
        for evidence in array(&verdict["evidence"]) {
            let own = string(&evidence["name"]);
            let (_, shown) = part
                .split_once(&format!(" {own}</h4>"))
                .or_else(|| part.split_once(&format!("<code>{own}</code></h4>")))
                .ok_or_else(|| format!("{name}: no evidence {own}"))?;
            says(shown, "Result", string(&evidence["result"]), own)?;
            let words = text(shown);
            for used in evidence["used"].as_array().into_iter().flatten() {
                let list = |key: &str| {
                    let steps: Vec<_> = array(&used[key]).iter().map(string).collect();
                    steps.join(", ")
                };
                let use_ = format!(
                    "Cited by step {}, consumed by step {}.",
                    list("cited_by"),
                    list("consumed_by")
                );
                ensure(words.contains(&use_), || format!("{own}: no “{use_}”"))?;
            }
        }
    }
    // Every link to a step, a ground or a thing leads somewhere.
    for (id, _) in links(page) {
        element(page, id)?;
    }
    Ok(())
}

#[test]
fn the_pages_agree_with_the_reports() {
    for path in WALK.pages.keys() {
        let name = path.trim_start_matches("target/e11-");
        let (page, reports) = WALK.page(name.trim_end_matches(".html"));
        if let Err(problem) = agrees(&page, &reports) {
            panic!("{path}: {problem}");
        }
        // Nothing to load, and nowhere else to go.
        for active in ["<script", "<img", "<link", "<iframe", "src=", "url("] {
            assert!(!page.contains(active), "{path}: {active}");
        }
        assert_eq!(
            page.matches("href=\"").count(),
            page.matches("href=\"#").count()
        );
    }
}

fn replaced(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

/// The checks above find a page that is wrong.
#[test]
fn a_broken_link_and_a_wrong_result_are_caught() {
    let (ethics, reports) = WALK.page("ethics");
    let p14 = "Before · Claim Ethics.I.Unity.P14_dem_granted";
    let part = item(&ethics, p14).unwrap();
    // The premise that P5 supports now leads to the verified proof of P11.
    let premises = part.rsplit("<dt>Required premises</dt>").next().unwrap();
    let (id, _) = links(premises).find(|(_, text)| text == "Fact 8").unwrap();
    let other = id.replace("-8", "-6");
    let wrong = premises.replacen(&format!("#{id}\""), &format!("#{other}\""), 1);
    let broken = replaced(&ethics, premises, &wrong);
    let problem = agrees(&broken, &reports).unwrap_err();
    assert!(
        problem.ends_with("the link to Fact 8 is broken"),
        "{problem}"
    );
    let caught = trails().iter().any(|(page, rows)| {
        page.contains("ethics") && follow(&broken, rows).is_err_and(|e| e.contains("P5_dem"))
    });
    assert!(caught);
    // A link to nowhere.
    let wrong = premises.replacen(&format!("#{id}\""), "#nowhere\"", 1);
    let broken = replaced(&ethics, premises, &wrong);
    let problem = agrees(&broken, &reports).unwrap_err();
    assert!(problem.contains("no place called nowhere"), "{problem}");

    let outcome = "<dt>Outcome</dt>\n<dd><code>";
    for (name, claim, right, wrong) in [
        ("glance", "Move A2 → A3", "hermeneutical_leap", "licensed"),
        ("ethics", p14, "conditional", "verified"),
        (
            "aristotle",
            "Before · Claim Aristotle.Conversion.some_A_is_B",
            "unwarranted_in_scope",
            "verified",
        ),
    ] {
        let (page, reports) = WALK.page(name);
        let part = item(&page, claim).unwrap();
        let [right, wrong] = [right, wrong].map(|o| format!("{outcome}{o}"));
        let page = replaced(&page, part, &replaced(part, &right, &wrong));
        let problem = agrees(&page, &reports).unwrap_err();
        assert!(problem.contains(": Outcome is "), "{name}: {problem}");
    }
}

/// The report of a claim, or of a declaration, by the last part of its name.
fn named<'a>(list: &'a Value, key: &str, name: &str) -> &'a Value {
    let mut found = array(list)
        .iter()
        .filter(|c| string(&c[key]).rsplit('.').next() == Some(name));
    found.next().unwrap_or_else(|| panic!("no {name}"))
}

/// What the review says about the fields of the reports.
#[test]
fn the_review_describes_the_reports() {
    let with = WALK.report("target/e9-with.json");
    let p14 = &named(&with["claims"], "claim", "P14_dem_granted")["facts"][9];
    assert_eq!(p14["inputs"].to_string(), "[[4],[5,6,7],[1],[8]]");
    let unresolved: Vec<_> = array(&p14["rests_on"]["unresolved"])
        .iter()
        .map(|name| string(name).rsplit('.').next().unwrap())
        .collect();
    assert_eq!(unresolved, ["P11_dem1", "P11_dem2", "P4_dem"]);
    let grounds = p14["rests_on"].as_object().unwrap();
    assert_eq!(
        grounds.keys().collect::<Vec<_>>(),
        ["assumptions", "unresolved"]
    );
    let being = named(&with["claims"], "claim", "P15_dem_mode_being");
    assert!(being.get("proposition").is_none() && being.get("demonstrates").is_none());
    let whole = named(&with["propositions"], "proposition", "P15");
    assert_eq!(array(&whole["demonstrations"]).len(), 1);

    let compare = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(["compare", "target/e9-with.json", "target/e9-without.json"])
        .current_dir(&WALK.dir)
        .output()
        .unwrap();
    assert!(
        !String::from_utf8(compare.stdout)
            .unwrap()
            .contains("\"reason\"")
    );
    let without = WALK.report("target/e9-without.json");
    let p11 = named(&without["claims"], "claim", "P11_dem1_directly");
    assert!(string(&p11["reason"]).starts_with("No supplied step yields"));

    let narration = WALK.report("fixtures/translations/encheiridion/report.json");
    let warning = &narration["diagnostics"][0];
    assert!(warning.get("atom").is_none() && !warning["span"].is_null());
    assert_eq!(narration["atoms"][3]["markers"].to_string(), "[\"for\"]");

    let pair = WALK.report("target/e11-lean/WithoutExistence/report.json");
    let existence = "Aristotle.Commitments.some_B_exists";
    assert!(!pair["assumed"].to_string().contains(existence));
    assert!(!pair["moves"].to_string().contains(existence));
    assert!(pair["modules"].to_string().contains(existence));

    let dog = WALK.report("target/e11-lean/YourFather/report.json");
    let declarations: Vec<_> = array(&dog["modules"])
        .iter()
        .flat_map(|module| array(&module["declarations"]).to_vec())
        .collect();
    let declarations = Value::Array(declarations);
    for sense in ["Owns", "FatherOf"] {
        assert!(named(&declarations, "name", sense).get("sources").is_none());
    }
}
