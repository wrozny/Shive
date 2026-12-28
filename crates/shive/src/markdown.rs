//! Splits a text of the board into the blocks that `markdown.slint` draws.
//!
//! Slint formats what is inside a paragraph, but refuses a text with headings, tables, quotes,
//! code blocks or HTML. So the blocks are told apart here, and Slint gets the inside of each of
//! them, written anew with nothing in it that Slint does not know. Nothing is ever left out:
//! what has no format is text.

use crate::{BlockKind, BlockRow, CellRow, ColumnRow, TableRow};
use pulldown_cmark::{Alignment, Event, HeadingLevel, Parser, Tag, TagEnd};
use shive_core::{FORMATS, separates_folders};
use slint::{ModelRc, StyledText, VecModel};
use std::ops::Range;

/// A column always has room for its longest word, within these limits. Both are widths in letters.
const WORD: (f32, f32) = (3.0, 28.0);
/// A longer line does not make a column wider.
const LINE: f32 = 80.0;

/// Deeper lists stay at this level, so that there is always room for their text.
const DEPTH: usize = 6;

const BULLET: &str = "•";

/// The blocks of a text. In a `strong` one the paragraphs are bold.
pub fn blocks(text: &str, strong: bool) -> Vec<BlockRow> {
    let parser = Parser::new_ext(text, FORMATS);
    // The parser takes a line like `[note]: text` for the address of a link and drops it.
    let mut addresses: Vec<_> =
        parser.reference_definitions().iter().map(|(_, def)| (def.span.clone(), def.dest.to_string())).collect();
    addresses.sort_by_key(|(span, _)| span.start);

    let mut builder = Builder { source: text, strong, ..Builder::default() };
    for (event, range) in parser.into_offset_iter() {
        builder.take(event, range);
    }
    builder.end_line(BlockKind::Text);
    for (span, target) in addresses {
        if !builder.targets.contains(&target) {
            builder.at = span.end;
            builder.line.text(text[span].trim());
            builder.end_line(BlockKind::Text);
        }
    }
    builder.blocks
}

#[derive(Default)]
struct Builder<'a> {
    source: &'a str,
    /// Up to where it has been read.
    at: usize,
    strong: bool,
    blocks: Vec<BlockRow>,
    line: Line,
    /// The next number of each list around the current line, `None` for a bulleted one.
    lists: Vec<Option<u64>>,
    /// The mark of a list item whose first line has not ended yet.
    mark: Option<(BlockKind, String)>,
    quotes: usize,
    code: Option<String>,
    table: Option<Table>,
    /// Where the links of the text lead.
    targets: Vec<String>,
}

#[derive(Default)]
struct Table {
    alignments: Vec<Alignment>,
    rows: Vec<Vec<Line>>,
    /// Where the last cell ends in the source.
    end: usize,
}

