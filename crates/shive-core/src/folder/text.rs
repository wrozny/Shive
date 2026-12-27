//! What the files in `.shive` look like.
//!
//! Every text of the board comes back exactly as it was. Parts begin with a heading that ends
//! with [`MARK`], so texts can have headings and lines of their own.

use crate::{Author, Priority, Status, first_line};

const MARK: &str = "<!-- shive -->";
const OWNER: &str = "Note from the owner";
const AGENT: &str = "Note from an agent";

#[derive(Clone, Debug, PartialEq)]
pub struct TaskText {
    pub title: String,
    pub status: Status,
    /// The owner has not handed it over yet.
    pub draft: bool,
    pub area: String,
    pub priority: Priority,
    pub unsure: bool,
    pub remember: bool,
    pub digested: bool,
    /// Times in ISO 8601, empty when they do not apply.
    pub done: String,
    pub archived: String,
    pub body: String,
    pub summary: String,
    pub files: String,
    pub questions: Vec<QuestionText>,
    pub notes: Vec<NoteText>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoteText {
    pub author: Author,
    pub body: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestionText {
    pub body: String,
    pub options: Vec<String>,
    pub answer: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProjectText {
    pub name: String,
    pub overview: String,
    pub notes: Vec<NoteText>,
    pub areas: Vec<String>,
    pub tasks: Vec<Entry>,
}

/// One line of the table of contents. Only the order counts when it is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: String,
    pub title: String,
    pub column: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DigestText {
    pub area: String,
    pub body: String,
}

/// What this version does not know. It stays in the file.
#[derive(Clone, Debug, Default)]
pub struct Unknown {
    fields: Vec<String>,
    parts: Vec<(String, String)>,
}

/// The form in which texts are compared: Windows and Git change line ends as they like.
pub fn plain(text: &str) -> String {
    text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n").trim().to_owned()
}

pub fn column(status: Status) -> &'static str {
    match status {
        Status::Todo => "To do",
        Status::Doing => "In progress",
        Status::Review => "To review",
        Status::Done => "Done",
    }
}

impl TaskText {
    pub fn read(text: &str) -> (TaskText, Unknown) {
        let text = plain(text);
        let (fields, rest) = split_fields(&text);
        let (head, parts) = split_parts(rest);
        let (title, body) = split_title(&head);
        let mut unknown = Unknown::default();
        let mut task = TaskText {
            title: title.unwrap_or_else(|| first_line(&body)),
            status: Status::Todo,
            draft: false,
            area: String::new(),
            priority: Priority::Normal,
            unsure: false,
            remember: false,
            digested: false,
            done: String::new(),
            archived: String::new(),
            body,
            summary: String::new(),
            files: String::new(),
            questions: Vec::new(),
            notes: Vec::new(),
        };
        for line in fields {
            let (key, value) = line.split_once(':').unwrap_or((line, ""));
            let value = unquoted(value.trim());
            let yes = matches!(value.to_lowercase().as_str(), "yes" | "true");
            match key.trim().to_lowercase().as_str() {
                "status" => task.status = status(value),
                "draft" => task.draft = yes,
                "area" => task.area = value.to_owned(),
                "priority" => {
                    task.priority = match value.to_lowercase().as_str() {
                        "urgent" | "high" => Priority::Urgent,
                        "whenever" | "low" => Priority::Whenever,
                        _ => Priority::Normal,
                    }
                }
                "unsure" => task.unsure = yes,
                "remember" => task.remember = yes,
                "digested" => task.digested = yes,
                "done" => task.done = value.to_owned(),
                "archived" => task.archived = value.to_owned(),
                "" => {}
                _ => unknown.fields.push(line.to_owned()),
            }
        }
        task.area = crate::area_name(&task.area);
        task.draft &= task.status == Status::Todo;
        if task.status != Status::Done {
            task.done.clear();
            task.archived.clear();
        }
        for (name, text) in parts {
            match name.as_str() {
                "Outcome" => task.summary = text,
                "Files" => task.files = from_list(&text).join("\n"),
                "Question" => task.questions.push(QuestionText { body: text, ..QuestionText::default() }),
                "Options" | "Answer" if !task.questions.is_empty() => {
                    let question = task.questions.last_mut().expect("checked above");
                    if name == "Answer" {
                        question.answer = text;
                    } else {
                        question.options = from_list(&text).into_iter().filter(|o| !o.is_empty()).collect();
                    }
                }
                _ => match note(&name, &text) {
                    Some(note) => task.notes.extend(note),
                    None => unknown.parts.push((name, text)),
                },
            }
        }
        (task, unknown)
    }

    pub fn write(&self, unknown: &Unknown) -> String {
        let mut out = String::from("---\n");
        let mut field = |key: &str, value: &str| {
            let quoted = value.len() > 1 && value.starts_with('"') && value.ends_with('"');
            let quote = if quoted { "\"" } else { "" };
            out += &format!("{key}: {quote}{value}{quote}\n");
        };
        field("status", self.status.as_str());
        field("area", &self.area);
        if self.priority != Priority::Normal {
            field("priority", self.priority.as_str());
        }
        let marks =
            [("draft", self.draft), ("unsure", self.unsure), ("remember", self.remember), ("digested", self.digested)];
        for (key, _) in marks.iter().filter(|(_, set)| *set) {
            field(key, "yes");
        }
        for (key, time) in [("done", &self.done), ("archived", &self.archived)] {
            if !time.is_empty() {
                field(key, time);
            }
        }
        unknown.fields.iter().for_each(|line| out += &format!("{line}\n"));
        out += "---\n";
        title(&mut out, &self.title);
        text(&mut out, &self.body);
        for question in &self.questions {
            part(&mut out, "## Question", &question.body);
            part(&mut out, "### Options", &to_list(question.options.iter().map(String::as_str)));
            part(&mut out, "### Answer", &question.answer);
        }
        part(&mut out, "## Outcome", &self.summary);
        part(&mut out, "## Files", &to_list(self.files.lines()));
        notes(&mut out, &self.notes);
        unknown.parts.iter().for_each(|(name, text)| part(&mut out, &format!("## {name}"), text));
        out
    }
}

/// The text of a task as someone who works without Shive meant it, by what it said `before`:
/// fields that were left out stay, and new headings of parts get the mark that was forgotten.
/// Headings that a text already had are its own.
pub fn complete(text: &str, before: &str) -> String {
    let (text, before) = (plain(text), plain(before));
    let (fields, rest) = split_fields(&text);
    let has = |key: &str| fields.iter().any(|line| line.split(':').next().unwrap_or_default().trim() == key);
    let old = TaskText::read(&before).0;
    let mut out = String::from("---\n");
    if !has("status") {
        out += &format!("status: {}\n", old.status.as_str());
    }
    if !has("area") {
        out += &format!("area: {}\n", old.area);
    }
    fields.iter().for_each(|line| out += &format!("{line}\n"));
    out += "---\n";
    for line in rest.lines() {
        let name = line.strip_prefix("##").map(|name| name.trim_start_matches('#').trim());
        let part = |name| ["Outcome", "Files", "Question", "Options", "Answer", OWNER, AGENT].contains(&name);
        out += line;
        if name.is_some_and(part) && !before.lines().any(|old| old.trim_end() == line.trim_end()) {
            out += &format!(" {MARK}");
        }
        out.push('\n');
    }
    out
}

impl ProjectText {
    pub fn read(text: &str) -> (ProjectText, Unknown) {
        let (head, parts) = split_parts(&plain(text));
        let (name, overview) = split_title(&head);
        let mut unknown = Unknown::default();
        let mut project = ProjectText { name: name.unwrap_or_default(), overview, ..ProjectText::default() };
        for (name, text) in parts {
            match name.as_str() {
                "Areas" => project.areas = from_list(&text).iter().map(|a| crate::area_name(a)).collect(),
                "Tasks" => project.tasks = entries(&text),
                _ => match note(&name, &text) {
                    Some(note) => project.notes.extend(note),
                    None => unknown.parts.push((name, text)),
                },
            }
        }
        (project, unknown)
    }

    pub fn write(&self, unknown: &Unknown) -> String {
        let mut out = String::new();
        title(&mut out, &self.name);
        text(&mut out, &self.overview);
        notes(&mut out, &self.notes);
        part(&mut out, "## Areas", &to_list(self.areas.iter().map(String::as_str)));
        let mut list = String::new();
        let mut column = "";
        for entry in &self.tasks {
            if entry.column != column {
                column = &entry.column;
                list += &format!("\n### {column}\n\n");
            }
            let name = entry.path.trim_start_matches("tasks/").trim_end_matches(".md");
            list += format!("- [{name}]({}) {}", entry.path, entry.title).trim_end();
            list.push('\n');
        }
        part(&mut out, "## Tasks", &list);
        unknown.parts.iter().for_each(|(name, text)| part(&mut out, &format!("## {name}"), text));
        out
    }
}

impl DigestText {
    pub fn read(text: &str) -> DigestText {
        let (head, _) = split_parts(&plain(text));
        let (area, body) = split_title(&head);
        DigestText { area: area.map(|a| crate::area_name(&a)).unwrap_or_default(), body }
    }

    pub fn write(&self) -> String {
        let mut out = String::new();
        title(&mut out, &self.area);
        text(&mut out, &self.body);
        out
    }
}

// Reading

/// Also the names that the board shows and those that people use for the same.
fn status(text: &str) -> Status {
    match text.to_lowercase().replace(['-', '_'], " ").as_str() {
        "doing" | "in progress" | "started" => Status::Doing,
        "review" | "to review" | "in review" => Status::Review,
        "done" | "finished" | "completed" | "accepted" => Status::Done,
        _ => Status::Todo,
    }
}

/// The lines between the first two `---`, and what follows.
fn split_fields(text: &str) -> (Vec<&str>, &str) {
    let Some(rest) = text.strip_prefix("---\n") else { return (Vec::new(), text) };
    let mut end = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            return (rest[..end].lines().collect(), &rest[end + line.len()..]);
        }
        end += line.len();
    }
    (Vec::new(), text)
}

