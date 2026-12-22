//! Proofs, comparisons and cycles across a chain of hundreds of modules (E9-09).
//!
//! The modules are generated. Link 0 needs the principle `Spark`. Every later link applies the two
//! links before it, so each is shared and the number of routes to the root grows exponentially. A
//! side branch applies one link and also has support of its own. Another branch never meets the
//! chain.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

const LINKS: usize = 300;
/// The link that the side branch applies. It comes after the cycle.
const JOINED: usize = 250;
/// In the cyclic work, the first of these links also applies the last.
const CYCLE: (usize, usize) = (150, 200);

fn link(n: usize) -> String {
    format!("Link{n:03}")
}

fn claim(n: usize) -> String {
    format!("{}.Reaches{n:03}", link(n))
}

/// A new directory with the whole work and an entry module for each reading.
fn generate(name: &str, cyclic: bool) -> PathBuf {
    let dir: PathBuf = [env!("CARGO_TARGET_TMPDIR"), "long_chain", name]
        .iter()
        .collect();
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    let write = |module: &str, body: &str| {
        let text = format!("module {module}\n{body}");
        fs::write(dir.join(format!("{module}.hn")), text).unwrap();
    };

    write(
        "Shared",
        "primitive Lit(x)\nprimitive Dry(x)\nprimitive Warm(x)\n\
         assumption Spark(x): Lit(x) => Warm(x)\n\
         assumption Sun(x): Dry(x) => Warm(x)\n",
    );
    for n in 0..LINKS {
        let mut earlier: Vec<_> = (n.saturating_sub(2)..n).rev().collect();
        if cyclic && n == CYCLE.0 {
            earlier.push(CYCLE.1);
        }
        let mut lines = vec!["import Shared".to_owned()];
        lines.extend(earlier.iter().map(|&m| format!("import {}", link(m))));
        lines.push(format!("claim Reaches{n:03}(x): Lit(x) => Warm(x)"));
        if n == 0 {
            // Under `*`, a missing principle is a leap and not an incomplete assessment.
            lines.push("  apply * from Lit(x)".to_owned());
        }
        let applied = earlier.iter();
        lines.extend(applied.map(|m| format!("  apply Reaches{m:03} from Lit(x)")));
        write(&link(n), &lines.join("\n"));
    }
    write(
        "Side",
        &format!(
            "import Shared\nimport {}\n\
             claim Either(x): Lit(x) and Dry(x) => Warm(x)\n  \
             apply Reaches{JOINED:03} from Lit(x)\n  apply Sun from Dry(x)\n",
            link(JOINED)
        ),
    );
    write(
        "SideEnd",
        "import Shared\nimport Side\n\
         claim Later(x): Lit(x) and Dry(x) => Warm(x)\n  apply Either from Lit(x) and Dry(x)\n",
    );
    write(
        "Apart",
        "import Shared\nclaim Alone(x): Dry(x) => Warm(x)\n  apply Sun from Dry(x)\n",
    );
    write(
        "ApartEnd",
        "import Shared\nimport Apart\n\
         claim StillAlone(x): Dry(x) => Warm(x)\n  apply Alone from Dry(x)\n",
    );
    let imports = format!(
        "import {}\nimport SideEnd\nimport ApartEnd\nimport Shared\nenable Sun\n",
        link(LINKS - 1)
    );
    write("WithSpark", &format!("{imports}enable Spark\n"));
    write("WithoutSpark", &imports);
    dir
}

fn hermeneia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap()
}

/// Runs twice, and requires the same bytes and no trace of where the modules are.
fn run(args: &[&str], code: i32) -> (String, String) {
    let [first, second] = [hermeneia(args), hermeneia(args)];
    let messages = String::from_utf8(first.stderr).unwrap();
    assert_eq!(first.status.code(), Some(code), "{messages}");
    assert_eq!(second.status.code(), Some(code));
    assert_eq!(first.stdout, second.stdout);
    let output = String::from_utf8(first.stdout).unwrap();
    for text in [&output, &messages] {
        assert!(!text.contains(env!("CARGO_TARGET_TMPDIR")));
        assert!(!text.contains("long_chain"));
    }
    (output, messages)
}

