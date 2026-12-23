//! Line grammar of typed modules. Each instruction owns its line, and a formula has its own grammar.

use std::collections::BTreeMap;

use super::super::parse::{ident, location, qualified, quoted, start, word};
use super::{
    Binder, Citation, Declaration, Denotation, Diagnostic, Fact, Formula, Location, Module,
    Quotation, Reason, Reference, Role, Span, Step, Term, Variable,
};

type Parsed<T> = Result<T, &'static str>;

/// Words of the formula language, which cannot be names.
const RESERVED: [&str; 8] = ["and", "by", "every", "implies", "not", "of", "some", "with"];

/// How deeply connectives and parentheses can be nested. It keeps a hostile line from overflowing
/// the stack, and the report within what JSON readers accept.
const DEPTH: usize = 32;
const TOO_DEEP: &str = "the formula is nested more than 32 deep";

/// The names and punctuation of a line, read from left to right.
struct Tokens<'a> {
    tokens: Vec<&'a str>,
    next: usize,
}

impl<'a> Tokens<'a> {
    fn new(text: &'a str) -> Parsed<Self> {
        let mut tokens = vec![];
        let mut rest = text.trim_start();
        while let Some(first) = rest.chars().next() {
            let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
            let length = if is_name(first) {
                rest.find(|c| !is_name(c)).unwrap_or(rest.len())
            } else if rest.starts_with(":=") {
                2
            } else if "(),:".contains(first) {
                1
            } else {
                return Err("unexpected character");
            };
            let (token, after) = rest.split_at(length);
            tokens.push(token);
            rest = after.trim_start();
        }
        Ok(Self { tokens, next: 0 })
    }

    fn take(&mut self, token: &str) -> bool {
        let found = self.tokens.get(self.next) == Some(&token);
        self.next += usize::from(found);
        found
    }

    fn expect(&mut self, token: &str, message: &'static str) -> Parsed<()> {
        self.take(token).then_some(()).ok_or(message)
    }

    fn end(&self) -> Parsed<()> {
        if self.next == self.tokens.len() {
            Ok(())
        } else {
            Err("unexpected text at the end of the line")
        }
    }

    /// A possibly qualified name.
    fn reference(&mut self) -> Parsed<String> {
        let token = self.tokens.get(self.next).ok_or("expected a name")?;
        if RESERVED.contains(token) {
            return Err("expected a name, not a reserved word");
        }
        self.next += 1;
        qualified(token)
    }

    /// The name of something declared here.
    fn name(&mut self) -> Parsed<String> {
        ident(&self.reference()?)
    }

    fn typed(&mut self) -> Parsed<Variable> {
        let name = self.name()?;
        self.expect(":", "expected `: TYPE` after the name")?;
        let kind = self.reference()?;
        Ok(Variable { name, kind })
    }

    /// Items between parentheses, separated by commas. There can be none.
    fn list<T>(&mut self, item: impl Fn(&mut Self) -> Parsed<T>) -> Parsed<Vec<T>> {
        self.expect("(", "expected (")?;
        let mut items = vec![];
        if self.take(")") {
            return Ok(items);
        }
        loop {
            items.push(item(self)?);
            if self.take(")") {
                return Ok(items);
            }
            self.expect(",", "expected , or )")?;
        }
    }

    fn names(&mut self) -> Parsed<Vec<String>> {
        let mut names = vec![self.reference()?];
        while self.take(",") {
            names.push(self.reference()?);
        }
        Ok(names)
    }

    fn formula(&mut self) -> Parsed<Formula> {
        Ok(self.implication(DEPTH)?.0)
    }

    /// `implies` binds loosest and to the right. `depth` is how much deeper the formula may go.
    /// Every parser of formulas also returns the height of the result.
    fn implication(&mut self, depth: usize) -> Parsed<(Formula, usize)> {
        let (mut left, mut height) = self.negation(depth)?;
        while self.take("and") {
            let (right, other) = self.negation(depth)?;
            left = Formula::And(left.into(), right.into());
            height = above(height.max(other))?;
        }
        if self.take("implies") {
            let (result, other) = self.implication(deeper(depth)?)?;
            left = Formula::Implies {
                condition: left.into(),
                result: result.into(),
            };
            height = above(height.max(other))?;
        }
        Ok((left, height))
    }

    fn negation(&mut self, depth: usize) -> Parsed<(Formula, usize)> {
        if self.take("not") {
            let (body, height) = self.negation(deeper(depth)?)?;
            return Ok((Formula::Not(body.into()), above(height)?));
        }
        for (word, quantifier) in [
            ("every", Formula::Every as fn(Binder) -> Formula),
            ("some", Formula::Some),
        ] {
            if self.take(word) {
                let variable = self.typed()?;
                self.expect(",", "expected , after the type of the variable")?;
                let (body, height) = self.implication(deeper(depth)?)?;
                let body = body.into();
                return Ok((quantifier(Binder { variable, body }), above(height)?));
            }
        }
        if self.take("(") {
            let inner = self.implication(deeper(depth)?)?;
            self.expect(")", "expected )")?;
            return Ok(inner);
        }
        let predicate = self.reference()?;
        let args = self.list(|t| t.reference().map(Term::Variable))?;
        Ok((Formula::Holds { predicate, args }, 1))
    }