impl Builder<'_> {
    fn take(&mut self, event: Event, range: Range<usize>) {
        // What surrounds other blocks ends after the last of them.
        if !matches!(event, Event::Start(_) | Event::End(TagEnd::Item | TagEnd::List(_) | TagEnd::BlockQuote(_))) {
            self.at = range.end;
        }
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag, range),
            Event::Text(text) => match &mut self.code {
                Some(code) => code.push_str(&text),
                None => {
                    if separates_folders(self.source, range.start) {
                        self.line.text("\\");
                    }
                    self.line.text(&text);
                }
            },
            Event::Code(code) => self.line.code(&code),
            Event::SoftBreak | Event::HardBreak => self.line.break_line(),
            Event::InlineHtml(tag) if ["<br>", "<br/>", "<br />"].contains(&&*tag) => self.line.break_line(),
            Event::InlineHtml(html) | Event::Html(html) => self.line.text(&html),
            Event::TaskListMarker(done) => {
                // The box takes the place of a bullet, but not of a number.
                if let Some((_, number)) = self.mark.take().filter(|(_, mark)| mark != BULLET) {
                    self.line.text(&format!("{number} "));
                }
                self.mark = Some((if done { BlockKind::Ticked } else { BlockKind::Unticked }, String::new()));
            }
            Event::Rule => {
                self.end_line(BlockKind::Text);
                self.push(BlockRow { kind: BlockKind::Rule, ..BlockRow::default() });
            }
            // Not switched on.
            Event::FootnoteReference(text) | Event::InlineMath(text) | Event::DisplayMath(text) => {
                self.line.text(&text);
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Strong => self.line.style("**", true),
            Tag::Emphasis => self.line.style("*", true),
            Tag::Strikethrough => self.line.style("~~", true),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                self.targets.push(dest_url.to_string());
                self.line.start_link(&dest_url);
            }
            Tag::List(number) => {
                self.end_line(BlockKind::Text);
                self.lists.push(number);
            }
            Tag::Item => {
                let number = self.lists.last_mut().and_then(Option::as_mut);
                let mark = number.map_or(BULLET.into(), |number| {
                    *number += 1;
                    format!("{}.", *number - 1)
                });
                self.mark = Some((BlockKind::Item, mark));
            }
            Tag::BlockQuote(_) => {
                self.end_line(BlockKind::Text);
                self.quotes += 1;
            }
            Tag::CodeBlock(_) => {
                self.end_line(BlockKind::Text);
                self.code = Some(String::new());
            }
            Tag::Table(alignments) => {
                self.end_line(BlockKind::Text);
                self.table = Some(Table { alignments, ..Table::default() });
            }
            Tag::Paragraph => self.line.strong = self.strong && self.lists.is_empty(),
            Tag::Heading { .. } => self.line.strong = true,
            Tag::TableCell => self.line.strong = self.table.as_ref().is_some_and(|table| table.rows.len() == 1),
            Tag::TableHead | Tag::TableRow => self.table.iter_mut().for_each(|table| table.rows.push(Vec::new())),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd, range: Range<usize>) {
        match tag {
            TagEnd::Strong => self.line.style("**", false),
            TagEnd::Emphasis => self.line.style("*", false),
            TagEnd::Strikethrough => self.line.style("~~", false),
            TagEnd::Link | TagEnd::Image => self.line.end_link(),
            TagEnd::Heading(level) => self.end_line(match level {
                HeadingLevel::H1 => BlockKind::Heading1,
                HeadingLevel::H2 => BlockKind::Heading2,
                _ => BlockKind::Heading3,
            }),
            TagEnd::Item => {
                self.end_line(BlockKind::Text);
                self.end_mark();
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.end_line(BlockKind::Text);
                self.quotes -= 1;
            }
            TagEnd::CodeBlock => {
                let code = self.code.take().unwrap_or_default();
                self.push(BlockRow { kind: BlockKind::Code, plain: code.trim_end().into(), ..BlockRow::default() });
            }
            TagEnd::TableCell => {
                if let Some(table) = &mut self.table {
                    table.rows.last_mut().into_iter().for_each(|row| row.push(std::mem::take(&mut self.line)));
                    table.end = range.end;
                }
            }
            TagEnd::TableHead | TagEnd::TableRow => self.end_row(range.end),
            TagEnd::Table => {
                if let Some(table) = self.table.take() {
                    self.push(table.finish());
                }
            }
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.end_line(BlockKind::Text),
            _ => {}
        }
    }

    /// Everything read since the last block becomes one.
    fn end_line(&mut self, kind: BlockKind) {
        let mut line = std::mem::take(&mut self.line);
        line.settle();
        if line.plain.trim().is_empty() {
            return;
        }
        let (kind, mark) = self.mark.take().unwrap_or((kind, String::new()));
        let (text, plain) = line.finish();
        self.push(BlockRow { kind, text, plain: plain.into(), mark: mark.into(), ..BlockRow::default() });
    }

    /// An item that has no text, or begins with something else, keeps its mark.
    fn end_mark(&mut self) {
        if let Some((kind, mark)) = self.mark.take() {
            self.push(BlockRow { kind, mark: mark.into(), ..BlockRow::default() });
        }
    }

    fn push(&mut self, block: BlockRow) {
        self.end_mark();
        self.blocks.push(BlockRow {
            depth: self.lists.len().min(DEPTH) as i32,
            quoted: self.quotes > 0,
            end: self.source[..self.at].trim_end().len() as i32,
            ..block
        });
    }

    /// The parser drops the cells for which the table has no column. They join the last one.
    fn end_row(&mut self, end: usize) {
        let Some(table) = &mut self.table else { return };
        let rest = self.source.get(table.end..end).unwrap_or_default();
        let rest = rest.trim_matches(|c: char| c == '|' || c.is_whitespace());
        if let (false, Some(cell)) = (rest.is_empty(), table.rows.last_mut().and_then(|row| row.last_mut())) {
            cell.text(" | ");
            cell.text(rest);
        }
    }
}

