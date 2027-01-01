//! The Shive board: projects, tasks, notes and digests in one SQLite file.
//!
//! The desktop app and every MCP server process open the same file, so all rules
//! about what may happen to a task live here and nowhere else.

mod folder;
mod markdown;
mod place;
mod process;
mod run;
mod schema;
mod store;

pub use folder::{Folder, Synced, Unreadable};
pub use markdown::{FORMATS, first_line, separates_folders};
pub use place::board_path;
pub use process::Process;
pub use run::{Run, RunState};
pub use store::{Store, area_name};

use std::path::PathBuf;

/// Area used when a task is created without one.
pub const DEFAULT_AREA: &str = "general";

#[derive(Debug)]
pub enum Error {
    /// The request breaks a board rule. The text tells the caller what to do instead.
    Rule(String),
    /// A folder cannot become a project. The text is what the problem is about.
    Folder(FolderProblem, String),
    Storage(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderProblem {
    /// Windows does not allow this name.
    Name,
    /// This place is not there, or its disk is not.
    Unreachable,
    /// The place lies inside the project with this folder.
    Taken,
    /// This folder belongs to Windows or a program, or holds the home folder.
    System,
    /// Windows did not make the folder, for this reason.
    NotMade,
    /// Windows did not let the tasks into the folder, for this reason.
    NotWritten,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Rule(text) | Error::Storage(text) => f.write_str(text),
            Error::Folder(problem, about) => match problem {
                FolderProblem::Name => write!(f, "Windows does not allow the name \"{about}\"."),
                FolderProblem::Unreachable => write!(f, "{about} cannot be reached."),
                FolderProblem::Taken => write!(f, "This place belongs to the project {about}."),
                FolderProblem::System => write!(f, "{about} is not a project folder."),
                FolderProblem::NotMade => write!(f, "The folder was not made: {about}"),
                FolderProblem::NotWritten => write!(f, "The tasks were not written to the folder: {about}"),
            },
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
    pub(crate) fn parse(text: &str) -> Status {
        Status::ALL.into_iter().find(|s| s.as_str() == text).unwrap_or(Status::Todo)
    }
}

/// When a task is to be done. It never moves a card: agents take the most urgent task first,
/// and among equal ones the upper one. Less urgent ones compare as smaller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// Small things for when nothing more important is left.
    Whenever,
    #[default]
    Normal,
    Urgent,
}

impl Priority {
    /// Most urgent first, as lists offer them.
    pub const ALL: [Priority; 3] = [Priority::Urgent, Priority::Normal, Priority::Whenever];

    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Urgent => "urgent",
            Priority::Normal => "normal",
            Priority::Whenever => "whenever",
        }
    }

    /// Stored as a number around 0, so that a newer Shive can add finer steps.
    pub(crate) fn number(self) -> i64 {
        match self {
            Priority::Urgent => 1,
            Priority::Normal => 0,
            Priority::Whenever => -1,
        }
    }

    pub(crate) fn from_number(number: i64) -> Priority {
        match number {
            1.. => Priority::Urgent,
            0 => Priority::Normal,
            _ => Priority::Whenever,
        }
    }
}

/// Where in a column a task goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Where it belongs by itself: at the top when it is accepted or comes back to `Todo`,
    /// otherwise at the end.
    Natural,
    /// In front of another task, or the natural place when that one is not in the column.
    Before(i64),
    End,
}

/// The place of a task in a column without it.
///
/// The window shows a move before it is written, so both sides have to ask here.
pub fn landing(column: &[i64], card: &Card, status: Status, spot: Spot) -> usize {
    let on_top = status == Status::Done || status == Status::Todo && card.came_back();
    let natural = if on_top { 0 } else { column.len() };
    match spot {
        Spot::Natural => natural,
        Spot::Before(id) => column.iter().position(|other| *other == id).unwrap_or(natural),
        Spot::End => column.len(),
    }
}

/// The order in which the owner wants to see the cards of a column when it is sorted: first what
/// waits for an answer, then what came back, then the most urgent, and among equal ones the oldest.
pub fn sorted<'a>(cards: impl Iterator<Item = &'a Card>) -> Vec<i64> {
    let mut cards: Vec<&Card> = cards.collect();
    cards.sort_by_key(|c| (!c.asks(), !c.worked_on(), std::cmp::Reverse(c.priority), c.created_at, c.id));
    cards.into_iter().map(|c| c.id).collect()
}

/// How many tasks the files of the project folder have changed since the owner was told last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct News {
    /// Waiting for the owner now.
    pub review: i64,
    pub added: i64,
    /// Changed in any other way.
    pub changed: i64,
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
    /// How many tasks it has, in all states.
    pub tasks: i64,
    /// The tasks are also in the project folder.
    pub shared: bool,
    /// What the owner tells every agent that Shive starts here.
    pub instructions: String,
}

/// A task as a list shows it: everything except the long texts.
#[derive(Clone, Debug)]
pub struct Card {
    /// Identifies the task on the whole board. Only the window uses it.
    pub id: i64,
    /// What people and agents call it. Every project counts from 1.
    pub number: i64,
    pub title: String,
    pub area: String,
    pub status: Status,
    /// First line of the outcome summary without markup, empty until the task is finished once.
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
    pub created_at: i64,
    /// Files of the project folder have added or changed it, and the owner has not opened it since.
    pub outside: bool,
    /// The checkout in which an agent took it up last, empty while that is unknown.
    pub worktree: String,
    /// Who works on it, while it is in progress and that is known.
    pub agent: Option<Agent>,
}

/// An agent that has taken up a task.
#[derive(Clone, Debug)]
pub struct Agent {
    /// As its program calls itself, possibly empty.
    pub name: String,
    /// The server of its conversation, which ends together with it.
    pub process: Process,
    /// Whether the conversation was still open when the board was read.
    pub here: bool,
    /// Its last call to Shive in the time of this computer, without the day if that is today.
    pub seen: String,
}

impl Card {
    /// The owner has just added it and not even named it, so agents do not see it.
    pub fn is_draft(&self) -> bool {
        self.title.is_empty()
    }

    /// It is to be done, but an agent has already worked on it and something was not right yet.
    pub fn worked_on(&self) -> bool {
        self.status == Status::Todo && !self.asks() && self.came_back()
    }

    /// The owner sent a finished task back for changes.
    pub fn returned(&self) -> bool {
        self.status == Status::Todo && !self.gist.is_empty()
    }

    /// An agent asked the owner and cannot go on without the answer.
    pub fn asks(&self) -> bool {
        self.open_questions > 0 && self.status != Status::Done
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
    /// Any folder of the checkout an agent works in.
    pub worktree: Option<PathBuf>,
}
