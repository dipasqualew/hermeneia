//! Line grammar. Each instruction owns its line, including its source span.

use super::{
    Declaration, Diagnostic, Literal, Location, Module, Operation, Reference, Role, Span, Step,
};

pub(super) fn start(file: &str) -> Location {
    location(file, 1, "")
}

pub(super) fn location(module: &str, line: usize, raw: &str) -> Location {
    Location {
        module: module.to_owned(),
        span: Span {
            line,
            column: raw.chars().take_while(|c| c.is_whitespace()).count() + 1,
            end_line: line,
            end_column: raw.trim_end().chars().count() + 1,
        },
    }
}

/// Kinds that would make a licensed relationship read as a different outcome.
const RESERVED_KINDS: [&str; 3] = [
    crate::compile::HERMENEUTICAL_LEAP,
    crate::compile::INDETERMINATE,
    "unassessed",
];

pub(super) fn ident(name: &str) -> Result<String, &'static str> {
    if name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        Ok(name.to_owned())
    } else {
        Err("expected identifier")
    }
}

pub(super) fn qualified(name: &str) -> Result<String, &'static str> {
    for part in name.split('.') {
        ident(part)?;
    }
    Ok(name.to_owned())
}

fn literal(text: &str) -> Result<Literal, &'static str> {
    let text = text.trim();
    let (negative, call) = text
        .strip_prefix("not ")
        .map_or((false, text), |s| (true, s.trim()));
    let (name, args) = call
        .strip_suffix(')')
        .and_then(|s| s.split_once('('))
        .ok_or("expected a predicate with arguments")?;
    let args = if args.trim().is_empty() {
        vec![]
    } else {
        args.split(',')
            .map(|v| ident(v.trim()))
            .collect::<Result<_, _>>()?
    };
    Ok(Literal {
        predicate: qualified(name)?,
        args,
        negative,
    })
}

fn conjunction(text: &str) -> Result<Vec<Literal>, &'static str> {
    text.split(" and ").map(literal).collect()
}

pub(super) fn word(text: &str) -> (&str, &str) {
    text.split_once(char::is_whitespace)
        .map_or((text, ""), |(a, b)| (a, b.trim()))
}

fn declaration(keyword: &str, rest: &str, at: &Location) -> Result<Declaration, &'static str> {
    // Neither has a formula: a proposition records a statement, and a claim that is only a name has
    // one that could not be translated.
    let role = match keyword {
        "proposition" => Some(Role::Proposition),
        "claim" if ident(rest).is_ok() => Some(Role::Claim {
            premises: vec![],
            conclusion: None,
            demonstrates: None,
            steps: vec![],
        }),
        _ => None,
    };
    if let Some(role) = role {
        return Ok(new(ident(rest)?, vec![], None, at, role));
    }
    let (kind, rest) = if keyword == "rule" {
        word(rest)
    } else {
        ("", rest)
    };
    let (head, body) = match keyword {
        "primitive" => (rest, ""),
        "define" => rest.split_once(":=").ok_or("expected :=")?,
        "claim" | "assumption" | "rule" => rest.split_once(':').ok_or("expected :")?,
        _ => return Err("unknown declaration or unindented annotation"),
    };
    let (label, head) = if keyword == "define" && !word(head.trim()).0.contains('(') {
        let (label, head) = word(head.trim());
        (Some(ident(label)?), head)
    } else {
        (None, head)
    };
    let sig = literal(head)?;
    if sig.negative {
        return Err("a declaration needs a positive signature");
    }
    let role = match keyword {
        "primitive" => Role::Primitive,
        "define" => Role::Definition {
            expansion: conjunction(body)?,
        },
        _ => {
            let (left, right) = body.split_once("=>").ok_or("expected =>")?;
            let premises = conjunction(left)?;
            let conclusion = literal(right)?;
            match keyword {
                "claim" => Role::Claim {
                    premises,
                    conclusion: Some(conclusion),
                    demonstrates: None,
                    steps: vec![],
                },
                "assumption" => Role::Assumption {
                    premises,
                    conclusion,
                },
                _ if RESERVED_KINDS.contains(&kind) => return Err("reserved relationship kind"),
                _ => Role::Rule {
                    kind: ident(kind)?,
                    premises,
                    conclusion,
                },
            }
        }
    };
    Ok(new(ident(&sig.predicate)?, sig.args, label, at, role))
}

/// A declaration with no annotations yet.
fn new(
    name: String,
    parameters: Vec<String>,
    label: Option<String>,
    at: &Location,
    role: Role,
) -> Declaration {
    Declaration {
        name,
        parameters,
        label,
        source: None,
        note: None,
        cited_grounds: vec![],
        location: at.clone(),
        role,
        rejected: None,
    }
}

pub(super) fn quoted(text: &str) -> Result<String, &'static str> {
    serde_json::from_str(text).map_err(|_| "expected a quoted string")
}

