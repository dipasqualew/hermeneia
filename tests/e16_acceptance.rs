//! Recounts the review of the blind trial from the saved attempts (E16-03). Whether two claims say
//! the same is a judgement, so the labels are read from the page. The rest is computed.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::Value;

const DEMO: &str = include_str!("../docs/demo/E16.md");
const PASSAGES: [&str; 4] = ["thoughts", "principles", "utilitarianism", "chuang-tzu"];

type Claims = Vec<(String, BTreeSet<usize>)>;

/// The files of one attempt whose names end like this, in order.
fn files(path: &str, ending: &str) -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/typed-translations");
    let paths = fs::read_dir(root.join(path)).unwrap();
    let mut files: Vec<_> = paths
        .map(|e| e.unwrap().path())
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.strip_suffix(ending)?.to_owned();
            Some((name, fs::read_to_string(&p).unwrap()))
        })
        .collect();
    files.sort();
    files
}

fn results(path: &str, ending: &str) -> Vec<(String, Value)> {
    let files = files(path, ending).into_iter();
    files
        .map(|(name, text)| (name, serde_json::from_str(&text).unwrap()))
        .collect()
}

fn attempts() -> impl Iterator<Item = String> {
    PASSAGES
        .iter()
        .flat_map(|p| ["a", "b"].map(|t| format!("{p}-{t}")))
}

/// The rows of the table with these first columns, without code or bold marks.
fn table(text: &str, header: &str) -> Vec<Vec<String>> {
    let mut lines = text.lines().skip_while(|line| !line.starts_with(header));
    assert!(lines.next().is_some(), "no table {header}");
    lines
        .skip(1)
        .map_while(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|line| {
            let cells = line.split(" | ");
            cells.map(|c| c.replace(['`', '*'], "")).collect()
        })
        .collect()
}

/// Each claim with the characters of the passage that it quotes.
fn claims(path: &str) -> Claims {
    let mut claims = Claims::new();
    let mut inside = false;
    for (_, text) in files(path, ".Argument.hn") {
        for line in text.lines() {
            if !line.starts_with(' ') {
                let claim = line.strip_prefix("claim ");
                inside = claim.is_some();
                if let Some((name, _)) = claim.and_then(|c| c.split_once(':')) {
                    claims.push((name.to_owned(), BTreeSet::new()));
                }
            } else if inside && line.starts_with("  source ") {
                let span = line.rsplit_once("\" at ").unwrap().1;
                let (from, to) = span.split_once(' ').unwrap().0.split_once("..").unwrap();
                let (from, to): (usize, usize) = (from.parse().unwrap(), to.parse().unwrap());
                claims.last_mut().unwrap().1.extend(from..to);
            }
        }
    }
    claims
}

/// Part 6 of the protocol: the largest overlap first, and of equal ones the earlier claims.
fn align(a: &Claims, b: &Claims) -> Vec<[String; 2]> {
    let mut candidates = Vec::new();
    for (i, (_, in_a)) in a.iter().enumerate() {
        for (j, (_, in_b)) in b.iter().enumerate() {
            let shared = in_a.intersection(in_b).count();
            if shared > 0 && 2 * shared >= in_a.len().min(in_b.len()) {
                let place = (in_a.first(), in_b.first());
                candidates.push((usize::MAX - shared, place, i, j));
            }
        }
    }
    candidates.sort_unstable();
    let (mut used_a, mut used_b) = (BTreeSet::new(), BTreeSet::new());
    let mut items = Vec::new();
    for (_, _, i, j) in candidates {
        if !used_a.contains(&i) && !used_b.contains(&j) {
            used_a.insert(i);
            used_b.insert(j);
            items.push([a[i].0.clone(), b[j].0.clone()]);
        }
    }
    let none = || "none".to_owned();
    let alone = |claims: &Claims, used: &BTreeSet<usize>| -> Vec<String> {
        let left = (0..claims.len()).filter(|i| !used.contains(i));
        left.map(|i| claims[i].0.clone()).collect()
    };
    items.extend(alone(a, &used_a).into_iter().map(|c| [c, none()]));
    items.extend(alone(b, &used_b).into_iter().map(|c| [none(), c]));
    items
}

