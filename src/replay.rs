//! The summary of several `verify` reports. It repeats what they say and judges nothing.

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;
use serde_json::Value;

/// One entry module and the reports about it, which are in the folder `name`.
#[derive(Debug, Serialize)]
pub(crate) struct Run {
    name: String,
    /// The status of the report, such as `checked`.
    status: String,
    moves: Vec<Line>,
}

#[derive(Debug, Serialize)]
struct Line {
    claim: String,
    outcome: String,
    settled_by: Option<String>,
    held_up_by: Vec<String>,
    /// Where the claim is in the text.
    sources: Vec<Quoted>,
}

#[derive(Debug, Serialize)]
struct Quoted {
    words: String,
    edition: String,
    locator: String,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn items(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

impl Run {
    /// Reads the JSON that `verify` made.
    pub(crate) fn new(name: String, report: &str) -> Self {
        let report: Value = serde_json::from_str(report).unwrap_or_default();
        let declarations: Vec<_> = items(&report["modules"])
            .flat_map(|m| items(&m["declarations"]))
            .collect();
        let line = |m: &Value| {
            let claim = declarations.iter().find(|d| d["name"] == m["claim"]);
            let sources = claim.into_iter().flat_map(|d| items(&d["sources"]));
            Line {
                claim: text(&m["claim"]),
                outcome: text(&m["outcome"]),
                settled_by: m["settled_by"].as_str().map(str::to_owned),
                held_up_by: items(&m["held_up_by"]).map(text).collect(),
                sources: sources
                    .map(|s| Quoted {
                        words: text(&s["words"]),
                        edition: text(&s["edition"]),
                        locator: text(&s["locator"]),
                    })
                    .collect(),
            }
        };
        Self {
            name,
            status: text(&report["status"]),
            moves: items(&report["moves"]).map(line).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Summary {
    /// How many claims have each outcome.
    outcomes: BTreeMap<String, usize>,
    /// How many entries have a status other than `checked`.
    failed: usize,
    runs: Vec<Run>,
}

impl Summary {
    pub(crate) fn new(runs: Vec<Run>) -> Self {
        let mut outcomes = BTreeMap::new();
        for line in runs.iter().flat_map(|run| &run.moves) {
            *outcomes.entry(line.outcome.clone()).or_default() += 1;
        }
        Self {
            outcomes,
            failed: runs.iter().filter(|run| run.status != "checked").count(),
            runs,
        }
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for run in &self.runs {
            let failure = match run.status.as_str() {
                "checked" => String::new(),
                status => format!(" ({status})"),
            };
            writeln!(f, "{}{failure}", run.name)?;
            for line in &run.moves {
                writeln!(f, "  {}: {}", line.claim, line.outcome)?;
                if !line.held_up_by.is_empty() {
                    writeln!(f, "    Held up by {}", line.held_up_by.join(", "))?;
                }
                for s in &line.sources {
                    let edition = s.edition.rsplit('.').next().unwrap_or_default();
                    writeln!(f, "    “{}” ({edition} {})", s.words, s.locator)?;
                }
            }
        }
        writeln!(f)?;
        for (outcome, count) in &self.outcomes {
            writeln!(f, "{outcome}: {count}")?;
        }
        if self.failed > 0 {
            writeln!(f, "entries with a failure: {}", self.failed)?;
        }
        Ok(())
    }
}
