//! The reader: turns a saved report into one page that a browser can open offline.
//! Two reports from `check`, or two from `verify`, can share a page that compares them.

mod claims;
mod differences;
mod graph;
mod html;
mod index;
mod overview;
mod proof;
mod saved;
mod verdict;
mod verdicts;
mod verified;

pub use differences::page as comparison_page;
pub use html::page;
pub use saved::Saved;
pub use verdicts::page as verdict_comparison_page;

/// `text` with every character that could steer a terminal or reorder a line written as an escape,
/// such as `\u{1b}`. Line breaks and tabs stay.
pub(crate) fn visible(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    for c in text.chars() {
        let steers = c.is_control() && c != '\n' && c != '\t';
        let reorders = matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        if steers || reorders {
            shown.extend(c.escape_unicode());
        } else {
            shown.push(c);
        }
    }
    shown
}