fn annotate(d: &mut Declaration, key: &str, value: &str, span: Span) -> Result<(), &'static str> {
    match key {
        "source" if d.source.is_none() => d.source = Some(quoted(value)?),
        "note" if d.note.is_none() => d.note = Some(quoted(value)?),
        "cited_grounds" if d.cited_grounds.is_empty() => {
            d.cited_grounds = value
                .split(',')
                .map(|n| qualified(n.trim()))
                .collect::<Result<_, _>>()?;
        }
        "demonstrates" => match &mut d.role {
            Role::Claim { demonstrates, .. } if demonstrates.is_none() => {
                *demonstrates = Some(qualified(value)?);
            }
            _ => return Err("only a claim demonstrates a proposition, and only one"),
        },
        _ => {
            let Role::Claim {
                steps, conclusion, ..
            } = &mut d.role
            else {
                return Err("unexpected annotation");
            };
            let operation = match key {
                "unfold" | "apply" if conclusion.is_none() => {
                    return Err("a claim with no formula takes only opaque or unsupported steps");
                }
                "unfold" => Operation::Unfold {
                    input: literal(value)?,
                },
                "apply" => {
                    let (rule, inputs) = value
                        .split_once(" from ")
                        .ok_or("expected apply RULE from PREMISES")?;
                    let rule = if rule == "*" {
                        rule.to_owned()
                    } else {
                        qualified(rule)?
                    };
                    Operation::Apply {
                        rule,
                        inputs: conjunction(inputs)?,
                    }
                }
                "opaque" => Operation::Opaque {
                    reason: quoted(value)?,
                },
                "unsupported" => Operation::Unsupported {
                    reason: quoted(value)?,
                },
                _ => return Err("unknown or repeated annotation"),
            };
            steps.push(Step {
                span,
                operation,
                rejected: None,
            });
        }
    }
    d.location.span.end_line = span.end_line;
    d.location.span.end_column = span.end_column;
    Ok(())
}

/// Whether `text` is meant to be a reading, even if it has errors.
///
/// No valid narration has a line that starts with the word `reading`. Without a module header, only
/// a whole `reading ID VERSION` line counts, so that stray prose in a narration does not.
pub(super) fn declares_reading(text: &str) -> bool {
    let mut lines = text
        .lines()
        .map(|line| word(line.trim()))
        .filter(|(key, _)| !key.is_empty() && !key.starts_with('#'))
        .peekable();
    let is_module = lines.peek().is_some_and(|(key, _)| *key == "module");
    lines.any(|(key, value)| {
        let (id, version) = word(value);
        let is_whole =
            ident(id).is_ok() && !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit());
        key == "reading" && (is_module || is_whole)
    })
}

pub(super) fn module(file: &str, text: &str) -> Result<Module, Diagnostic> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, s)| !s.trim().is_empty() && !s.trim_start().starts_with('#'));
    let (i, first) = lines
        .next()
        .ok_or_else(|| start(file).error("syntax_error", "expected module header"))?;
    let header = location(file, i + 1, first);
    let (key, value) = word(first.trim());
    if key == "typed" {
        let message = "this is a typed module, which `hermeneia resolve` reads";
        return Err(header.error("syntax_error", message));
    }
    if key != "module" {
        return Err(header.error("syntax_error", "expected module header"));
    }
    let name = qualified(value).map_err(|msg| header.error("syntax_error", msg))?;
    let mut m = Module {
        name,
        imports: vec![],
        enable: vec![],
        reading: None,
        description: None,
        declarations: vec![],
    };
    let mut can_annotate = false;
    let mut can_describe = false;
    for (i, raw) in lines {
        let at = location(&m.name, i + 1, raw);
        let syntax = |msg: &str| at.error("syntax_error", msg);
        let (key, value) = word(raw.trim());
        if raw.starts_with(char::is_whitespace) {
            if can_describe {
                if key != "note" || m.description.is_some() {
                    return Err(syntax("a reading takes one note"));
                }
                m.description = Some(quoted(value).map_err(syntax)?);
                continue;
            }
            let d = m
                .declarations
                .last_mut()
                .filter(|_| can_annotate)
                .ok_or_else(|| syntax("orphan annotation"))?;
            annotate(d, key, value, at.span).map_err(syntax)?;
            continue;
        }
        can_annotate = false;
        can_describe = false;
        match key {
            "import" | "enable" => {
                let dest = if key == "import" {
                    &mut m.imports
                } else {
                    &mut m.enable
                };
                dest.push(Reference {
                    name: qualified(value).map_err(syntax)?,
                    span: at.span,
                    rejected: None,
                });
            }
            "reading" if m.reading.is_none() => {
                let (id, version) = word(value);
                if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(syntax("expected numeric version"));
                }
                m.reading = Some((ident(id).map_err(syntax)?, version.to_owned()));
                can_describe = true;
            }
            _ => {
                m.declarations
                    .push(declaration(key, value, &at).map_err(syntax)?);
                can_annotate = true;
            }
        }
    }
    Ok(m)
}