fn check(dir: &Path, entry: &str, code: i32) -> (String, String) {
    let path = dir.join(format!("{entry}.hn"));
    run(&["check", path.to_str().unwrap()], code)
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// The entries of a `claims` list by name, each of which must be there once.
fn claims(report: &Value) -> BTreeMap<&str, &Value> {
    let list = array(&report["claims"]);
    let found: BTreeMap<_, _> = list.iter().map(|c| (text(&c["claim"]), c)).collect();
    assert_eq!(found.len(), list.len());
    found
}

/// The declarations used by the warrants of a claim.
fn support(claim: &Value) -> Vec<&str> {
    array(&claim["warrants"])
        .iter()
        .map(|id| {
            let id = usize::try_from(id.as_u64().unwrap()).unwrap();
            text(&claim["facts"][id]["declaration"])
        })
        .collect()
}

fn earlier(n: usize) -> Vec<String> {
    (n.saturating_sub(2)..n).rev().map(claim).collect()
}

/// Everything that a claim rests on through its warrants, each visited once.
fn behind<'a>(claims: &BTreeMap<&'a str, &'a Value>, start: &str) -> BTreeSet<&'a str> {
    let mut open = support(claims[start]);
    let mut seen = BTreeSet::new();
    while let Some(name) = open.pop() {
        if seen.insert(name)
            && let Some(claim) = claims.get(name)
        {
            open.extend(support(claim));
        }
    }
    seen
}

#[test]
fn the_last_claim_is_verified_and_traced_to_the_first() {
    let dir = generate("clean", false);
    let (output, messages) = check(&dir, "WithSpark", 0);
    assert_eq!(messages, "");
    let report = parse(&output);

    // The vocabulary, the links, two modules in each branch and the entry.
    let modules = array(&report["library"]["modules"]);
    let names: BTreeSet<_> = modules.iter().map(|m| text(&m["name"])).collect();
    assert_eq!(modules.len(), LINKS + 6);
    assert_eq!(names.len(), modules.len());
    let imports: usize = modules.iter().map(|m| array(&m["imports"]).len()).sum();
    // Shared once and two links from each link, less the three that links 0 and 1 cannot have.
    assert_eq!(imports, 3 * LINKS - 3 + 2 + 2 + 1 + 2 + 4);

    let claims = claims(&report);
    assert_eq!(claims.len(), LINKS + 4);
    for (name, claim) in &claims {
        assert_eq!(claim["outcome"], "verified", "{name}");
        assert_eq!(claim["diagnostics"], json!([]), "{name}");
    }
    assert_eq!(support(claims[claim(0).as_str()]), ["Shared.Spark"]);
    for n in 1..LINKS {
        let found = claims[claim(n).as_str()];
        assert_eq!(support(found), earlier(n));
        // One hypothesis and one fact for each step, however many routes lead back from here.
        assert_eq!(array(&found["facts"]).len(), 1 + earlier(n).len());
        for fact in &array(&found["facts"])[1..] {
            assert_eq!(
                fact["rests_on"],
                json!({"assumptions": ["Shared.Spark"], "unresolved": []})
            );
        }
    }
    let behind = behind(&claims, &claim(LINKS - 1));
    let expected: Vec<_> = (0..LINKS - 1).map(claim).collect();
    let expected: BTreeSet<_> = expected.iter().map(String::as_str).collect();
    assert_eq!(behind, &expected | &BTreeSet::from(["Shared.Spark"]));

    // The same work somewhere else gives the same report.
    let copy = generate("clean_copy", false);
    assert_eq!(check(&copy, "WithSpark", 0).0, output);
}

#[test]
fn losing_the_root_is_followed_to_the_end_of_the_chain() {
    let dir = generate("readings", false);
    let reports = ["WithSpark", "WithoutSpark"].map(|entry| {
        let (output, _) = check(&dir, entry, 0);
        let path = dir.join(format!("{entry}.json"));
        fs::write(&path, &output).unwrap();
        (path.to_str().unwrap().to_owned(), parse(&output))
    });
    let [(before, with), (after, without)] = &reports;
    let (with, without) = (claims(with), claims(without));

    let root = claim(0);
    assert_eq!(without[root.as_str()]["outcome"], "hermeneutical_leap");
    assert_eq!(without[root.as_str()]["warrants"], json!([]));
    for n in 1..LINKS {
        let found = without[claim(n).as_str()];
        assert_eq!(found["outcome"], "conditional", "{n}");
        assert_eq!(support(found), earlier(n));
        for fact in &array(&found["facts"])[1..] {
            assert_eq!(
                fact["rests_on"],
                json!({"assumptions": [], "unresolved": [root]})
            );
        }
    }
    for name in ["Side.Either", "SideEnd.Later"] {
        assert_eq!(without[name]["outcome"], "verified");
    }
    for name in ["Apart.Alone", "ApartEnd.StillAlone"] {
        assert_eq!(without[name], with[name]);
    }

    let comparison = parse(&run(&["compare", before, after], 0).0);
    assert_eq!(
        comparison["commitments"],
        json!({"lost": ["Shared.Spark"], "added": []})
    );
    let affected = claims(&comparison);
    // Every link and the side branch, but nothing from the independent branch.
    assert_eq!(affected.len(), LINKS + 2);
    let changes = |name: &str| -> Vec<(&str, &str)> {
        let changes = array(&affected[name]["changes"]).iter();
        changes
            .map(|c| (text(&c["change"]), text(&c["declaration"])))
            .collect()
    };
    for (name, difference) in &affected {
        assert_eq!(difference["because"], json!(["Shared.Spark"]), "{name}");
    }
    assert_eq!(changes(&root), [("lost", "Shared.Spark")]);
    for n in 1..LINKS {
        let name = claim(n);
        assert_eq!(
            affected[name.as_str()]["outcome"],
            json!({"before": "verified", "after": "conditional"})
        );
        let earlier = earlier(n);
        let expected: Vec<_> = earlier.iter().map(|e| ("changed", e.as_str())).collect();
        assert_eq!(changes(&name), expected);
    }
    let survives = json!({"before": "verified", "after": "verified"});
    let joined = claim(JOINED);
    assert_eq!(affected["Side.Either"]["outcome"], survives);
    assert_eq!(changes("Side.Either"), [("changed", joined.as_str())]);
    let kept = array(&affected["Side.Either"]["unchanged_warrants"]);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["declaration"], "Shared.Sun");
    assert_eq!(affected["SideEnd.Later"]["outcome"], survives);
    assert_eq!(changes("SideEnd.Later"), [("changed", "Side.Either")]);
}