fn split_title(head: &str) -> (Option<String>, String) {
    let head = head.trim();
    let (first, rest) = head.split_once('\n').unwrap_or((head, ""));
    match first.strip_prefix('#').filter(|t| t.is_empty() || t.starts_with([' ', '\t'])) {
        Some(title) => (Some(title.split_whitespace().collect::<Vec<_>>().join(" ")), rest.trim().to_owned()),
        None => (None, head.to_owned()),
    }
}

/// The text before the first marked heading, and the name and text of each part.
fn split_parts(text: &str) -> (String, Vec<(String, String)>) {
    let mut head = String::new();
    let mut parts: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let name = line.trim_end().strip_suffix(MARK).filter(|name| name.starts_with("##"));
        match name {
            Some(name) => parts.push((name.trim_start_matches('#').trim().to_owned(), String::new())),
            None => {
                let to = parts.last_mut().map_or(&mut head, |(_, text)| text);
                to.push_str(line);
                to.push('\n');
            }
        }
    }
    parts.iter_mut().for_each(|(_, text)| *text = shift_marks(text, false).trim().to_owned());
    (shift_marks(&head, false), parts)
}

/// `None` when the part is no note; an empty one says nothing.
fn note(name: &str, text: &str) -> Option<Option<NoteText>> {
    let author = match name {
        OWNER => Author::Owner,
        _ if name.starts_with("Note") => Author::Agent,
        _ => return None,
    };
    Some((!text.is_empty()).then(|| NoteText { author, body: text.to_owned() }))
}