/// The verdict on each claim when only the passage is assumed.
fn verdicts(path: &str) -> BTreeMap<String, String> {
    let (_, report) = results(path, "AsWritten.report.json").remove(0);
    let moves = report["moves"].as_array().unwrap().iter();
    moves
        .map(|m| {
            let claim = m["claim"].as_str().unwrap().rsplit('.').next().unwrap();
            (claim.into(), m["outcome"].as_str().unwrap().into())
        })
        .chain([("none".into(), "none".into())])
        .collect()
}

/// Checks the rows for one passage, and gives the items, those that differ and those that transfer.
fn compare(passage: &str, version: &str, rows: &[Vec<String>]) -> [usize; 3] {
    let paths = ["a", "b"].map(|t| format!("{passage}-{t}/{version}"));
    let items = align(&claims(&paths[0]), &claims(&paths[1]));
    let [in_a, in_b] = paths.map(|p| verdicts(&p));
    let rows: Vec<_> = rows.iter().filter(|r| r[0] == passage).collect();
    assert_eq!(rows.len(), items.len(), "{passage} {version}");
    let (mut different, mut transferred) = (0, 0);
    for (row, [a, b]) in rows.into_iter().zip(items) {
        assert_eq!(row[1..3], [a.clone(), b.clone()], "{passage} {version}");
        assert_eq!(row[4..6], [in_a[&a].clone(), in_b[&b].clone()], "{row:?}");
        let label = row[3].as_str();
        match (a.as_str(), b.as_str()) {
            (_, "none") => assert_eq!(label, "only_in_a"),
            ("none", _) => assert_eq!(label, "only_in_b"),
            _ => assert!(
                ["comparable", "different_claim", "different_grounds"].contains(&label),
                "{row:?}"
            ),
        }
        let comparable = label == "comparable";
        let settled = ["verified", "unwarranted_in_scope"].contains(&row[4].as_str());
        let transfers = comparable && settled && row[4] == row[5];
        assert_eq!(row[6], if transfers { "yes" } else { "no" }, "{row:?}");
        different += usize::from(!comparable);
        transferred += usize::from(transfers);
    }
    [different + transferred, different, transferred]
}

#[test]
fn the_claims_are_aligned_and_counted_as_registered() {
    let reviewed = table(DEMO, "| Passage | Claim in A |");
    // The page lists only the first attempts that differ from the reviewed versions.
    let mut first = table(DEMO, "| First attempts | Claim in A |");
    first.extend(reviewed.iter().filter(|r| r[0] != "thoughts").cloned());

    let mut expected = Vec::new();
    let mut totals = [0; 6];
    let row = |name: &str, n: [usize; 6]| {
        let half = |[all, different, same]: [usize; 3]| {
            let of = |part| format!("{part} of {all}");
            [all.to_string(), of(different), of(same)]
        };
        let halves = [half([n[0], n[1], n[2]]), half([n[3], n[4], n[5]])];
        [vec![name.to_owned()], halves.concat()].concat()
    };
    for passage in PASSAGES {
        let before = compare(passage, "original", &first);
        let after = compare(passage, "reviewed", &reviewed);
        let counts: [usize; 6] = [before, after].concat().try_into().unwrap();
        for (total, count) in totals.iter_mut().zip(counts) {
            *total += count;
        }
        expected.push(row(passage, counts));
    }
    expected.push(row("All", totals));
    assert_eq!(table(DEMO, "| Passage | First: aligned items |"), expected);
}

#[test]
fn every_attempt_is_accounted_for() {
    let rows = table(DEMO, "| Attempt | Entries |");
    let expected: Vec<_> = attempts()
        .map(|name| {
            let path = format!("{name}/original");
            let checks = results(&path, ".check.json");
            let passed = checks.iter().filter(|(_, c)| c["status"] == "passed");
            let passed = passed.count();
            let reports = results(&path, ".report.json");
            let evidence: Vec<_> = reports.iter().flat_map(|(_, r)| evidence(r)).collect();
            let accepted = evidence.iter().filter(|e| e["result"] == "accepted");
            let accepted = accepted.count();
            let resolved = reports.iter().all(|(_, r)| r["status"] == "checked");
            let success = resolved && passed == reports.len() && accepted == evidence.len();
            let edits = &files(&name, "edits.md")[0].1;
            let faults = table(edits, "| Kind | Changes | Faults |");
            let faults: usize = faults.iter().map(|r| r[2].parse::<usize>().unwrap()).sum();
            vec![
                name,
                reports.len().to_string(),
                passed.to_string(),
                format!("{accepted} of {}", evidence.len()),
                if success { "yes" } else { "no" }.to_owned(),
                faults.to_string(),
            ]
        })
        .collect();
    let rows: Vec<_> = rows.iter().map(|r| r[..6].to_vec()).collect();
    assert_eq!(rows, expected);
}

