//! The Shive board: projects, tasks, notes and digests in one SQLite file.
//!
//! The desktop app and every MCP server process open the same file, so all rules
//! about what may happen to a task live here and nowhere else.

mod place;
mod schema;
mod store;

pub use place::{board_path, project_root};
pub use store::{Store, area_name};

/// Area used when a task is created without one.
pub const DEFAULT_AREA: &str = "general";

#[derive(Debug)]
pub enum Error {
    /// The request breaks a board rule. The text tells the caller what to do instead.
    Rule(String),
    Storage(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Rule(text) | Error::Storage(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Storage(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Board columns, in the order a task travels through them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Todo,
    Doing,
    /// Finished by an agent, waiting for the owner's verdict.
    Review,
    /// Accepted by the owner. Only the desktop app moves tasks here.
    Done,
}

impl Status {
    pub const ALL: [Status; 4] = [Status::Todo, Status::Doing, Status::Review, Status::Done];

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Doing => "doing",
            Status::Review => "review",
            Status::Done => "done",
        }
    }

    /// Unknown values come from a newer Shive; such tasks stay visible as `Todo`.
    fn parse(text: &str) -> Status {
        Status::ALL.into_iter().find(|s| s.as_str() == text).unwrap_or(Status::Todo)
    }
}

/// How much a task matters. Less important ones compare as smaller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl Priority {
    /// Most important first, as lists offer them.
    pub const ALL: [Priority; 3] = [Priority::High, Priority::Normal, Priority::Low];

    pub fn as_str(self) -> &'static str {
        match self {
            Priority::High => "high",
            Priority::Normal => "normal",
            Priority::Low => "low",
        }
    }

    /// Stored as a number around 0, so that a newer Shive can add finer steps.
    fn number(self) -> i64 {
        match self {
            Priority::High => 1,
            Priority::Normal => 0,
            Priority::Low => -1,
        }
    }

    fn from_number(number: i64) -> Priority {
        match number {
            1.. => Priority::High,
            0 => Priority::Normal,
            _ => Priority::Low,
        }
    }
}

/// Where in a column a task goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Where it belongs by itself: accepted tasks at the top; in `Todo` at the top of its
    /// priority when it comes back and at the end of it otherwise; elsewhere at the end.
    Natural,
    /// In front of another task, or the natural place when that one is not in the column.
    Before(i64),
    End,
}

/// The place of a task in a column without it, and the priority it has there. `Todo` is
/// always in order of priority, so a task put between others takes the nearest one that fits.
///
/// The window shows a move before it is written, so both sides have to ask here.
pub fn landing(column: &[(i64, Priority)], card: &Card, status: Status, spot: Spot) -> (usize, Priority) {
    let first = |fits: &dyn Fn(Priority) -> bool| column.iter().position(|(_, p)| fits(*p)).unwrap_or(column.len());
    let natural = || match status {
        Status::Done => 0,
        Status::Todo if card.came_back() => first(&|p| p <= card.priority),
        Status::Todo => first(&|p| p < card.priority),
        Status::Doing | Status::Review => column.len(),
    };
    let at = match spot {
        Spot::Natural => natural(),
        Spot::Before(id) => column.iter().position(|(other, _)| *other == id).unwrap_or_else(natural),
        Spot::End => column.len(),
    };
    if status != Status::Todo {
        return (at, card.priority);
    }
    let above = at.checked_sub(1).map_or(Priority::High, |i| column[i].1);
    let below = column.get(at).map_or(Priority::Low, |(_, p)| *p);
    (at, card.priority.max(below).min(above))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Author {
    Owner,
    Agent,
}

impl Author {
    fn as_str(self) -> &'static str {
        match self {
            Author::Owner => "owner",
            Author::Agent => "agent",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub root: String,
    /// What the project is and where things live, written by agents.
    pub overview: String,
    /// The owner took it off the lists of the window.
    pub hidden: bool,
}

/// A task as a list shows it: everything except the long texts.
#[derive(Clone, Debug)]
pub struct Card {
    pub id: i64,
    pub title: String,
    pub area: String,
    pub status: Status,
    /// First line of the outcome summary, empty until the task is finished once.
    pub gist: String,
    pub notes: i64,
    /// The outcome is covered by the digest of its area, or needs none.
    pub digested: bool,
    pub priority: Priority,
    /// The owner wants a proposal before anything is built.
    pub unsure: bool,
    /// The owner expects something in this task that later agents need to know.
    pub remember: bool,
    pub questions: i64,
    pub open_questions: i64,
    /// When the task left the board for the archive.
    pub archived_at: Option<i64>,
    /// The owner has said everything, so agents may take it.
    pub handed: bool,
}

impl Card {
    /// The owner is still writing or correcting it, so agents do not see it.
    pub fn with_owner(&self) -> bool {
        self.title.is_empty() || self.status == Status::Todo && !self.handed
    }

    /// The owner has looked at it and handed it over once more.
    pub fn handed_back(&self) -> bool {
        self.status == Status::Todo && !self.with_owner() && !self.asks() && self.came_back()
    }

    /// Whether it still counts as handed over in another column. What comes back from the
    /// owner waits until the corrections are written; what an agent gives back does not.
    pub fn handed_in(&self, status: Status) -> bool {
        self.handed && !(status == Status::Todo && matches!(self.status, Status::Review | Status::Done))
    }

    /// The owner sent a finished task back for changes.
    pub fn returned(&self) -> bool {
        self.status == Status::Todo && !self.gist.is_empty()
    }

    /// An agent asked the owner and cannot go on without the answer.
    pub fn asks(&self) -> bool {
        self.open_questions > 0 && self.status != Status::Done
    }

    /// Nothing happens to the task until the owner looks at it.
    pub fn needs_owner(&self) -> bool {
        self.status == Status::Review || self.asks()
    }

    /// Has been with the owner before, so an agent already spent work on it.
    fn came_back(&self) -> bool {
        !self.gist.is_empty() || self.questions > 0
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub card: Card,
    pub project_id: i64,
    pub body: String,
    /// Outcome written by the agent that finished the task.
    pub summary: String,
    /// One `path - what is there` per line.
    pub files: String,
    /// What agents asked the owner, oldest first.
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug)]
pub struct Question {
    pub id: i64,
    pub body: String,
    pub options: Vec<String>,
    /// One of the options or the owner's own words, empty while the question is open.
    pub answer: String,
}

#[derive(Clone, Debug)]
pub struct NewQuestion {
    pub body: String,
    pub options: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub id: i64,
    pub author: Author,
    pub body: String,
}

/// Rolled-up knowledge about one area, replacing the outcomes it covers.
#[derive(Clone, Debug)]
pub struct Digest {
    pub area: String,
    pub body: String,
}

#[derive(Clone, Debug, Default)]
pub struct NewTask {
    pub title: String,
    pub body: String,
    pub area: String,
    pub priority: Priority,
    pub unsure: bool,
    pub remember: bool,
}

/// Fields left as `None` stay as they are.
#[derive(Clone, Debug, Default)]
pub struct TaskEdit {
    pub title: Option<String>,
    pub body: Option<String>,
    pub area: Option<String>,
    pub priority: Option<Priority>,
    pub unsure: Option<bool>,
    pub remember: Option<bool>,
}
