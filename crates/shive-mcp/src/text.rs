//! How the board reads to an agent. Every line costs tokens in every session, so lists are
//! capped and long texts are cut to one line unless the caller asked for that very item.

use shive_core::{Author, Card, Digest, Note, Project, Status, Task};
use std::fmt::Write;

/// Longest list in the project brief; an area brief shows more of its own part.
const LIST: usize = 10;
const AREA_LIST: usize = 30;
const GIST: usize = 140;
/// Undigested outcomes that make the brief ask for a new digest.
const DIGEST_DUE: usize = 8;

/// The whole project at a glance.
pub fn brief(project: &Project, notes: &[Note], cards: &[Card], digests: &[Digest]) -> String {
    let mut out = format!("# {}\n", project.name);
    if project.overview.is_empty() {
        out.push_str("(no overview yet: describe the project with write_digest without `area`)\n");
    } else {
        let _ = writeln!(out, "{}", project.overview);
    }
    out += &owner_notes(notes);
    out += &agent_notes(notes);
    out += &work(cards, LIST);

    // Areas are listed in full: they are the map that tells an agent where to look next.
    let mut areas: Vec<&str> =
        cards.iter().map(|c| c.area.as_str()).chain(digests.iter().map(|d| d.area.as_str())).collect();
    areas.sort_unstable();
    areas.dedup();
    if !areas.is_empty() {
        out += "\n## Areas (brief with `area` shows the full digest)\n";
    }
    for area in areas {
        let open = cards.iter().filter(|c| c.area == area && !finished(c)).count();
        let done = cards.iter().filter(|c| c.area == area && finished(c)).count();
        let _ = write!(out, "{area} ({open} open, {done} finished)");
        if let Some(digest) = digests.iter().find(|d| d.area == area) {
            let _ = write!(out, ": {}", clip(digest.body.lines().next().unwrap_or_default(), GIST));
        }
        out.push('\n');
    }
    out += &outcomes(cards, LIST);
    out
}

/// One area in depth.
pub fn area_brief(project: &Project, area: &str, notes: &[Note], cards: &[Card], digests: &[Digest]) -> String {
    let area = area.trim().to_lowercase();
    let mut out = format!("# {} / {area}\n", project.name);
    match digests.iter().find(|d| d.area == area) {
        Some(digest) => {
            let _ = writeln!(out, "{}", digest.body);
        }
        None => out += "(no digest yet)\n",
    }
    out += &owner_notes(notes);
    out += &work(cards, AREA_LIST);
    out += &outcomes(cards, AREA_LIST);
    out
}

/// Everything about one task.
pub fn task(task: &Task, notes: &[Note]) -> String {
    let card = &task.card;
    let mut out = format!("#{} [{}] {} ({})\n", card.id, card.area, card.title, card.status.as_str());
    section(&mut out, "", &task.body);
    if card.returned() {
        out += "\nThe owner sent this back for changes. Check the owner notes and the previous outcome.\n";
    }
    if !notes.is_empty() {
        out += "\n## Notes\n";
        for note in notes {
            let who = if note.author == Author::Owner { "owner" } else { "agent" };
            let _ = writeln!(out, "- {who}: {}", note.body);
        }
    }
    section(&mut out, "\n## Outcome\n", &task.summary);
    section(&mut out, "\n## Files\n", &task.files);
    out
}

/// Standing instructions of the owner. Never shortened: they are binding.
pub fn owner_notes(notes: &[Note]) -> String {
    notes_of(notes, Author::Owner, "\n## Owner notes (binding)\n", usize::MAX)
}

fn agent_notes(notes: &[Note]) -> String {
    notes_of(notes, Author::Agent, "\n## Agent notes\n", 300)
}

pub fn hits(cards: &[Card]) -> String {
    if cards.is_empty() {
        return "Nothing found.".into();
    }
    let mut out = String::new();
    for card in cards.iter().take(AREA_LIST) {
        let _ = writeln!(out, "{} ({})", line(card, true), card.status.as_str());
    }
    more(&mut out, cards.len(), AREA_LIST);
    out
}

/// Tasks that still need somebody: in progress, returned, queued.
fn work(cards: &[Card], limit: usize) -> String {
    let pick = |wanted: fn(&Card) -> bool| cards.iter().filter(|c| wanted(c)).collect::<Vec<_>>();
    list("In progress", &pick(|c| c.status == Status::Doing), limit, false)
        + &list("Returned by the owner, do these first", &pick(Card::returned), limit, false)
        + &list("Next", &pick(|c| c.status == Status::Todo && !c.returned()), limit, false)
}

/// Results that no digest contains yet, newest first.
fn outcomes(cards: &[Card], limit: usize) -> String {
    let mut fresh: Vec<&Card> = cards.iter().filter(|c| finished(c) && !c.digested && !c.gist.is_empty()).collect();
    fresh.sort_unstable_by_key(|c| std::cmp::Reverse(c.id));
    let mut out = list("Finished, not in a digest yet", &fresh, limit, true);
    if fresh.len() >= DIGEST_DUE {
        let _ = writeln!(out, "{} outcomes await a digest: fold them in with write_digest.", fresh.len());
    }
    out
}

fn finished(card: &Card) -> bool {
    matches!(card.status, Status::Review | Status::Done)
}

fn notes_of(notes: &[Note], author: Author, heading: &str, limit: usize) -> String {
    let mut out = String::new();
    for note in notes.iter().filter(|n| n.author == author) {
        if out.is_empty() {
            out += heading;
        }
        let _ = writeln!(out, "- {}", clip(&note.body, limit));
    }
    out
}

fn list(heading: &str, cards: &[&Card], limit: usize, with_gist: bool) -> String {
    if cards.is_empty() {
        return String::new();
    }
    let mut out = format!("\n## {heading}\n");
    for card in cards.iter().take(limit) {
        out += &line(card, with_gist);
        out.push('\n');
    }
    more(&mut out, cards.len(), limit);
    out
}

fn line(card: &Card, with_gist: bool) -> String {
    let mut out = format!("#{} [{}] {}", card.id, card.area, card.title);
    if card.notes > 0 && !finished(card) {
        let _ = write!(out, " (notes: {})", card.notes);
    }
    if with_gist && !card.gist.is_empty() {
        let _ = write!(out, ": {}", clip(&card.gist, GIST));
    }
    out
}

fn more(out: &mut String, total: usize, limit: usize) {
    if total > limit {
        let _ = writeln!(out, "... {} more", total - limit);
    }
}

fn section(out: &mut String, heading: &str, body: &str) {
    if !body.is_empty() {
        let _ = writeln!(out, "{heading}{body}");
    }
}

fn clip(text: &str, limit: usize) -> std::borrow::Cow<'_, str> {
    match text.char_indices().nth(limit) {
        Some((end, _)) => format!("{}...", text[..end].trim_end()).into(),
        None => text.into(),
    }
}