    fn reason(&mut self) -> Parsed<Reason> {
        let rule = self.name()?;
        Ok(match rule.as_str() {
            "suppose" => Reason::Suppose,
            "ground" => Reason::Ground {
                ground: self.reference()?,
            },
            _ => Reason::Rule {
                rule,
                steps: self.names()?,
                subject: if self.take("with") {
                    Some(Term::Variable(self.reference()?))
                } else {
                    None
                },
            },
        })
    }
}

fn deeper(depth: usize) -> Parsed<usize> {
    depth.checked_sub(1).ok_or(TOO_DEEP)
}

fn above(height: usize) -> Parsed<usize> {
    if height < DEPTH {
        Ok(height + 1)
    } else {
        Err(TOO_DEEP)
    }
}

/// Reads the whole of `text` with `read`.
fn all<'a, T>(text: &'a str, read: impl FnOnce(&mut Tokens<'a>) -> Parsed<T>) -> Parsed<T> {
    let mut tokens = Tokens::new(text)?;
    let result = read(&mut tokens)?;
    tokens.end()?;
    Ok(result)
}

fn declaration(keyword: &str, rest: &str, at: &Location) -> Parsed<Declaration> {
    let (name, role) = all(rest, |t| {
        let name = t.name()?;
        let role = match keyword {
            "edition" => Role::Edition {
                details: BTreeMap::new(),
            },
            "type" => Role::Type,
            "subject" => {
                t.expect(":", "expected : TYPE")?;
                Role::Subject {
                    kind: t.reference()?,
                }
            }
            "primitive" => Role::Primitive {
                parameters: t.list(Tokens::typed)?,
            },
            "define" => {
                let parameters = t.list(Tokens::typed)?;
                t.expect(":=", "expected := and a formula")?;
                Role::Definition {
                    parameters,
                    formula: t.formula()?,
                }
            }
            "premise" | "commitment" | "claim" => {
                t.expect(":", "expected : and a formula")?;
                let formula = t.formula()?;
                match keyword {
                    "premise" => Role::Premise { formula },
                    "commitment" => Role::Commitment { formula },
                    _ => Role::Claim {
                        formula,
                        from: vec![],
                    },
                }
            }
            "derivation" | "countermodel" => {
                t.expect("of", "expected `of CLAIM`")?;
                let of = t.reference()?;
                if keyword == "derivation" {
                    Role::Derivation {
                        of,
                        adds: vec![],
                        witnesses: vec![],
                        steps: vec![],
                    }
                } else {
                    Role::Countermodel {
                        of,
                        adds: vec![],
                        things: vec![],
                        denotations: vec![],
                        facts: vec![],
                    }
                }
            }
            _ => return Err("unknown declaration or unindented annotation"),
        };
        Ok((name, role))
    })?;
    Ok(Declaration {
        name,
        role,
        only_under: vec![],
        sources: vec![],
        note: None,
        location: at.clone(),
    })
}

/// `"WORDS" at START..END in EDITION "LOCATOR"`
fn quotation(text: &str, at: Span) -> Parsed<Quotation> {
    const FORM: &str = "expected source \"WORDS\" at START..END in EDITION \"LOCATOR\"";
    let mut strings = serde_json::Deserializer::from_str(text).into_iter::<String>();
    let words = strings.next().and_then(Result::ok).ok_or(FORM)?;
    let rest = &text[strings.byte_offset()..];
    let (rest, locator) = rest.split_once('"').ok_or(FORM)?;
    let locator = quoted(&format!("\"{locator}"))?;
    let rest: Vec<_> = rest.split_whitespace().collect();
    let ["at", span, "in", edition] = rest[..] else {
        return Err(FORM);
    };
    let (start, end) = span.split_once("..").ok_or(FORM)?;
    let offset = |digits: &str| {
        if digits.bytes().all(|b| b.is_ascii_digit()) {
            digits.parse::<u32>().map_err(|_| "not a source offset")
        } else {
            Err(FORM)
        }
    };
    let (start, end) = (offset(start)?, offset(end)?);
    if end <= start || words.trim().is_empty() {
        return Err("a source needs words, and a span that ends after it starts");
    }
    Ok(Quotation {
        words,
        start,
        end,
        edition: qualified(edition)?,
        locator,
        at,
    })
}

fn citations(value: &str, span: Span) -> Parsed<Vec<Citation>> {
    let names = all(value, Tokens::names)?;
    Ok(names
        .into_iter()
        .map(|name| Citation { name, span })
        .collect())
}