fn entries(text: &str) -> Vec<Entry> {
    let mut column = "";
    let mut entries = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("### ") {
            column = name.trim();
        } else if let Some((_, rest)) = line.split_once("](")
            && let Some((path, title)) = rest.split_once(')')
        {
            entries.push(Entry { path: path.into(), title: title.trim().into(), column: column.into() });
        }
    }
    entries
}

fn from_list(text: &str) -> Vec<String> {
    text.lines().map(|line| line.strip_prefix("- ").unwrap_or(line).trim_end().to_owned()).collect()
}

fn unquoted(value: &str) -> &str {
    value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value)
}

// Writing

fn title(out: &mut String, title: &str) {
    *out += format!("# {title}").trim_end();
    out.push('\n');
}

fn text(out: &mut String, text: &str) {
    if !text.is_empty() {
        *out += &format!("\n{}\n", shift_marks(text, true));
    }
}

/// An empty part is left out.
fn part(out: &mut String, heading: &str, body: &str) {
    let body = body.trim();
    if !body.is_empty() {
        *out += &format!("\n{heading} {MARK}\n");
        text(out, body);
    }
}

fn notes(out: &mut String, notes: &[NoteText]) {
    for note in notes {
        let name = if note.author == Author::Owner { OWNER } else { AGENT };
        part(out, &format!("## {name}"), &note.body);
    }
}

fn to_list<'a>(lines: impl Iterator<Item = &'a str>) -> String {
    lines.map(|line| if line.trim().is_empty() { "\n".into() } else { format!("- {line}\n") }).collect()
}

/// A mark inside a text gets one more backslash when it is written and loses it when read.
fn shift_marks(text: &str, more: bool) -> String {
    let (open, close) = ("<!-- ", "shive -->");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(open) {
        let (before, after) = rest.split_at(at + open.len());
        out += before;
        let name = after.trim_start_matches('\\');
        rest = after;
        if name.starts_with(close) {
            if more {
                out.push('\\');
            } else {
                rest = after.strip_prefix('\\').unwrap_or(after);
            }
        }
    }
    out + rest
}
