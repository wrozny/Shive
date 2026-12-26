//! The storage thread. It alone touches the board file, so the window never waits for disk.

use shive_core::{Card, Digest, Error, Note, Project, Result, Store, Task, board_path};
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{Arc, mpsc},
    thread::JoinHandle,
    time::Duration,
};

/// How often to look for changes made by agents.
const POLL: Duration = Duration::from_secs(1);

/// A write. It can run again when the owner retries after a failure.
pub type Job = Arc<dyn Fn(&mut Store) -> Result<()> + Send + Sync>;

/// What the window shows.
#[derive(Clone, Default)]
pub struct View {
    /// `None` means the project used most recently.
    pub project: Option<i64>,
    pub task: Option<i64>,
    pub query: String,
}

/// Everything the window needs to draw a [`View`].
pub struct Snapshot {
    /// Number of the view request this answers.
    pub request: u64,
    pub language: Option<String>,
    pub projects: Vec<Project>,
    pub project: Option<Project>,
    pub cards: Vec<Card>,
    /// Tasks matching the query; `None` when there is no query.
    pub hits: Option<HashSet<i64>>,
    pub notes: Vec<Note>,
    pub digests: Vec<Digest>,
    pub task: Option<(Task, Vec<Note>)>,
}

pub enum Event {
    Loaded(Box<Snapshot>),
    Failed(Job, Error),
    /// The chosen folder cannot be a project.
    FolderRefused(Error),
}

enum Message {
    Show(u64, View),
    OpenFolder(u64, PathBuf),
    Do(Job),
}

pub struct Worker {
    sender: mpsc::Sender<Message>,
    thread: JoinHandle<()>,
    request: u64,
}

impl Worker {
    pub fn start(report: impl Fn(Event) + Send + 'static) -> Worker {
        let (sender, inbox) = mpsc::channel();
        let thread = std::thread::spawn(move || run(inbox, report));
        let mut worker = Worker { sender, thread, request: 0 };
        worker.show(View::default());
        worker
    }

    /// Number of the latest view request. Snapshots of older ones are out of date.
    pub fn request(&self) -> u64 {
        self.request
    }

    pub fn show(&mut self, view: View) {
        self.request += 1;
        self.send(Message::Show(self.request, view));
    }

    /// Opens the project of a folder, adding it to the board if needed.
    pub fn open_folder(&mut self, folder: PathBuf) {
        self.request += 1;
        self.send(Message::OpenFolder(self.request, folder));
    }

    pub fn run(&self, job: Job) {
        self.send(Message::Do(job));
    }

    /// Finishes all queued writes.
    pub fn finish(self) {
        drop(self.sender);
        let _ = self.thread.join();
    }

    fn send(&self, message: Message) {
        self.sender.send(message).expect("the storage thread runs as long as the window");
    }
}

fn run(inbox: mpsc::Receiver<Message>, report: impl Fn(Event)) {
    let mut store = None;
    let mut view = View::default();
    let mut request = 0;
    let mut seen = 0;
    loop {
        let message = match inbox.recv_timeout(POLL) {
            Ok(message) => Some(message),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        };
        let idle = message.is_none();
        let board = match open(&mut store) {
            Ok(board) => board,
            Err(error) => {
                // Retrying a lost view request only needs a reload, which follows every job.
                match message {
                    Some(Message::Do(job)) => report(Event::Failed(job, error)),
                    Some(Message::Show(number, wanted)) => {
                        (request, view) = (number, wanted);
                        report(Event::Failed(Arc::new(|_| Ok(())), error));
                    }
                    Some(Message::OpenFolder(..)) => report(Event::FolderRefused(error)),
                    None => {}
                }
                continue;
            }
        };
        match message {
            Some(Message::Show(number, wanted)) => {
                if wanted.project.is_some() && wanted.project != view.project {
                    let _ = board.mark_opened(wanted.project.unwrap_or_default());
                }
                (request, view) = (number, wanted);
            }
            Some(Message::OpenFolder(number, folder)) => {
                request = number;
                match board.open_project(&folder) {
                    Ok(project) => {
                        let _ = board.mark_opened(project.id);
                        view = View { project: Some(project.id), query: std::mem::take(&mut view.query), task: None };
                    }
                    Err(error) => report(Event::FolderRefused(error)),
                }
            }
            Some(Message::Do(job)) => {
                if let Err(error) = job(board) {
                    report(Event::Failed(job, error));
                }
            }
            None => {}
        }
        let version = board.version().unwrap_or(seen);
        if idle && version == seen {
            continue;
        }
        seen = version;
        match load(board, &view, request) {
            Ok(snapshot) => {
                view.project = snapshot.project.as_ref().map(|p| p.id);
                report(Event::Loaded(Box::new(snapshot)));
            }
            Err(error) => report(Event::Failed(Arc::new(|_| Ok(())), error)),
        }
    }
}

fn open(store: &mut Option<Store>) -> Result<&mut Store> {
    if store.is_none() {
        let board = Store::open(&board_path())?;
        board.purge()?;
        *store = Some(board);
    }
    Ok(store.as_mut().expect("opened above"))
}

fn load(store: &Store, view: &View, request: u64) -> Result<Snapshot> {
    let projects = store.projects()?;
    let find = |id: Option<i64>| projects.iter().find(|p| Some(p.id) == id).cloned();
    let project = match find(view.project) {
        Some(project) => Some(project),
        None => find(store.recent_project()?),
    };
    let mut snapshot = Snapshot {
        request,
        language: store.window_language()?,
        projects,
        project,
        cards: Vec::new(),
        hits: None,
        notes: Vec::new(),
        digests: Vec::new(),
        task: None,
    };
    if let Some(id) = snapshot.project.as_ref().map(|p| p.id) {
        snapshot.cards = store.cards(id, None)?;
        snapshot.notes = store.notes(id, None)?;
        snapshot.digests = store.digests(id)?;
        if !view.query.trim().is_empty() {
            snapshot.hits = Some(store.search(id, &view.query)?.iter().map(|c| c.id).collect());
        }
        if let Some(task) = view.task.filter(|t| snapshot.cards.iter().any(|c| c.id == *t)) {
            snapshot.task = Some((store.task(task)?, store.notes(id, Some(task))?));
        }
    }
    Ok(snapshot)
}