#[test]
fn a_cycle_deep_in_the_chain_is_named_and_contained() {
    let clean = parse(&check(&generate("acyclic", false), "WithSpark", 0).0);
    let clean = claims(&clean);
    let dir = generate("cyclic", true);
    let (first, last) = CYCLE;

    for entry in ["WithSpark", "WithoutSpark"] {
        let (output, messages) = check(&dir, entry, 1);
        assert_eq!(messages.lines().count(), 2, "{messages}");
        let report = parse(&output);
        assert_eq!(report["status"], "declaration_error");
        assert_eq!(array(&report["library"]["modules"]).len(), LINKS + 6);

        // The claims are in different modules, so their cycle is also one of imports.
        let diagnostics = array(&report["diagnostics"]);
        let codes: Vec<_> = diagnostics.iter().map(|d| text(&d["code"])).collect();
        assert_eq!(codes, ["circular_import", "circular_justification"]);
        let name: [fn(usize) -> String; 2] = [link, claim];
        for (diagnostic, name) in diagnostics.iter().zip(name) {
            // A shortest loop takes two links at a time.
            let mut path = vec![name(first)];
            path.extend((first..=last).rev().step_by(2).map(name));
            assert_eq!(text(&diagnostic["message"]), path.join(" -> "));
            assert_eq!(diagnostic["module"], link(first));

            let rejected: BTreeSet<_> = array(&diagnostic["rejected"])
                .iter()
                .map(|l| (text(&l["from"]).to_owned(), text(&l["to"]).to_owned()))
                .collect();
            let mut expected = BTreeSet::from([(name(first), name(last))]);
            for n in first + 1..=last {
                for m in n.saturating_sub(2).max(first)..n {
                    expected.insert((name(n), name(m)));
                }
            }
            assert_eq!(rejected, expected);
            assert_eq!(array(&diagnostic["rejected"]).len(), expected.len());
        }

        let claims = claims(&report);
        assert_eq!(claims.len(), LINKS + 4);
        for name in ["Apart.Alone", "ApartEnd.StillAlone"] {
            assert_eq!(claims[name], clean[name], "{entry}");
        }
        for name in ["Side.Either", "SideEnd.Later"] {
            assert_eq!(claims[name]["outcome"], "verified", "{entry}");
        }
        let rooted = entry == "WithSpark";
        for n in 0..LINKS {
            let found = claims[claim(n).as_str()];
            // The first two links of the cycle can still apply a link before it.
            let outcome = match n {
                0 if !rooted => "hermeneutical_leap",
                _ if n <= first + 1 && rooted => "verified",
                _ if n > first + 1 && n <= last => "indeterminate",
                _ => "conditional",
            };
            assert_eq!(found["outcome"], outcome, "{entry} {n}");
            if n < first && rooted {
                assert_eq!(found, clean[claim(n).as_str()]);
            }
            if n > last {
                // The two claims in the cycle that the rest of the chain applies.
                assert_eq!(
                    found["facts"][1]["rests_on"]["unresolved"],
                    if n == last + 1 {
                        json!([claim(last)])
                    } else {
                        json!([claim(last - 1), claim(last)])
                    }
                );
            }
        }
    }
}
