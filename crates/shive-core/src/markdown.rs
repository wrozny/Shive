//! What the board itself has to know about the format of its texts. How they look is up to the
//! window, and they are stored and passed on as they were written.

use pulldown_cmark::{Event, Options, Parser, TagEnd};

/// The formats that texts on the board can have.
pub const FORMATS: Options =
    Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH).union(Options::ENABLE_TASKLISTS);

/// The first line that has words, without its markup. Empty only if the text is.
pub fn first_line(text: &str) -> String {
    let mut line = String::new();
    for (event, range) in Parser::new_ext(text, FORMATS).into_offset_iter() {
        let tag = match event {
            Event::Text(words) => {
                if separates_folders(text, range.start) {
                    line.push('\\');
                }
                line += &words;
                continue;
            }
            Event::Code(words) | Event::InlineHtml(words) | Event::Html(words) => {
                line += &words;
                continue;
            }
            Event::TaskListMarker(_) => continue,
            Event::Start(tag) => Some(tag.to_end()),
            Event::End(tag) => Some(tag),
            _ => None,
        };
        match tag {
            Some(TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image) => {}
            Some(TagEnd::TableCell) => line.push(' '),
            _ if line.trim().is_empty() => {}
            _ => break,
        }
    }
    let words = line.lines().map(str::trim).find(|line| !line.is_empty());
    words.unwrap_or_else(|| text.trim().lines().next().unwrap_or_default().trim_end()).to_owned()
}

/// Whether a backslash that the parser took for an escape separates the folders of a path, as in
/// `C:\Shive\.worktrees`. `at` is where the text behind it begins.
pub fn separates_folders(text: &str, at: usize) -> bool {
    let Some(before) = text[..at].strip_suffix('\\') else { return false };
    let word = before.rsplit(char::is_whitespace).next().unwrap_or_default();
    match text.as_bytes().get(at) {
        Some(b'\\' | b'|') | None => false,
        Some(b'.') => word.contains(|c: char| !c.is_ascii_digit()),
        Some(_) => word.contains(":\\") || word.starts_with('%') || word.starts_with("\\\\"),
    }
}