impl Table {
    /// Every row has to divide its width in the same way, so the columns are measured here.
    fn finish(mut self) -> BlockRow {
        self.rows.iter_mut().flatten().for_each(Line::settle);
        let columns: Vec<ColumnRow> = (self.alignments.iter().enumerate())
            .map(|(i, alignment)| {
                let cells = || self.rows.iter().filter_map(|row| Some(row.get(i)?.plain.as_str()));
                let word = cells().flat_map(str::split_whitespace).map(letters).fold(WORD.0, f32::max).min(WORD.1);
                let line = cells().flat_map(str::lines).map(letters).fold(word, f32::max).min(LINE);
                ColumnRow {
                    letters: word,
                    more: line - word,
                    right: *alignment == Alignment::Right,
                    centered: *alignment == Alignment::Center,
                }
            })
            .collect();
        let cell = |line: Line| {
            let (text, plain) = line.finish();
            CellRow { text, plain: plain.into() }
        };
        let rows = self.rows.into_iter().map(|row| TableRow { cells: model(row.into_iter().map(cell).collect()) });
        BlockRow {
            kind: BlockKind::Table,
            letters: columns.iter().map(|column| column.letters).sum(),
            more: columns.iter().map(|column| column.more).sum(),
            rows: model(rows.collect()),
            columns: model(columns),
            ..BlockRow::default()
        }
    }
}

/// The inside of a block, as Markdown that Slint understands and without any markup.
#[derive(Default)]
struct Line {
    /// Text that has not been written to the other two, because an address may go on in it.
    fresh: String,
    markdown: String,
    plain: String,
    /// All of it is bold.
    strong: bool,
    /// The current place is inside of bold text.
    bold: bool,
    /// Where `markdown` ended when the last style did.
    closed: usize,
    /// The links around the current place, and whether they can be opened.
    links: Vec<(String, bool)>,
}

impl Line {
    fn text(&mut self, text: &str) {
        self.fresh.push_str(text);
    }