fn annotate(d: &mut Declaration, key: &str, value: &str, span: Span) -> Parsed<()> {
    match (key, &mut d.role) {
        ("note", _) if d.note.is_none() => d.note = Some(quoted(value)?),
        ("source", Role::Commitment { .. }) => {
            return Err("a commitment is the editor's, so it has no source. Use a note");
        }
        (
            "source",
            Role::Type
            | Role::Subject { .. }
            | Role::Primitive { .. }
            | Role::Definition { .. }
            | Role::Premise { .. }
            | Role::Claim { .. },
        ) => d.sources.push(quotation(value, span)?),
        ("only_under", Role::Primitive { .. } | Role::Definition { .. })
            if d.only_under.is_empty() =>
        {
            d.only_under = all(value, Tokens::names)?;
        }
        ("work" | "translator" | "url" | "passage", Role::Edition { details })
            if !details.contains_key(key) =>
        {
            details.insert(key.to_owned(), quoted(value)?);
        }
        ("from", Role::Claim { from, .. }) if from.is_empty() => *from = citations(value, span)?,
        ("adds", Role::Derivation { adds, .. } | Role::Countermodel { adds, .. })
            if adds.is_empty() =>
        {
            *adds = citations(value, span)?;
        }
        ("witness", Role::Derivation { witnesses, .. }) => {
            witnesses.push(all(value, Tokens::typed)?);
        }
        ("step", Role::Derivation { steps, .. }) => steps.push(all(value, |t| {
            let id = t.name()?;
            t.expect(":", "expected : and a formula")?;
            let concludes = t.formula()?;
            t.expect("by", "expected by and a reason")?;
            Ok(Step {
                id,
                concludes,
                reason: t.reason()?,
                span,
            })
        })?),
        ("thing", Role::Countermodel { things, .. }) => things.push(all(value, Tokens::typed)?),
        ("denotes", Role::Countermodel { denotations, .. }) => {
            let (subject, thing) = all(value, |t| {
                let subject = t.reference()?;
                t.expect(",", "expected denotes SUBJECT, THING")?;
                Ok((subject, t.name()?))
            })?;
            denotations.push(Denotation {
                subject,
                thing,
                span,
            });
        }
        ("fact", Role::Countermodel { facts, .. }) => {
            let (predicate, things) = all(value, |t| Ok((t.reference()?, t.list(Tokens::name)?)))?;
            facts.push(Fact {
                predicate,
                things,
                span,
            });
        }
        _ => return Err("unknown, repeated or misplaced annotation"),
    }
    d.location.span.end_line = span.end_line;
    d.location.span.end_column = span.end_column;
    Ok(())
}

/// Whether `text` is meant as a typed module, rather than a narration or another module.
pub(super) fn is_typed(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim);
    let first = lines.find(|line| !line.is_empty() && !line.starts_with('#'));
    first.is_some_and(|line| word(line).0 == "typed")
}

pub(super) fn module(file: &str, text: &str) -> Result<Module, Diagnostic> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, s)| !s.trim().is_empty() && !s.trim_start().starts_with('#'));
    let (i, first) = lines.next().unwrap_or((0, ""));
    let header = if first.is_empty() {
        start(file)
    } else {
        location(file, i + 1, first)
    };
    let malformed = || header.error("syntax_error", "expected `typed module NAME`");
    let ("typed", rest) = word(first.trim()) else {
        return Err(malformed());
    };
    let ("module", name) = word(rest) else {
        return Err(malformed());
    };
    let mut m = Module {
        name: qualified(name).map_err(|msg| header.error("syntax_error", msg))?,
        imports: vec![],
        hermeneutic: None,
        enable: vec![],
        assume: vec![],
        declarations: vec![],
    };
    let mut can_annotate = false;
    for (i, raw) in lines {
        let at = location(&m.name, i + 1, raw);
        let syntax = |msg: &str| at.error("syntax_error", msg);
        let (key, value) = word(raw.trim());
        if raw.starts_with(char::is_whitespace) {
            let d = m
                .declarations
                .last_mut()
                .filter(|_| can_annotate)
                .ok_or_else(|| syntax("orphan annotation"))?;
            annotate(d, key, value, at.span).map_err(syntax)?;
            continue;
        }
        can_annotate = false;
        let selection = match key {
            "import" => &mut m.imports,
            "enable" => &mut m.enable,
            "assume" => &mut m.assume,
            "hermeneutic" => {
                if m.hermeneutic.is_some() {
                    return Err(syntax("a module selects one hermeneutic"));
                }
                m.hermeneutic = Some(reference(value, at.span).map_err(syntax)?);
                continue;
            }
            _ => {
                let d = declaration(key, value, &at).map_err(syntax)?;
                m.declarations.push(d);
                can_annotate = true;
                continue;
            }
        };
        selection.push(reference(value, at.span).map_err(syntax)?);
    }
    Ok(m)
}

fn reference(value: &str, span: Span) -> Parsed<Reference> {
    Ok(Reference {
        name: qualified(value)?,
        span,
        rejected: None,
    })
}
