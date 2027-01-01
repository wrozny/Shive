//! How the board reads to an agent. Every line costs tokens in every session, so lists are
//! capped and long texts are cut to one line unless the caller asked for that very item.

use shive_core::{Author, Card, Digest, Note, Priority, Project, Status, Task, first_line};
use std::fmt::Write;

/// Longest list in the project brief; an area brief shows more of its own part.
const LIST: usize = 10;
const AREA_LIST: usize = 30;
const GIST: usize = 140;
/// Search is a way to a task, not to its content.
const HITS: usize = 10;
const HIT_GIST: usize = 80;
/// How much of the digest of an area comes along with its first task.
const AREA_GIST: usize = 800;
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
    let mut out = format!("# {} / {}\n", project.name, area.trim().to_lowercase());
    match digest_of(digests, area) {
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

pub fn digest_of<'a>(digests: &'a [Digest], area: &str) -> Option<&'a Digest> {
    let area = area.trim().to_lowercase();
    digests.iter().find(|d| d.area == area)
}

/// The beginning of a digest, as far as whole lines fit.
pub fn area_gist(digest: &Digest) -> String {
    let mut out = heading(&format!("Area {}", digest.area));
    let body = digest.body.trim_end();
    let fits = body.char_indices().nth(AREA_GIST).map(|(end, _)| &body[..end]);
    let Some(start) = fits else { return out + body + "\n" };
    out += match start.rfind('\n') {
        Some(end) => start[..end].trim_end(),
        None => start,
    };
    out + "\n... `brief` with this area shows the rest\n"
}

/// Agents may add tasks without having read which areas there are.
pub fn new_areas(known: &[String], now: &[String]) -> String {
    let new: Vec<&str> = now.iter().filter(|area| !known.contains(area)).map(String::as_str).collect();
    if new.is_empty() || known.is_empty() {
        return String::new();
    }
    format!(" New area: {}. If a known one fits, move the task with update_task: {}.", new.join(", "), known.join(", "))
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

/// How to take a task that is being started. What holds for every task is left out unless it is `new`.
pub fn approach(task: &Task, mut new: impl FnMut(&str) -> bool) -> String {
    const DIRECTION: &str = "A direction, not a specification: fill its gaps so that the result is good to use, keep \
                             what works, and turn to ask_owner if the direction itself is open.\n";
    let card = &task.card;
    let mut out = String::new();
    if card.unsure {
        out += "The owner is not sure about this one. Do not build it: work out the best solution and propose it with ask_owner, \
         then stop.\n";
    } else if new(DIRECTION) {
        out += DIRECTION;
    }
    if card.remember {
        out += "The owner wants this remembered: note decisions and pitfalls that later agents need.\n";
    }
    if card.worktree.is_empty() {
        out += "Once you have your checkout, tell the owner its path: `worktree` in update_task.\n";
    }
    if out.is_empty() { out } else { heading("How to take it") + &out }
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
    let (done, open): (Vec<&Card>, Vec<&Card>) = cards.iter().partition(|c| finished(c));
    let mut out = String::new();
    for card in open.into_iter().chain(done).take(HITS) {
        let _ = writeln!(out, "{} ({})", line(card, HIT_GIST), card.status.as_str());
    }
    more(&mut out, cards.len(), HITS);
    out
}

/// Tasks that still need somebody: in progress, waiting for an answer, and the queue in the
/// order in which agents take it: the most urgent first, equal ones as on the board.
fn work(cards: &[Card], limit: usize) -> String {
    let pick = |wanted: fn(&Card) -> bool| cards.iter().filter(|c| wanted(c)).collect::<Vec<_>>();
    let mut queue = pick(|c| c.status == Status::Todo && !c.asks());
    queue.sort_by_key(|c| std::cmp::Reverse(c.priority));
    list("In progress", &pick(|c| c.status == Status::Doing && !c.asks()), limit, 0)
        + &list("Waiting for the owner's answer, do not start", &pick(Card::asks), limit, 0)
        + &list("Next", &queue, limit, 0)
}

/// Results that no digest contains yet, newest first.
fn outcomes(cards: &[Card], limit: usize) -> String {
    let mut fresh: Vec<&Card> = cards.iter().filter(|c| finished(c) && !c.digested && !c.gist.is_empty()).collect();
    fresh.sort_unstable_by_key(|c| std::cmp::Reverse(c.id));
    let mut out = list("Finished, not in a digest yet", &fresh, limit, GIST);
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

fn list(name: &str, cards: &[&Card], limit: usize, gist: usize) -> String {
    if cards.is_empty() {
        return String::new();
    }
    let mut out = heading(name);
    for card in cards.iter().take(limit) {
        out += &line(card, gist);
        out.push('\n');
    }
    more(&mut out, cards.len(), limit);
    out
}

/// `gist` is how much of the outcome is shown, 0 for none.
fn line(card: &Card, gist: usize) -> String {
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
    if gist > 0 && !card.gist.is_empty() {
        let _ = write!(out, ": {}", clip(&card.gist, gist));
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