    /// Comes before anything that is not text.
    fn settle(&mut self) {
        let text = std::mem::take(&mut self.fresh);
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                self.new_line();
            }
            let mut rest = line;
            // Agents mostly write addresses as they are.
            while let Some(address) = address(rest).filter(|_| self.links.is_empty()) {
                self.words(&rest[..address.start]);
                self.open(&rest[address.clone()]);
                self.words(&rest[address.clone()]);
                self.close();
                rest = &rest[address.end..];
            }
            self.words(rest);
        }
    }

    fn words(&mut self, text: &str) {
        for letter in text.chars() {
            if letter.is_ascii_punctuation() {
                self.markdown.push('\\');
            } else if self.closed > 0 && self.closed == self.markdown.len() && !letter.is_whitespace() {
                self.markdown += &entity(letter);
                continue;
            }
            self.markdown.push(letter);
        }
        self.plain.push_str(text);
    }

    fn code(&mut self, code: &str) {
        self.settle();
        // Longer than any row of backticks inside.
        let inside = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(inside + 1);
        let gap = if code.starts_with('`') || code.ends_with('`') { " " } else { "" };
        // Its font is thin, and Slint lets nothing but the weight be chosen.
        let light = !self.bold;
        if light {
            self.style("**", true);
        }
        self.markdown.extend([&fence, gap, code, gap, &fence]);
        self.plain.push_str(code);
        if light {
            self.style("**", false);
        }
    }

    fn break_line(&mut self) {
        self.settle();
        self.new_line();
    }

    /// An empty line would end the paragraph, and with it every style.
    fn new_line(&mut self) {
        if !self.markdown.is_empty() && !self.markdown.ends_with('\n') {
            self.markdown.push('\n');
            self.plain.push('\n');
        }
    }

    /// Begins or ends a style. Bold inside of bold would end it, and Slint loses the target of a
    /// link that has styles inside.
    ///
    /// Markdown takes no mark for one between a letter and a sign, as in ``a**`b`**c``, and joins
    /// two that touch. So a letter beside a mark is written as an entity, which begins and ends with
    /// a sign, and something without a width keeps two marks apart.
    fn style(&mut self, mark: &str, begins: bool) {
        self.settle();
        if !self.links.is_empty() || (self.strong && mark == "**") {
            return;
        }
        if mark == "**" {
            self.bold = begins;
        }
        if begins && self.closed > 0 && self.closed == self.markdown.len() {
            self.markdown += &entity('\u{200b}');
        } else if begins
            && let Some(letter) = self.markdown.chars().next_back()
            && !letter.is_whitespace()
            && !letter.is_ascii_punctuation()
        {
            self.markdown.pop();
            self.markdown += &entity(letter);
        }
        self.markdown.push_str(mark);
        if !begins {
            self.closed = self.markdown.len();
        }
    }

    fn start_link(&mut self, target: &str) {
        self.settle();
        self.open(target);
    }

    fn end_link(&mut self) {
        self.settle();
        self.close();
    }

    fn open(&mut self, target: &str) {
        let web = target.starts_with("https://") || target.starts_with("http://");
        let opens = web && self.links.is_empty() && !target.contains(['<', '>', '\\', '\n']);
        if opens {
            self.markdown.push('[');
        }
        self.links.push((target.into(), opens));
    }

    fn close(&mut self) {
        match self.links.pop() {
            Some((target, true)) => self.markdown.extend(["](<", &target, ">)"]),
            Some((target, false)) if !target.is_empty() && !self.plain.ends_with(&target) => {
                self.words(&format!(" ({target})"));
            }
            _ => {}
        }
    }

    fn finish(self) -> (StyledText, String) {
        let mark = if self.strong && !self.plain.trim().is_empty() { "**" } else { "" };
        let text = StyledText::from_markdown(&format!("{mark}{}{mark}", self.markdown.trim()));
        let plain = self.plain.trim().to_owned();
        (text.unwrap_or_else(|_| StyledText::from_plain_text(&plain)), plain)
    }
}

fn entity(letter: char) -> String {
    format!("&#{};", letter as u32)
}

/// About how wide a text is, in small letters of usual width.
fn letters(text: &str) -> f32 {
    text.chars().map(|c| if c.is_uppercase() || "mw%@".contains(c) { 1.3 } else { 1.0 }).sum()
}

/// Where the first address of the web in a line begins and ends.
fn address(text: &str) -> Option<Range<usize>> {
    let (start, scheme) = ["https://", "http://"].iter().filter_map(|s| Some((text.find(s)?, s.len()))).min()?;
    let tail = &text[start..];
    let tail = &tail[..tail.find(|c: char| c.is_whitespace() || "<>\"\\".contains(c)).unwrap_or(tail.len())];
    // What follows an address in a sentence does not belong to it.
    let after = |c: char| ".,;:!?'”]".contains(c) || c == ')' && !tail.contains('(');
    let end = tail.trim_end_matches(after);
    (end.len() > scheme).then(|| start..start + end.len())
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}
