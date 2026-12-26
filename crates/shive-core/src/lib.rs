//! The Shive board: projects, tasks, notes and digests in one SQLite file.
//!
//! The desktop app and every MCP server process open the same file, so all rules
//! about what may happen to a task live here and nowhere else.

mod place;
mod schema;
mod store;

pub use place::{board_path, project_root};
pub use store::Store;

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
    /// The outcome is already covered by the digest of its area.
    pub digested: bool,
}

impl Card {
    /// The owner sent a finished task back for changes.
    pub fn returned(&self) -> bool {
        self.status == Status::Todo && !self.gist.is_empty()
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
}

/// Fields left as `None` stay as they are.
#[derive(Clone, Debug, Default)]
pub struct TaskEdit {
    pub title: Option<String>,
    pub body: Option<String>,
    pub area: Option<String>,
}
