//! The storage thread. It alone touches the board file, so the window never waits for disk.

use crate::agents::{self, Followed, Model, Order, Part, Program, Reader};
use crate::language;
use crate::update::Origin;
use shive_core::{
    Card, Digest, Error, Folder, News, Note, Process, Project, Result, Run, RunState, Store, Synced, Task, Unreadable,
    board_path,
};
use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
    sync::{Arc, mpsc},
    thread::JoinHandle,
    time::{Duration, SystemTime},
};

/// How often to look for changes made by agents.
const POLL: Duration = Duration::from_secs(1);

/// A write. It can run again when the owner retries after a failure.
pub type Job = Arc<dyn Fn(&mut Store) -> Result<()> + Send + Sync>;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Screen {
    /// Whatever the window showed last.
    #[default]
    Last,
    Start,
    Project(i64),
}

/// What the window shows.
#[derive(Clone, Default)]
pub struct View {
    pub screen: Screen,
    pub task: Option<i64>,
    pub query: String,
}

/// Everything the window needs to draw a [`View`].
pub struct Snapshot {
    /// Number of the view request this answers.
    pub request: u64,
    pub language: String,
    /// Empty until the owner chooses one.
    pub theme: String,
    /// Empty until the owner chooses one.
    pub text_size: String,
    pub projects: Vec<Project>,
    /// `None` on the start screen.
    pub project: Option<Project>,
    /// Whether its folder and the board say the same.
    pub folder: Folder,
    /// Files in its folder that are left alone until somebody repairs them.
    pub unreadable: BTreeMap<String, Unreadable>,
    pub areas: Vec<String>,
    pub cards: Vec<Card>,
    /// Tasks matching the query; `None` when there is no query.
    pub hits: Option<HashSet<i64>>,
    pub notes: Vec<Note>,
    pub digests: Vec<Digest>,
    pub task: Option<(Task, Vec<Note>)>,
    /// What Shive has started in this project, the latest first.
    pub runs: Vec<Run>,
    /// What is known about the programs, in the order of [`Program::ALL`].
    pub offers: Vec<Offer>,
    /// The place of the program that got the last order.
    pub program: usize,
}

/// What a program offers, and what the owner has chosen of it last.
#[derive(Clone, Default)]
pub struct Offer {
    pub models: Vec<Model>,
    /// Empty stands for the first one.
    pub model: String,
    /// Empty for the one the model takes by itself.
    pub effort: String,
}

pub enum Event {
    Loaded(Box<Snapshot>),
    Failed(Job, Error),
    /// The new project is open. With its folder if that was there before.
    Created(Option<String>),
    /// Files of the project folder have changed tasks.
    News(News),
    /// The chosen folder cannot be a project.
    FolderRefused(Error),
    /// A run has begun.
    Started,
    /// An agent could not be started, for this reason.
    NotStarted(String),
    /// An agent could not be stopped.
    NotStopped(String),
    /// An agent has ended by itself, with these last words.
    Ended(Run, RunState, String),
    /// What was added to the conversation of this request. The first time all of it.
    Said(u64, Vec<Part>),
    /// A newer Shive was installed. Comes once.
    Outdated,
}

enum Message {
    Show(u64, View),
    OpenFolder(u64, PathBuf),
    /// Makes a folder with this name in a place and opens it. Its tasks may be files in it too.
    CreateProject(u64, PathBuf, String, bool),
    /// Adds a draft to an area of a project and opens it.
    AddDraft(u64, i64, String),
    Do(Job),
    Delegate(Box<Order>),
    StopRun(i64),
    /// Tells from now on what is said in this run, or no longer.
    Listen(u64, Option<i64>),
}

pub struct Worker {
    sender: mpsc::Sender<Message>,
    thread: JoinHandle<()>,
    request: u64,
    listening: u64,
}