fn evidence(report: &Value) -> Vec<&Value> {
    let moves = report["moves"].as_array().unwrap().iter();
    moves
        .flat_map(|m| m["evidence"].as_array().unwrap())
        .collect()
}

#[test]
fn no_claim_is_verified_without_a_commitment() {
    for path in attempts().flat_map(|a| ["original", "reviewed"].map(|v| format!("{a}/{v}"))) {
        assert!(verdicts(&path).values().all(|v| v != "verified"), "{path}");
        for (_, report) in results(&path, ".report.json") {
            for item in evidence(&report) {
                let proof = item["role"] == "derivation" && item["result"] == "accepted";
                let mut adds = item["adds"].as_array().into_iter().flatten();
                assert!(!proof || adds.any(|a| a["role"] == "commitment"), "{item}");
            }
        }
    }
}

#[test]
fn the_rules_and_limits_are_recounted() {
    for version in ["original", "reviewed"] {
        let mut used: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for attempt in attempts() {
            for (_, report) in results(&format!("{attempt}/{version}"), ".report.json") {
                for item in evidence(&report) {
                    if item["role"] == "derivation" && item["result"] == "accepted" {
                        for rule in item["rules"].as_array().into_iter().flatten() {
                            let attempts = used.entry(rule.as_str().unwrap().into()).or_default();
                            attempts.push(attempt.clone());
                        }
                    }
                }
            }
        }
        let rows = table(DEMO, "| Rule | Accepted derivations |");
        assert_eq!(rows.len(), used.len());
        for row in rows {
            let attempts = &used[&row[0]];
            let distinct = attempts.iter().collect::<BTreeSet<_>>().len();
            let counts = [attempts.len().to_string(), distinct.to_string()];
            assert_eq!(row[1..], counts, "{} {version}", row[0]);
        }
    }

    let mut lost: BTreeMap<String, usize> = BTreeMap::new();
    for attempt in attempts() {
        let review = &files(&attempt, "review.md")[0].1;
        for row in table(review, "| Quotation | What is lost |") {
            let sort = row[2].split(':').next().unwrap();
            *lost.entry(sort.to_owned()).or_default() += 1;
        }
    }
    assert!(DEMO.contains(&format!("list {} places", lost.values().sum::<usize>())));
    let rows = table(DEMO, "| Sort | Places |").into_iter();
    let rows: BTreeMap<_, usize> = rows
        .map(|r| (r[0].clone(), r[1].parse().unwrap()))
        .collect();
    assert_eq!(rows, lost);
}

#[test]
fn the_additions_are_recounted() {
    const KINDS: [&str; 5] = ["type ", "subject ", "primitive ", "define ", "commitment "];
    let mut totals = [0; 6];
    let mut expected: Vec<Vec<String>> = Vec::new();
    let row = |name: &str, counts: &[usize]| {
        let counts = counts.iter().map(ToString::to_string);
        [name.to_owned()].into_iter().chain(counts).collect()
    };
    for attempt in attempts() {
        let count = |version: &str| {
            let modules = files(&format!("{attempt}/{version}"), ".hn");
            KINDS.map(|kind| {
                let lines = modules.iter().flat_map(|(_, text)| text.lines());
                lines.filter(|line| line.starts_with(kind)).count()
            })
        };
        assert_eq!(count("original"), count("reviewed"), "{attempt}");
        let edits = &files(&attempt, "edits.md")[0].1;
        let (_, time) = edits.split_once("The review took ").unwrap();
        let minutes = time.split(' ').next().unwrap().parse().unwrap();
        let counts = [&count("reviewed")[..], &[minutes]].concat();
        for (total, count) in totals.iter_mut().zip(&counts) {
            *total += count;
        }
        expected.push(row(&attempt, &counts));
    }
    expected.push(row("All", &totals));
    let rows: Vec<Vec<String>> = table(DEMO, "| Attempt | Types |");
    assert_eq!(rows, expected);
}
