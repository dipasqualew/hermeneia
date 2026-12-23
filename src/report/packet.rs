//! The translation packet: what a model needs to write a narration for one reading (E5-02).
//!
//! The instructions are the same for every reading. Only the header and the description of the
//! reading are filled in, so nothing about the reader's files, such as a path, is in the packet.

use super::Reading;

const TEMPLATE: &str = include_str!("packet.md");

/// The packet for `reading`, as Markdown.
#[must_use]
pub fn packet(reading: &Reading) -> String {
    let header = format!("hermeneutic {} {}", reading.id, reading.version);
    // The description goes in last, so that a note in it is never taken for a placeholder.
    TEMPLATE
        .replace("{{header}}", &header)
        .replace("{{reading}}", &fenced(&reading.to_string()))
}

/// `text` as a code block, with a fence longer than any run of backticks in it.
pub(super) fn fenced(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(3.max(longest + 1));
    format!("{fence}text\n{text}{fence}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_is_longer_than_any_in_the_text() {
        assert_eq!(fenced("a `b`\n"), "```text\na `b`\n```");
        assert_eq!(fenced("  ````\n"), "`````text\n  ````\n`````");
    }
}