impl Worker {
    pub fn start(report: impl Fn(Event) + Send + 'static) -> Worker {
        let (sender, inbox) = mpsc::channel();
        let thread = std::thread::spawn(move || run(inbox, report));
        let mut worker = Worker { sender, thread, request: 0, listening: 0 };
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

    pub fn create_project(&mut self, place: PathBuf, name: String, shared: bool) {
        self.request += 1;
        self.send(Message::CreateProject(self.request, place, name, shared));
    }

    pub fn add_draft(&mut self, project: i64, area: String) {
        self.request += 1;
        self.send(Message::AddDraft(self.request, project, area));
    }

    pub fn run(&self, job: Job) {
        self.send(Message::Do(job));
    }

    /// Starts an agent. Not a [`Job`], because repeating it could start a second one.
    pub fn delegate(&self, order: Order) {
        self.send(Message::Delegate(Box::new(order)));
    }

    pub fn stop_run(&self, run: i64) {
        self.send(Message::StopRun(run));
    }

    /// Reports the conversation of a run as [`Event::Said`] with the number that this returns,
    /// until the next call.
    pub fn listen(&mut self, run: Option<i64>) -> u64 {
        self.listening += 1;
        self.send(Message::Listen(self.listening, run));
        self.listening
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
    // What the last look at the project folder found.
    let mut found = Synced::default();
    // When the next task goes to the archive.
    let mut due = None;
    let mut followed = Followed::default();
    let mut reader: Option<(u64, Reader)> = None;
    // The agents that were there when the window was drawn.
    let mut agents: Vec<Process> = Vec::new();
    let mut origin = Some(Origin::new());
    loop {
        let message = match inbox.recv_timeout(POLL) {
            Ok(message) => Some(message),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                store.iter().for_each(|board| leave_task(board, &view));
                return;
            }
        };
        let idle = matches!(message, None | Some(Message::Listen(..)));
        if let Some(Message::Listen(number, run)) = message {
            reader = run.map(|run| (number, Reader::new(run)));
        }
        if let Some((number, reader)) = &mut reader
            && let Some(news) = reader.look()
        {
            report(Event::Said(*number, news));
        }
        if origin.take_if(|origin| origin.replaced()).is_some() {
            report(Event::Outdated);
        }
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
                    Some(Message::OpenFolder(..) | Message::CreateProject(..)) => report(Event::FolderRefused(error)),
                    Some(Message::AddDraft(number, project, area)) => {
                        request = number;
                        report(Event::Failed(adding(project, area), error));
                    }
                    Some(Message::Delegate(_)) => report(Event::NotStarted(error.to_string())),
                    Some(Message::StopRun(_)) => report(Event::NotStopped(error.to_string())),
                    Some(Message::Listen(..)) | None => {}
                }
                continue;
            }
        };
        match message {
            Some(Message::Show(number, wanted)) => {
                let _ = match wanted.screen {
                    Screen::Project(id) if wanted.screen != view.screen => board.set_shown_project(Some(id)),
                    Screen::Start if wanted.screen != view.screen => board.set_shown_project(None),
                    _ => Ok(()),
                };
                if wanted.task != view.task {
                    leave_task(board, &view);
                }
                (request, view) = (number, wanted);
            }
            Some(Message::OpenFolder(number, folder)) => {
                request = number;
                match board.open_project(&folder) {
                    Ok(project) => enter(board, &mut view, &project),
                    Err(error) => report(Event::FolderRefused(error)),
                }
            }
            Some(Message::CreateProject(number, place, name, shared)) => {
                request = number;
                match board.create_project(&place, &name) {
                    Ok((project, existed)) => {
                        enter(board, &mut view, &project);
                        report(Event::Created(existed.then_some(project.root)));
                        if let Some(Err(error)) = shared.then(|| board.set_shared(project.id, true)) {
                            report(Event::Failed(Arc::new(|_| Ok(())), error));
                        }
                    }
                    Err(error) => report(Event::FolderRefused(error)),
                }
            }
            Some(Message::AddDraft(number, project, area)) => {
                request = number;
                match board.add_draft(project, &area) {
                    Ok(task) => {
                        leave_task(board, &view);
                        view.task = Some(task);
                    }
                    Err(error) => report(Event::Failed(adding(project, area), error)),
                }
            }
            Some(Message::Do(job)) => {
                if let Err(error) = job(board) {
                    report(Event::Failed(job, error));
                }
            }
            Some(Message::Delegate(order)) => match agents::start(board, &order) {
                Ok(()) => {
                    followed.renew(board);
                    report(Event::Started);
                }
                Err(reason) => report(Event::NotStarted(reason)),
            },
            Some(Message::StopRun(id)) => {
                // It may have ended in the meantime.
                let run = board.open_runs().unwrap_or_default().into_iter().find(|run| run.id == id);
                if let Some(Err(reason)) = run.map(|run| agents::stop(board, &run)) {
                    report(Event::NotStopped(reason));
                }
                followed.renew(board);
            }
            Some(Message::Listen(..)) | None => {}
        }
        if let (Screen::Last, Ok(Some(id))) = (view.screen, board.shown_project()) {
            let _ = board.set_shown_project(Some(id));
            view.screen = Screen::Project(id);
        }
        let synced = match view.screen {
            Screen::Project(id) => board.sync(id).unwrap_or_default(),
            _ => Synced::default(),
        };
        let news = synced.changed || synced.folder != found.folder || synced.refused != found.refused;
        found = synced;
        let (spoken, ended) = followed.look(board);
        ended.into_iter().for_each(|(run, state, words)| report(Event::Ended(run, state, words)));
        let left = agents.iter().any(|agent| !agent.runs());
        let version = board.version().unwrap_or(seen);
        if idle && !news && !spoken && !left && version == seen && due.is_none_or(|due| now() < due) {
            continue;
        }
        seen = version;
        due = board.archive_old().unwrap_or(due);
        if let Screen::Project(id) = view.screen
            && let Ok(Some(news)) = board.take_news(id)
        {
            report(Event::News(news));
        }
        let _ = view.task.map_or(Ok(()), |task| board.set_opened(task));
        followed.renew(board);
        match load(board, &view, request, &found, &followed) {
            Ok(snapshot) => {
                let here = snapshot.cards.iter().filter_map(|card| card.agent.as_ref()).filter(|agent| agent.here);
                agents = here.map(|agent| agent.process).collect();
                report(Event::Loaded(Box::new(snapshot)));
            }
            Err(error) => report(Event::Failed(Arc::new(|_| Ok(())), error)),
        }
    }
}

