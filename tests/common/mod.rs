//! Follows the links of the reader's pages as a walkthrough describes them.

pub type Checked = Result<(), String>;

/// `html` as a reader sees it, on one line.
pub fn text(html: &str) -> String {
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
pub fn element<'a>(page: &'a str, id: &str) -> Result<&'a str, String> {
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
pub fn links(part: &str) -> impl Iterator<Item = (&str, String)> {
    part.split("<a href=\"#").skip(1).map(|link| {
        let (id, rest) = link.split_once('"').unwrap();
        let (_, rest) = rest.split_once('>').unwrap();
        (id, text(rest.split_once("</a>").unwrap().0))
    })
}

/// What a row says to select.
#[derive(Debug, PartialEq)]
pub enum Action {
    Back(usize),
    /// The heading to look under, if any, and the text of the link.
    Link(Option<String>, String),
}

pub struct Row {
    pub action: Action,
    /// What the reader then sees.
    pub shown: Vec<String>,
}

/// The parts of `text` between `open` and `close`.
pub fn quoted(text: &str, open: char, close: char) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once(open) {
        let (inside, after) = after.split_once(close).unwrap();
        found.push(inside.to_owned());
        rest = after;
    }
    found
}

/// Each table of steps in a walkthrough, with the page it starts on.
pub fn trails(demo: &str) -> Vec<(String, Vec<Row>)> {
    let mut trails = Vec::new();
    let mut page = String::new();
    let mut open = false;
    for line in demo.lines() {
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
pub fn follow(page: &str, rows: &[Row]) -> Checked {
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
