//! How the board reads to an agent. Every line costs tokens in every session, so lists are
//! capped and long texts are cut to one line unless the caller asked for that very item.

use shive_core::{Author, Card, Digest, Note, Priority, Project, Status, Task, first_line};
use std::fmt::Write;

/// Longest list in the project brief; an area brief shows more of its own part.
const LIST: usize = 10;
const AREA_LIST: usize = 30;
const GIST: usize = 140;
/// Undigested outcomes that make the brief ask for a new digest.
const DIGEST_DUE: usize = 8;

/// The whole project at a glance.
pub fn brief(project: &Project, notes: &[Note], cards: &[Card], areas: &[String], digests: &[Digest]) -> String {
    let mut out = format!("# {}\n", project.name);
    if project.overview.is_empty() {
        out.push_str("(no overview yet: describe the whole app on one screen with write_digest without `area`)\n");
    } else {
        let _ = writeln!(out, "{}", project.overview);
    }
    out += &owner_notes(notes);
    out += &agent_notes(notes);
    out += &work(cards, LIST);

    // Areas are listed in full: they are the map that tells an agent where to look next.
    if !areas.is_empty() {
        out += &heading("Areas (brief with `area` shows the full digest)");
    }
    for area in areas {
        let open = cards.iter().filter(|c| c.area == *area && !finished(c)).count();
        let done = cards.iter().filter(|c| c.area == *area && finished(c)).count();
        let _ = write!(out, "{area} ({open} open, {done} finished)");
        if let Some(digest) = digests.iter().find(|d| d.area == *area) {
            let _ = write!(out, ": {}", clip(&first_line(&digest.body), GIST));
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
    let mut out = format!("#{} [{}] {} ({}", card.number, card.area, card.title, card.status.as_str());
    if card.priority != Priority::Normal {
        let _ = write!(out, ", {}", card.priority.as_str());
    }
    out += ")\n";
    if !card.worktree.is_empty() {
        let _ = writeln!(out, "Worktree: {}", card.worktree);
    }
    if !task.body.is_empty() {
        let _ = writeln!(out, "{}", task.body);
    }
    if card.returned() {
        out += "\nThe owner sent this back for changes. Check the owner notes and the previous outcome.\n";
    }
    if !notes.is_empty() {
        out += &heading("Notes");
        for note in notes {
            let who = if note.author == Author::Owner { "owner" } else { "agent" };
            let _ = writeln!(out, "- {who}: {}", note.body);
        }
    }
    if !task.questions.is_empty() {
        out += &heading("Questions to the owner (answers are binding)");
        for question in &task.questions {
            let _ = writeln!(out, "- {}", question.body);
            if question.answer.is_empty() {
                let _ = writeln!(out, "  not answered yet, offered: {}", question.options.join(" | "));
            } else {
                let _ = writeln!(out, "  owner: {}", question.answer);
            }
        }
    }
    for (name, text) in [("Outcome", &task.summary), ("Files", &task.files)] {
        if !text.is_empty() {
            let _ = writeln!(out, "{}{text}", heading(name));
        }
    }
    out
}

/// How to take a task that is being started. Agents are often sent straight to one, so this
/// repeats the core of the server instructions.
pub fn approach(task: &Task) -> String {
    let card = &task.card;
    let mut out = heading("How to take it");
    out += if card.unsure {
        "The owner is not sure about this one. Do not build it: work out the best solution and propose it with ask_owner, \
         then stop.\n"
    } else {
        "A direction, not a specification: fill its gaps so that the result is good to use, keep what works, and turn \
         to ask_owner if the direction itself is open.\n"
    };
    if card.remember {
        out += "The owner wants this remembered: note decisions and pitfalls that later agents need.\n";
    }
    if card.worktree.is_empty() {
        out += "The owner sees where a task is worked on: once you have your checkout, pass its path to update_task as \
                `worktree`.\n";
    }
    out
}

/// The answer to a finished task, with what is left to do for later agents.
pub fn finished_task(card: &Card) -> String {
    let mut out = format!("#{} is waiting for the owner's review.", card.number);
    if card.remember {
        let _ = write!(
            out,
            " The owner wants it remembered: if later agents need something from it, add that to the digest of \"{0}\" \
             now (brief with that area, then write_digest with covers [{1}]).",
            card.area, card.number
        );
    }
    out
}

/// Standing instructions of the owner. Never shortened: they are binding.
pub fn owner_notes(notes: &[Note]) -> String {
    notes_of(notes, Author::Owner, "Owner notes (binding)", usize::MAX)
}

fn agent_notes(notes: &[Note]) -> String {
    notes_of(notes, Author::Agent, "Agent notes", 300)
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

/// Tasks that still need somebody: in progress, waiting for an answer, and the queue in the
/// order in which agents take it: the most urgent first, equal ones as on the board.
fn work(cards: &[Card], limit: usize) -> String {
    let pick = |wanted: fn(&Card) -> bool| cards.iter().filter(|c| wanted(c)).collect::<Vec<_>>();
    let mut queue = pick(|c| c.status == Status::Todo && !c.asks());
    queue.sort_by_key(|c| std::cmp::Reverse(c.priority));
    list("In progress", &pick(|c| c.status == Status::Doing && !c.asks()), limit, false)
        + &list("Waiting for the owner's answer, do not start", &pick(Card::asks), limit, false)
        + &list("Next", &queue, limit, false)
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
    matches!(card.status, Status::Review | Status::Done) && !card.asks()
}

fn notes_of(notes: &[Note], author: Author, name: &str, limit: usize) -> String {
    let mut out = String::new();
    for note in notes.iter().filter(|n| n.author == author) {
        if out.is_empty() {
            out += &heading(name);
        }
        let _ = writeln!(out, "- {}", clip(&note.body, limit));
    }
    out
}

fn list(name: &str, cards: &[&Card], limit: usize, with_gist: bool) -> String {
    if cards.is_empty() {
        return String::new();
    }
    let mut out = heading(name);
    for card in cards.iter().take(limit) {
        out += &line(card, with_gist);
        out.push('\n');
    }
    more(&mut out, cards.len(), limit);
    out
}

fn line(card: &Card, with_gist: bool) -> String {
    let mut out = format!("#{} [{}] {}", card.number, card.area, card.title);
    if !finished(card) {
        let notes = format!("notes: {}", card.notes);
        let marks = [
            (card.priority != Priority::Normal, card.priority.as_str()),
            (card.returned(), "sent back"),
            (card.unsure, "unsure, only propose"),
            (card.agent.as_ref().is_some_and(|agent| !agent.here), "left: the conversation of its agent has ended"),
            (card.notes > 0, notes.as_str()),
        ];
        let marks: Vec<&str> = marks.iter().filter(|(shown, _)| *shown).map(|(_, text)| *text).collect();
        if !marks.is_empty() {
            let _ = write!(out, " ({})", marks.join(", "));
        }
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

/// Begins a part of an answer. The texts of the board are Markdown and are passed on unchanged, so
/// the headings between them must not look like their own.
fn heading(name: &str) -> String {
    format!("\n=== {name} ===\n")
}

fn clip(text: &str, limit: usize) -> std::borrow::Cow<'_, str> {
    match text.char_indices().nth(limit) {
        Some((end, _)) => format!("{}...", text[..end].trim_end()).into(),
        None => text.into(),
    }
}