fn now() -> i64 {
    SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_secs() as i64)
}

/// Shows a project that was just opened from a folder.
fn enter(board: &mut Store, view: &mut View, project: &Project) {
    let _ = board.set_shown_project(Some(project.id));
    leave_task(board, view);
    *view = View { screen: Screen::Project(project.id), query: std::mem::take(&mut view.query), task: None };
}

/// Every way of leaving a task passes here, after its last edit was written.
fn leave_task(board: &Store, view: &View) {
    let _ = view.task.map_or(Ok(()), |task| board.discard_empty(task));
}

/// Repeats a failed [`Message::AddDraft`], without opening the task.
fn adding(project: i64, area: String) -> Job {
    Arc::new(move |board| board.add_draft(project, &area).map(drop))
}

fn open(store: &mut Option<Store>) -> Result<&mut Store> {
    if store.is_none() {
        let board = Store::open(&board_path())?;
        board.purge()?;
        agents::tidy(&board);
        if board.window_language()?.is_none() {
            board.set_window_language(language::of_windows())?;
        }
        *store = Some(board);
    }
    Ok(store.as_mut().expect("opened above"))
}

fn load(store: &Store, view: &View, request: u64, found: &Synced, followed: &Followed) -> Result<Snapshot> {
    let projects = store.projects()?;
    let project = projects.iter().find(|p| view.screen == Screen::Project(p.id)).cloned();
    let mut snapshot = Snapshot {
        request,
        language: store.window_language()?.unwrap_or_default(),
        theme: store.window_theme()?.unwrap_or_default(),
        text_size: store.window_text_size()?.unwrap_or_default(),
        projects,
        project,
        folder: found.folder.clone(),
        unreadable: found.refused.clone(),
        areas: Vec::new(),
        cards: Vec::new(),
        hits: None,
        notes: Vec::new(),
        digests: Vec::new(),
        task: None,
        runs: Vec::new(),
        offers: Program::ALL.iter().map(|program| offer(store, *program)).collect::<Result<_>>()?,
        program: store
            .agent_setting("last")?
            .and_then(|last| Program::ALL.iter().position(|program| program.command() == last))
            .unwrap_or(0),
    };
    if let Some(id) = snapshot.project.as_ref().map(|p| p.id) {
        snapshot.areas = store.areas(id)?;
        snapshot.cards = store.cards(id, None)?;
        snapshot.notes = store.notes(id, None)?;
        snapshot.digests = store.digests(id)?;
        snapshot.runs = store.runs(id)?;
        followed.complete(&mut snapshot.runs);
        if !view.query.trim().is_empty() {
            snapshot.hits = Some(store.search(id, &view.query)?.iter().map(|c| c.id).collect());
        }
        if let Some(task) = view.task.filter(|t| snapshot.cards.iter().any(|c| c.id == *t)) {
            snapshot.task = Some((store.task(task)?, store.notes(id, Some(task))?));
        }
    }
    Ok(snapshot)
}

fn offer(store: &Store, program: Program) -> Result<Offer> {
    let known = |what: &str| store.agent_setting(&format!("{}.{what}", program.command()));
    Ok(Offer {
        models: agents::read_models(&known("models")?.unwrap_or_default()),
        model: known("model")?.unwrap_or_default(),
        effort: known("effort")?.unwrap_or_default(),
    })
}

/// Keeps what the owner has chosen for the next time.
pub fn remember_offer(store: &Store, program: Program, offer: &Offer) -> Result<()> {
    let name = program.command();
    store.set_agent_setting("last", name)?;
    store.set_agent_setting(&format!("{name}.model"), &offer.model)?;
    store.set_agent_setting(&format!("{name}.effort"), &offer.effort)
}

pub fn remember_models(store: &Store, program: Program, models: &[Model]) -> Result<()> {
    store.set_agent_setting(&format!("{}.models", program.command()), &agents::write_models(models))
}
