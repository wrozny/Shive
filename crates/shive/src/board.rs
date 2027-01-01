//! What the window currently shows, and what the owner's actions do to it.
//!
//! Moves and deletions change the shown board at once; the write follows on the storage
//! thread, and the snapshot that comes back confirms it.

use crate::agents::{self, Order, Program};
use crate::folders;
use crate::language::{self, LANGUAGES};
use crate::worker::{Event, Job, Offer, Screen, Snapshot, View, Worker, remember_models, remember_offer};
use crate::zoom::Zoom;
use crate::{App, AreaRow, CardRow, DigestRow, NoteRow, PartKind, ProjectRow, QuestionRow, State, ToastKind, ToastRow};
use crate::{PartRow, PickRow, ProgramRow, RunRow, StressRow};
use shive_core::{
    Author, Card, Error, Folder, FolderProblem, Note, Priority, Project, Question, Result, Run, RunState, Spot, Status,
    Store,
};
use shive_core::{News, TaskEdit, Unreadable, area_name, landing, sorted};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

/// Stored names of the sizes of the text and what they mean, in the order of the settings. A size
/// that only a newer Shive knows is shown as the normal one.
const TEXT_SIZES: [(&str, f32); 4] = [("small", 0.9), ("normal", 1.0), ("large", 1.15), ("largest", 1.3)];
const NORMAL_SIZE: usize = 1;

/// Stored names of the themes, in the order in which the settings list them. The first one
/// follows Windows and also stands for a theme that only a newer Shive knows.
const THEMES: [&str; 3] = ["windows", "light", "dark"];

/// How many projects the menu offers before it leads to the list of all of them.
const RECENT: usize = 10;

struct Toast {
    row: ToastRow,
    /// Runs when the owner presses the button of the toast.
    jobs: Vec<Job>,
    /// Project to open again afterwards.
    project: Option<i64>,
}

/// A card that the owner has put into another column.
struct Move {
    project: i64,
    task: i64,
    from: Status,
    to: Status,
    /// The cards that followed it in the old column.
    followers: Vec<i64>,
    /// The newest message at that time.
    toast: i32,
}

/// Lists shown by the window. Rows are replaced in place, so an update that changes one
/// card does not rebuild the others.
#[derive(Default)]
struct Rows {
    all_projects: Rc<VecModel<ProjectRow>>,
    projects: Rc<VecModel<ProjectRow>>,
    recent_projects: Rc<VecModel<ProjectRow>>,
    areas: Rc<VecModel<AreaRow>>,
    columns: [Rc<VecModel<CardRow>>; 4],
    project_notes: Rc<VecModel<NoteRow>>,
    task_notes: Rc<VecModel<NoteRow>>,
    task_questions: Rc<VecModel<QuestionRow>>,
    digests: Rc<VecModel<DigestRow>>,
    archive: Rc<VecModel<CardRow>>,
    toasts: Rc<VecModel<ToastRow>>,
    picks: Rc<VecModel<PickRow>>,
    stresses: Rc<VecModel<StressRow>>,
    runs: Rc<VecModel<RunRow>>,
    conversation: Rc<VecModel<PartRow>>,
    programs: Rc<VecModel<ProgramRow>>,
    models: Rc<VecModel<SharedString>>,
    efforts: Rc<VecModel<SharedString>>,
}

/// The order that the owner is putting together.
#[derive(Default)]
struct OrderDraft {
    tasks: HashSet<i64>,
    notes: HashSet<i64>,
    /// The place of the program that the owner has chosen in this window.
    program: Option<usize>,
    /// Which of the programs are installed, once that is known.
    installed: Option<[bool; Program::ALL.len()]>,
    /// The programs are being asked for their models.
    asking: bool,
    /// An agent is being started.
    starting: bool,
}

pub struct Board {
    app: Weak<App>,
    worker: Worker,
    view: View,
    /// Empty shows all areas.
    area: String,
    shown: Option<Box<Snapshot>>,
    /// Cards that appear with the snapshot being drawn.
    fresh: HashSet<i64>,
    rows: Rows,
    zoom: Zoom,
    /// A new project was asked for, and the answer is not there yet.
    creating: bool,
    toasts: Vec<Toast>,
    last_toast: i32,
    /// What can be taken back, the latest last.
    moves: Vec<Move>,
    order: OrderDraft,
    /// The run whose conversation is open, and the number under which the worker reports it.
    reading: Option<(i64, u64)>,
    /// The owner wants the newer Shive that was installed.
    restarting: bool,
}

impl Board {
    pub fn new(app: &App, worker: Worker) -> Board {
        let rows = Rows::default();
        let state = app.global::<State>();
        state.set_all_projects(model(&rows.all_projects));
        state.set_projects(model(&rows.projects));
        state.set_recent_projects(model(&rows.recent_projects));
        state.set_areas(model(&rows.areas));
        state.set_todo(model(&rows.columns[0]));
        state.set_doing(model(&rows.columns[1]));
        state.set_review(model(&rows.columns[2]));
        state.set_done(model(&rows.columns[3]));
        state.set_project_notes(model(&rows.project_notes));
        state.set_task_notes(model(&rows.task_notes));
        state.set_task_questions(model(&rows.task_questions));
        state.set_digests(model(&rows.digests));
        state.set_archive(model(&rows.archive));
        state.set_toasts(model(&rows.toasts));
        state.set_picks(model(&rows.picks));
        state.set_stresses(model(&rows.stresses));
        state.set_runs(model(&rows.runs));
        state.set_conversation(model(&rows.conversation));
        state.set_programs(model(&rows.programs));
        state.set_models(model(&rows.models));
        state.set_efforts(model(&rows.efforts));
        let languages = LANGUAGES.map(|(_, name)| SharedString::from(name));
        state.set_languages(ModelRc::new(VecModel::from(languages.to_vec())));
        Board {
            app: app.as_weak(),
            worker,
            view: View::default(),
            area: String::new(),
            shown: None,
            fresh: HashSet::new(),
            rows,
            zoom: Zoom::default(),
            creating: false,
            toasts: Vec::new(),
            last_toast: 0,
            moves: Vec::new(),
            order: OrderDraft::default(),
            reading: None,
            restarting: false,
        }
    }

    /// Finishes all writes. Tells whether Shive is to start again.
    pub fn finish(self) -> bool {
        self.worker.finish();
        self.restarting
    }

    pub fn restart(&mut self) {
        self.restarting = true;
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Loaded(snapshot) if snapshot.request == self.worker.request() => {
                let id = |snapshot: &Snapshot| snapshot.project.as_ref().map(|p| p.id);
                let known = self.shown.as_ref().filter(|old| id(old) == id(&snapshot));
                let folder = Some(&snapshot.folder).filter(|now| known.map(|old| &old.folder) != Some(now)).cloned();
                let mut unreadable = snapshot.unreadable.clone();
                unreadable.retain(|file, why| known.and_then(|old| old.unreadable.get(file)) != Some(why));
                if let Some(project) = &snapshot.project {
                    self.view.screen = Screen::Project(project.id);
                }
                self.view.task = snapshot.task.as_ref().map(|(task, _)| task.card.id);
                self.fresh = self.shown.as_ref().map_or_else(HashSet::new, |old| added(old, &snapshot));
                self.shown = Some(snapshot);
                self.render();
                self.fresh.clear();
                match folder {
                    Some(Folder::Gone) => self.toast(ToastKind::FilesGone, String::new(), None),
                    Some(Folder::Unwritten(reason)) => self.toast(ToastKind::FilesNotWritten, reason, None),
                    _ => {}
                }
                for (file, why) in unreadable {
                    let kind = match why {
                        Unreadable::Conflict => ToastKind::FileInConflict,
                        Unreadable::NoText => ToastKind::FileUnreadable,
                    };
                    self.toast(kind, file, None);
                }
            }
            Event::Loaded(_) => {}
            // The option is off again, so there is nothing to repeat.
            Event::Failed(_, Error::Folder(problem, about)) => self.toast(refusal(problem), about, None),
            Event::Failed(job, error) => self.toast(ToastKind::NotSaved, error.to_string(), Some(job)),
            Event::Created(existing) => {
                self.creating = false;
                self.area.clear();
                if let Some(app) = self.app.upgrade() {
                    let state = app.global::<State>();
                    state.set_created(state.get_created() + 1);
                }
                if let Some(folder) = existing {
                    self.toast(ToastKind::FolderExisted, folder, None);
                }
            }
            Event::News(news) => self.tell(news),
            Event::Started => {
                self.order =
                    OrderDraft { installed: self.order.installed, asking: self.order.asking, ..OrderDraft::default() };
                if let Some(app) = self.app.upgrade() {
                    let state = app.global::<State>();
                    state.set_order_words(SharedString::new());
                    state.set_delegated(state.get_delegated() + 1);
                }
                self.render();
            }
            Event::NotStarted(reason) => {
                self.order.starting = false;
                self.render();
                self.toast(ToastKind::AgentNotStarted, reason, None);
            }
            Event::Outdated => {
                self.app.upgrade().into_iter().for_each(|app| app.global::<State>().set_outdated(true));
                self.toast(ToastKind::NewerVersion, String::new(), None);
            }
            Event::Said(number, parts) if self.reading.is_some_and(|(_, wanted)| wanted == number) => {
                self.rows.conversation.extend(parts.into_iter().map(|part| PartRow {
                    kind: match part.kind {
                        agents::PartKind::Words => PartKind::Words,
                        agents::PartKind::Tool => PartKind::Tool,
                        agents::PartKind::Failure => PartKind::Failure,
                    },
                    text: part.text.into(),
                }));
                self.app.upgrade().into_iter().for_each(|app| app.global::<State>().set_conversation_read(true));
            }
            Event::Said(..) => {}
            Event::NotStopped(agent) => self.toast(ToastKind::AgentNotStopped, agent, None),
            Event::Ended(run, state, words) => {
                let kind = if state == RunState::Finished { ToastKind::AgentFinished } else { ToastKind::AgentFailed };
                let name = agents::program_name(&run);
                let detail = if words.is_empty() { name.to_owned() } else { format!("{name}: {words}") };
                self.toast(kind, detail, None);
            }
            Event::FolderRefused(error) => {
                self.creating = false;
                match error {
                    Error::Folder(problem, about) => self.toast(refusal(problem), about, None),
                    other => self.toast(ToastKind::NotSaved, other.to_string(), None),
                }
            }
        }
    }

    // Projects

    pub fn open_project(&mut self, id: i64) {
        self.go_to(Screen::Project(id));
    }

    pub fn close_project(&mut self) {
        self.go_to(Screen::Start);
    }

    fn go_to(&mut self, screen: Screen) {
        self.view.screen = screen;
        self.view.task = None;
        self.area.clear();
        self.show();
    }

    pub fn open_folder(&mut self, folder: PathBuf) {
        self.view.task = None;
        self.area.clear();
        self.worker.open_folder(folder);
    }

    /// Puts the place that a new project most likely gets into the dialog.
    pub fn suggest_place(&self) {
        let projects = self.shown.as_ref().map_or(&[][..], |shown| &shown.projects);
        self.set_place(&folders::for_new_project(projects));
    }

    pub fn set_place(&self, place: &Path) {
        if let Some(app) = self.app.upgrade() {
            app.global::<State>().set_new_place(place.to_string_lossy().as_ref().into());
        }
    }

    pub fn create_project(&mut self, place: PathBuf, name: String, shared: bool) {
        // Pressing twice would find the folder of the first press and report that it was there.
        if !std::mem::replace(&mut self.creating, true) {
            self.worker.create_project(place, name, shared);
        }
    }

    /// Keeps the tasks of the open project in its folder too, or stops that.
    pub fn share_project(&mut self, shared: bool) {
        let Some(project) = self.shown.as_mut().and_then(|shown| shown.project.as_mut()) else { return };
        project.shared = shared;
        let id = project.id;
        self.render();
        self.run(move |store| store.set_shared(id, shared));
        if !shared {
            self.toast(ToastKind::FilesRemoved, String::new(), Some(Arc::new(move |store| store.set_shared(id, true))));
        }
    }

    pub fn remove_project(&mut self, id: i64) {
        let Some(projects) = self.shown.as_mut().map(|s| &mut s.projects) else { return };
        let Some(at) = projects.iter().position(|p| p.id == id) else { return };
        let name = projects.remove(at).name;
        self.run(move |store| store.set_project_deleted(id, true));
        let undo: Job = Arc::new(move |store| store.set_project_deleted(id, false));
        self.toast(ToastKind::ProjectRemoved, name, Some(undo));
        if self.view.screen == Screen::Project(id) {
            self.toasts.last_mut().into_iter().for_each(|t| t.project = Some(id));
            self.close_project();
        } else {
            self.render();
        }
    }

    /// Takes a project off the lists without changing it.
    pub fn hide_project(&mut self, id: i64) {
        let Some(shown) = &mut self.shown else { return };
        let Some(project) = shown.projects.iter_mut().find(|p| p.id == id) else { return };
        project.hidden = true;
        let name = project.name.clone();
        self.render();
        self.run(move |store| store.set_project_hidden(id, true));
        self.toast(ToastKind::ProjectHidden, name, Some(Arc::new(move |store| store.set_project_hidden(id, false))));
    }

    pub fn edit_overview(&mut self, text: String) {
        self.in_project(move |store, project| store.set_overview(project, &text));
    }

    pub fn edit_instructions(&mut self, text: String) {
        self.in_project(move |store, project| store.set_instructions(project, &text));
    }

    // Agents

    /// The owner is about to delegate something: begins with the open task.
    pub fn begin_order(&mut self) {
        self.order.tasks = self.view.task.into_iter().collect();
        self.order.notes.clear();
        self.render();
        // An update of a program brings new models, so each window asks all of them once by itself.
        let first = self.order.installed.is_none();
        self.look_for_programs(|_, offer| first || offer.models.is_empty());
    }

    /// The owner is about to choose a model: what is known is shown at once and renewed meanwhile.
    pub fn renew_models(&mut self) {
        let Some(chosen) = self.shown.as_ref().map(|shown| self.program(shown)) else { return };
        self.look_for_programs(|place, _| place == chosen);
    }

    /// Finds out which programs are installed, and asks the wanted ones for their models.
    fn look_for_programs(&mut self, wanted: impl Fn(usize, &Offer) -> bool) {
        let Some(shown) = &self.shown else { return };
        if std::mem::replace(&mut self.order.asking, true) {
            return;
        }
        let wanted: Vec<bool> = shown.offers.iter().enumerate().map(|(place, offer)| wanted(place, offer)).collect();
        self.render();
        std::thread::spawn(move || {
            let files = Program::ALL.map(Program::find);
            let installed = files.each_ref().map(Option::is_some);
            crate::later(move |b| b.programs_found(installed));
            // Each takes a few seconds, so both are asked at once.
            let asked = Program::ALL.into_iter().zip(files).zip(wanted).filter(|(_, wanted)| *wanted);
            let asked: Vec<_> = asked
                .filter_map(|((program, file), _)| file.map(|file| (program, file)))
                .map(|(program, file)| (program, std::thread::spawn(move || program.models(&file))))
                .collect();
            let answers: Vec<_> = asked.into_iter().map(|(p, answer)| (p, answer.join().ok().flatten())).collect();
            crate::later(move |b| b.models_found(answers));
        });
    }

    fn programs_found(&mut self, installed: [bool; Program::ALL.len()]) {
        self.order.installed = Some(installed);
        self.render();
    }

    fn models_found(&mut self, answers: Vec<(Program, Option<Vec<agents::Model>>)>) {
        self.order.asking = false;
        for (program, models) in answers {
            let Some(models) = models else {
                self.toast(ToastKind::ModelsUnknown, program.name().into(), None);
                continue;
            };
            if let Some(shown) = &mut self.shown {
                shown.offers[program as usize].models.clone_from(&models);
            }
            self.run(move |store| remember_models(store, program, &models));
        }
        self.render();
    }

    /// The program the order goes to: the one chosen in this window, which may be missing so that the
    /// owner learns what it needs, or the one chosen last, or one that is installed if that is not.
    fn program(&self, shown: &Snapshot) -> usize {
        if let Some(chosen) = self.order.program {
            return chosen;
        }
        let installed = self.order.installed.filter(|installed| !installed[shown.program]);
        installed.and_then(|installed| installed.iter().position(|there| *there)).unwrap_or(shown.program)
    }

    pub fn choose_program(&mut self, place: usize) {
        self.order.program = Some(place);
        self.choose(|_| {});
    }

    pub fn choose_model(&mut self, place: usize) {
        self.choose(|offer| {
            if let Some(model) = offer.models.get(place) {
                offer.model.clone_from(&model.id);
                // Another model may not know it.
                if !model.efforts.contains(&offer.effort) {
                    offer.effort.clear();
                }
            }
        });
    }

    /// The first place leaves it to the model.
    pub fn choose_effort(&mut self, place: usize) {
        self.choose(|offer| {
            let effort = place.checked_sub(1).and_then(|place| chosen_model(offer)?.efforts.get(place).cloned());
            offer.effort = effort.unwrap_or_default();
        });
    }

    fn choose(&mut self, change: impl FnOnce(&mut Offer)) {
        let Some(place) = self.shown.as_ref().map(|shown| self.program(shown)) else { return };
        let Some(shown) = &mut self.shown else { return };
        change(&mut shown.offers[place]);
        shown.program = place;
        let (program, offer) = (Program::ALL[place], shown.offers[place].clone());
        self.render();
        self.run(move |store| remember_offer(store, program, &offer));
    }

    pub fn pick_task(&mut self, id: i64) {
        toggle(&mut self.order.tasks, id);
        self.render();
    }

    /// Picks exactly the tasks of an area, or all of them without one.
    pub fn pick_tasks(&mut self, area: &str) {
        let Some(shown) = &self.shown else { return };
        let of_area = open_to_agents(shown).into_iter().filter(|c| area.is_empty() || c.area == area);
        self.order.tasks = of_area.map(|c| c.id).collect();
        self.render();
    }

    pub fn pick_none(&mut self) {
        self.order.tasks.clear();
        self.render();
    }

    pub fn stress_note(&mut self, id: i64) {
        toggle(&mut self.order.notes, id);
        self.render();
    }

    /// Starts an agent with the order as it is.
    pub fn delegate(&mut self, words: String) {
        let Some((shown, project)) = self.shown.as_ref().and_then(|s| Some((s, s.project.as_ref()?))) else { return };
        let place = self.program(shown);
        let offer = &shown.offers[place];
        let Some(model) = chosen_model(offer) else { return };
        let tasks = open_to_agents(shown).into_iter().filter(|c| self.order.tasks.contains(&c.id));
        let order = Order {
            project: project.id,
            root: project.root.clone(),
            program: Program::ALL[place],
            model: model.clone(),
            effort: offer.effort.clone(),
            tasks: tasks.map(|c| agents::Job { id: c.id, number: c.number, title: c.title.clone() }).collect(),
            notes: shown.notes.iter().filter(|n| self.order.notes.contains(&n.id)).map(|n| n.body.clone()).collect(),
            words,
            instructions: project.instructions.clone(),
        };
        // Pressing twice would start two.
        if (order.tasks.is_empty() && order.words.trim().is_empty())
            || std::mem::replace(&mut self.order.starting, true)
        {
            return;
        }
        self.render();
        self.worker.delegate(order);
    }

    pub fn stop_run(&mut self, id: i64) {
        self.worker.stop_run(id);
    }

    /// Shows the conversation of a run, or the list of agents again for 0.
    pub fn read_run(&mut self, id: i64) {
        let run = (id != 0).then_some(id);
        if run == self.reading.map(|(run, _)| run) {
            return;
        }
        self.rows.conversation.set_vec(Vec::new());
        self.app.upgrade().into_iter().for_each(|app| app.global::<State>().set_conversation_read(false));
        let number = self.worker.listen(run);
        self.reading = run.map(|run| (run, number));
        self.render();
    }

    // Settings

    pub fn choose_language(&mut self, place: usize) {
        let Some(shown) = &mut self.shown else { return };
        let (code, _) = LANGUAGES[place];
        shown.language = code.into();
        self.render();
        self.run(move |store| store.set_window_language(code));
    }

    pub fn choose_theme(&mut self, place: usize) {
        let Some(shown) = &mut self.shown else { return };
        let theme = THEMES[place];
        shown.theme = theme.into();
        self.render();
        self.run(move |store| store.set_window_theme(theme));
    }

    /// Takes a place among the sizes, or the one next to the last.
    pub fn choose_text_size(&mut self, place: i32) {
        let Some(shown) = &mut self.shown else { return };
        let (size, _) = TEXT_SIZES[(place.max(0) as usize).min(TEXT_SIZES.len() - 1)];
        shown.text_size = size.into();
        self.render();
        self.run(move |store| store.set_window_text_size(size));
    }

    /// Windows has set the scale of the window.
    pub fn rescaled(&self) {
        self.app.upgrade().into_iter().for_each(|app| self.zoom.renew(&app));
    }

    // Filters

    pub fn show_area(&mut self, area: String) {
        self.area = area;
        self.render();
    }

    pub fn search(&mut self, query: String) {
        self.view.query = query;
        self.show();
    }

    // Areas

    pub fn add_area(&mut self, name: String) {
        let name = area_name(&name);
        if self.refuse_taken(&name) {
            return;
        }
        self.shown.iter_mut().for_each(|s| s.areas.push(name.clone()));
        self.render();
        self.in_project(move |store, project| store.add_area(project, &name));
    }

    pub fn rename_area(&mut self, old: String, new: String) {
        let new = area_name(&new);
        if new == old || self.refuse_taken(&new) {
            return;
        }
        let Some(shown) = &mut self.shown else { return };
        let areas = shown.areas.iter_mut();
        let areas = areas.chain(shown.cards.iter_mut().map(|c| &mut c.area));
        areas.chain(shown.digests.iter_mut().map(|d| &mut d.area)).chain([&mut self.area]).for_each(|area| {
            if *area == old {
                area.clone_from(&new);
            }
        });
        self.render();
        self.in_project(move |store, project| store.rename_area(project, &old, &new));
    }

    pub fn remove_area(&mut self, name: String) {
        let Screen::Project(project) = self.view.screen else { return };
        self.shown.iter_mut().for_each(|s| s.areas.retain(|a| *a != name));
        self.render();
        let area = name.clone();
        self.run(move |store| store.remove_area(project, &area));
        let area = name.clone();
        self.toast(ToastKind::AreaRemoved, name, Some(Arc::new(move |store| store.add_area(project, &area))));
    }

    fn refuse_taken(&mut self, name: &str) -> bool {
        let taken = self.shown.as_ref().is_some_and(|shown| area_names(shown).contains(name));
        if taken {
            self.toast(ToastKind::AreaExists, name.into(), None);
        }
        taken
    }

    // Tasks

    pub fn open_task(&mut self, id: i64) {
        self.view.task = Some(id).filter(|id| *id != 0);
        self.card(id).into_iter().for_each(|card| card.outside = false);
        self.show();
        self.render();
    }

    /// Adds an empty task to the shown area and opens it.
    pub fn add_task(&mut self) {
        if let Screen::Project(project) = self.view.screen {
            self.worker.add_draft(project, self.area.clone());
        }
    }

    /// Drops a task at a place among the other cards of a column that the window shows.
    pub fn drop_task(&mut self, id: i64, column: usize, slot: usize) {
        let status = Status::ALL[column];
        let mut others = self.visible(status);
        others.retain(|c| *c != id);
        let spot = match (others.get(slot), others.last()) {
            // Done is ordered by itself.
            _ if status == Status::Done => Spot::Natural,
            (Some(next), _) => Spot::Before(*next),
            // Behind the last visible card means before the first hidden one that follows it.
            (None, Some(last)) => {
                let all = self.column(status);
                let hidden = all.iter().skip_while(|c| *c != last).skip(1).find(|c| **c != id);
                hidden.map_or(Spot::End, |c| Spot::Before(*c))
            }
            (None, None) => Spot::Natural,
        };
        self.put(id, status, spot);
    }

    pub fn move_task(&mut self, id: i64, column: usize) {
        self.put(id, Status::ALL[column], Spot::Natural);
    }

    /// Moves a task the owner has decided about. From *To review* it goes on with the shown task below,
    /// or the topmost one after the last. Tells whether there was one.
    pub fn decide(&mut self, id: i64, column: usize) -> bool {
        let queue = self.visible(Status::Review);
        let in_review = self.card(id).is_some_and(|card| card.status == Status::Review);
        self.move_task(id, column);
        if !in_review {
            return false;
        }
        let below = queue.iter().skip_while(|c| **c != id).nth(1);
        let next = below.or_else(|| queue.iter().find(|c| **c != id)).copied();
        next.into_iter().for_each(|next| self.open_task(next));
        next.is_some()
    }

    fn put(&mut self, id: i64, status: Status, spot: Spot) {
        let from = self.card(id).map(|card| card.status);
        if let (Screen::Project(project), Some(from)) = (self.view.screen, from.filter(|from| *from != status)) {
            let followers = self.column(from).into_iter().skip_while(|c| *c != id).skip(1).collect();
            self.moves.push(Move { project, task: id, from, to: status, followers, toast: self.last_toast });
        }
        self.show_at(id, status, spot);
        self.run(move |store| store.place(id, status, spot));
    }

    /// Takes back what the owner did last: whatever a message offers to undo, or a card that was
    /// moved, which is then opened.
    pub fn undo(&mut self) {
        let Screen::Project(project) = self.view.screen else { return };
        self.moves.retain(|m| m.project == project);
        let moved = self.moves.last().map_or(0, |m| m.toast);
        // The button of a failed save repeats it instead.
        let undoes = |t: &&Toast| !t.jobs.is_empty() && t.row.kind != ToastKind::NotSaved;
        if let Some(toast) = self.toasts.iter().rfind(undoes).map(|t| t.row.id).filter(|id| *id > moved) {
            return self.toast_action(toast);
        }
        let Some(Move { task, from, to, followers, .. }) = self.moves.pop() else { return };
        let Some(card) = self.card(task) else { return };
        if card.status != to {
            let title = card.title.clone();
            return self.toast(ToastKind::MovedOn, title, None);
        }
        let column = self.column(from);
        let spot = followers.into_iter().find(|c| column.contains(c)).map_or(Spot::End, Spot::Before);
        self.show_at(task, from, spot);
        self.run(move |store| store.take_back(task, to, from, spot));
        self.open_task(task);
    }

    /// Shows a card where the storage is going to put it.
    fn show_at(&mut self, id: i64, status: Status, spot: Spot) {
        let Some(cards) = self.shown.as_mut().map(|s| &mut s.cards) else { return };
        let Some(from) = cards.iter().position(|c| c.id == id) else { return };
        let mut card = cards.remove(from);
        let column: Vec<i64> = cards.iter().filter(|c| c.status == status).map(|c| c.id).collect();
        let place = landing(&column, &card, status, spot);
        card.status = status;
        card.archived_at = card.archived_at.filter(|_| status == Status::Done);
        let next = column.get(place).and_then(|next| cards.iter().position(|c| c.id == *next));
        cards.insert(next.unwrap_or(cards.len()), card);
        self.render();
    }

    pub fn set_priority(&mut self, id: i64, place: usize) {
        let priority = Priority::ALL[place];
        self.card(id).into_iter().for_each(|c| c.priority = priority);
        self.render();
        self.edit(id, TaskEdit { priority: Some(priority), ..TaskEdit::default() });
    }

    pub fn set_unsure(&mut self, id: i64, unsure: bool) {
        self.card(id).into_iter().for_each(|c| c.unsure = unsure);
        self.render();
        self.edit(id, TaskEdit { unsure: Some(unsure), ..TaskEdit::default() });
    }

    pub fn set_remember(&mut self, id: i64, remember: bool) {
        self.card(id).into_iter().for_each(|c| c.remember = remember);
        self.render();
        self.edit(id, TaskEdit { remember: Some(remember), ..TaskEdit::default() });
    }

    /// Answers a question of the open task. The last answer sends the task back to work.
    pub fn answer(&mut self, question: i64, text: String) {
        let Some((task, _)) = self.shown.as_mut().and_then(|s| s.task.as_mut()) else { return };
        let Some(asked) = task.questions.iter_mut().find(|q| q.id == question) else { return };
        asked.answer = text.clone();
        let id = task.card.id;
        let open = task.questions.iter().filter(|q| q.answer.is_empty()).count() as i64;
        if let Some(card) = self.card(id) {
            let settled = card.asks() && open == 0 && card.status == Status::Review;
            card.open_questions = open;
            if settled {
                self.show_at(id, Status::Todo, Spot::Natural);
            }
        }
        self.render();
        self.run(move |store| store.answer(id, question, &text));
    }

    fn card(&mut self, id: i64) -> Option<&mut Card> {
        self.shown.as_mut()?.cards.iter_mut().find(|c| c.id == id)
    }

    pub fn edit_title(&mut self, id: i64, title: String) {
        self.edit(id, TaskEdit { title: Some(title), ..TaskEdit::default() });
    }

    pub fn edit_area(&mut self, id: i64, area: String) {
        self.card(id).into_iter().for_each(|c| c.area.clone_from(&area));
        self.render();
        self.edit(id, TaskEdit { area: Some(area), ..TaskEdit::default() });
    }

    pub fn edit_body(&mut self, id: i64, body: String) {
        self.edit(id, TaskEdit { body: Some(body), ..TaskEdit::default() });
    }

    fn edit(&mut self, id: i64, edit: TaskEdit) {
        self.run(move |store| store.edit_task(id, &edit));
    }

    pub fn delete_task(&mut self, id: i64) {
        let Some(cards) = self.shown.as_mut().map(|s| &mut s.cards) else { return };
        let Some(at) = cards.iter().position(|c| c.id == id) else { return };
        let title = cards.remove(at).title;
        self.run(move |store| store.set_task_deleted(id, true));
        self.toast(ToastKind::TaskDeleted, title, Some(Arc::new(move |store| store.set_task_deleted(id, false))));
        if self.view.task == Some(id) {
            self.open_task(0);
        } else {
            self.render();
        }
    }

    /// Orders a whole column once, also what a filter hides. Afterwards cards move by hand again.
    pub fn sort_column(&mut self, column: usize) {
        let Screen::Project(project) = self.view.screen else { return };
        let status = Status::ALL[column];
        let Some(shown) = &mut self.shown else { return };
        let of_column = |c: &&Card| c.status == status;
        let before: Vec<i64> = shown.cards.iter().filter(of_column).map(|c| c.id).collect();
        let after = sorted(shown.cards.iter().filter(of_column));
        if after == before {
            return;
        }
        // Other columns are drawn on their own, so only the order within this one counts.
        shown.cards.sort_by_key(|c| after.iter().position(|id| *id == c.id));
        self.render();
        self.run(move |store| store.arrange(project, status, &after));
        // Undoing two of them one after the other would end with the order in between.
        self.toasts.retain(|t| t.row.kind != ToastKind::ColumnSorted);
        let undo: Job = Arc::new(move |store| store.arrange(project, status, &before));
        self.toast(ToastKind::ColumnSorted, String::new(), Some(undo));
    }

    pub fn archive_task(&mut self, id: i64) {
        self.archive(&[id]);
    }

    /// Archives what the owner sees in *Done*. What a filter hides stays on the board.
    pub fn archive_done(&mut self) {
        self.archive(&self.visible(Status::Done));
    }

    fn archive(&mut self, ids: &[i64]) {
        let mut titles = Vec::new();
        for id in ids {
            let Some(card) = self.card(*id) else { continue };
            // The latest until the storage thread says when it was.
            card.archived_at = Some(i64::MAX);
            titles.push(card.title.clone());
        }
        let (kind, detail) = match titles.as_slice() {
            [] => return,
            [title] => (ToastKind::TaskArchived, title.clone()),
            all => (ToastKind::TasksArchived, all.len().to_string()),
        };
        let ids: Arc<[i64]> = ids.into();
        let undone = ids.clone();
        let open = self.view.task.is_some_and(|task| ids.contains(&task));
        self.run(move |store| store.set_archived(&ids, true));
        self.toast(kind, detail, Some(Arc::new(move |store| store.set_archived(&undone, false))));
        if open {
            self.open_task(0);
        } else {
            self.render();
        }
    }

    pub fn restore_task(&mut self, id: i64) {
        self.card(id).into_iter().for_each(|c| c.archived_at = None);
        self.render();
        self.run(move |store| store.set_archived(&[id], false));
    }

    pub fn copy_outcome(&mut self) {
        let task = self.shown.as_ref().and_then(|shown| shown.task.as_ref());
        if let (Some(app), Some((task, _))) = (self.app.upgrade(), task) {
            app.invoke_copy(task.summary.as_str().into());
            self.toast(ToastKind::OutcomeCopied, String::new(), None);
        }
    }

    // Notes

    /// `task` 0 stands for the whole project.
    pub fn add_note(&mut self, task: i64, text: String) {
        let task = Some(task).filter(|t| *t != 0);
        self.in_project(move |store, project| store.add_note(project, task, Author::Owner, &text));
    }

    /// The list a note is in, and its place there.
    fn note(&mut self, id: i64) -> Option<(&mut Vec<Note>, usize)> {
        let shown = self.shown.as_mut()?;
        let task = shown.task.as_mut().map(|(_, notes)| notes);
        let list = task.into_iter().chain([&mut shown.notes]).find(|notes| notes.iter().any(|n| n.id == id))?;
        let at = list.iter().position(|n| n.id == id)?;
        Some((list, at))
    }

    pub fn edit_note(&mut self, id: i64, text: String) {
        if let Some((notes, at)) = self.note(id) {
            notes[at].body.clone_from(&text);
        }
        self.render();
        self.run(move |store| store.edit_note(id, &text));
    }

    /// `slot` counts the notes of the list without the moved one.
    pub fn move_note(&mut self, id: i64, slot: usize) {
        let Some((notes, at)) = self.note(id) else { return };
        let note = notes.remove(at);
        let slot = slot.min(notes.len());
        let before = notes.get(slot).map(|n| n.id);
        notes.insert(slot, note);
        self.render();
        self.run(move |store| store.move_note(id, before));
    }

    pub fn delete_note(&mut self, id: i64) {
        let text = self.note(id).map(|(notes, at)| notes[at].body.clone()).unwrap_or_default();
        self.run(move |store| store.set_note_deleted(id, true));
        self.toast(ToastKind::NoteDeleted, text, Some(Arc::new(move |store| store.set_note_deleted(id, false))));
    }

    // Toasts

    /// Shows a message; the same one again raises its counter instead of repeating it.
    pub fn toast(&mut self, kind: ToastKind, detail: String, job: Option<Job>) {
        let same = self.toasts.iter().position(|t| t.row.kind == kind && t.row.detail == detail.as_str());
        let mut toast = match same {
            Some(at) => self.toasts.remove(at),
            None => Toast {
                row: ToastRow { kind, detail: detail.into(), ..ToastRow::default() },
                jobs: Vec::new(),
                project: None,
            },
        };
        self.last_toast += 1;
        toast.row.id = self.last_toast;
        toast.row.count += 1;
        toast.jobs.extend(job);
        self.toasts.push(toast);
        self.render_toasts();
    }

    /// What came from the files, together with what the owner has not dismissed yet.
    fn tell(&mut self, news: News) {
        let old =
            self.toasts.iter().position(|t| t.row.kind == ToastKind::FilesTaken).map(|at| self.toasts.remove(at).row);
        let old = old.unwrap_or_default();
        self.toast(ToastKind::FilesTaken, String::new(), None);
        if let Some(toast) = self.toasts.last_mut() {
            toast.row.review = old.review + news.review as i32;
            toast.row.added = old.added + news.added as i32;
            toast.row.changed = old.changed + news.changed as i32;
        }
        self.render_toasts();
    }

    pub fn toast_action(&mut self, id: i32) {
        let Some(at) = self.toasts.iter().position(|t| t.row.id == id) else { return };
        let toast = self.toasts.remove(at);
        toast.jobs.into_iter().for_each(|job| self.worker.run(job));
        if let Some(project) = toast.project {
            self.open_project(project);
        }
        self.render_toasts();
    }

    pub fn dismiss_toast(&mut self, id: i32) {
        self.toasts.retain(|t| t.row.id != id);
        self.render_toasts();
    }

    fn render_toasts(&self) {
        update(&self.rows.toasts, self.toasts.iter().map(|t| t.row.clone()).collect());
    }

    // Storage

    fn show(&mut self) {
        self.worker.show(self.view.clone());
    }

    fn run(&self, job: impl Fn(&mut Store) -> Result<()> + Send + Sync + 'static) {
        self.worker.run(Arc::new(job));
    }

    fn in_project(&self, job: impl Fn(&mut Store, i64) -> Result<()> + Send + Sync + 'static) {
        if let Screen::Project(project) = self.view.screen {
            self.run(move |store| job(store, project));
        }
    }

    // Drawing

    fn column(&self, status: Status) -> Vec<i64> {
        let cards = self.shown.iter().flat_map(|s| &s.cards);
        cards.filter(|c| c.status == status).map(|c| c.id).collect()
    }

    fn visible(&self, status: Status) -> Vec<i64> {
        let Some(shown) = &self.shown else { return Vec::new() };
        let cards = shown.cards.iter().filter(|c| c.status == status && self.passes(shown, c));
        cards.map(|c| c.id).collect()
    }

    fn passes(&self, shown: &Snapshot, card: &Card) -> bool {
        // A search cannot find a draft, but the owner has just added it.
        card.archived_at.is_none()
            && (self.area.is_empty() || card.area == self.area)
            && (card.title.is_empty() || shown.hits.as_ref().is_none_or(|hits| hits.contains(&card.id)))
    }

    fn render(&mut self) {
        let (Some(app), Some(shown)) = (self.app.upgrade(), &self.shown) else { return };
        let state = app.global::<State>();

        language::apply(&shown.language);
        let language = LANGUAGES.iter().position(|(code, _)| *code == shown.language);
        state.set_language(language.map_or(-1, |place| place as i32));
        let size = TEXT_SIZES.iter().position(|(name, _)| *name == shown.text_size).unwrap_or(NORMAL_SIZE);
        state.set_text_size(size as i32);
        self.zoom.set(&app, TEXT_SIZES[size].1);
        state.set_theme(THEMES.iter().position(|theme| *theme == shown.theme).unwrap_or(0) as i32);

        let hues = hues(shown);
        let hue = |area: &str| hues.get(area).copied().unwrap_or_default();
        let areas = areas(shown, hue);
        if !areas.iter().any(|a| a.name == self.area.as_str()) {
            self.area.clear();
        }
        state.set_area(self.area.as_str().into());
        update_areas(&self.rows.areas, areas);
        update(&self.rows.all_projects, shown.projects.iter().map(project_row).collect());
        let projects = || shown.projects.iter().filter(|p| !p.hidden).map(project_row);
        update(&self.rows.projects, projects().collect());
        update(&self.rows.recent_projects, projects().take(RECENT).collect());

        for (rows, status) in self.rows.columns.iter().zip(Status::ALL) {
            let cards = shown.cards.iter().filter(|c| c.status == status && self.passes(shown, c));
            let mut pushed = 0;
            let cards = cards.map(|c| {
                let fresh = self.fresh.contains(&c.id);
                let row = CardRow { fresh, pushed: if fresh { 0 } else { pushed }, ..card_row(c, hue(&c.area)) };
                pushed += i32::from(fresh);
                row
            });
            update(rows, cards.collect());
        }
        let mut archive: Vec<&Card> = shown.cards.iter().filter(|c| c.archived_at.is_some()).collect();
        archive.sort_by_key(|c| std::cmp::Reverse((c.archived_at, c.id)));
        update(&self.rows.archive, archive.into_iter().map(|c| card_row(c, hue(&c.area))).collect());
        let queue = shown.cards.iter().filter(|c| c.status == Status::Todo && self.passes(shown, c));
        let draft = queue.enumerate().find(|(_, c)| c.title.is_empty() && Some(c.id) == self.view.task);
        state.set_draft_row(draft.map_or(-1, |(row, _)| row as i32));

        let project = shown.project.as_ref();
        state.set_project_id(project.map_or(0, |p| p.id as i32));
        state.set_project_name(project.map_or("", |p| &p.name).into());
        state.set_project_shared(project.is_some_and(|p| p.shared));
        state.set_project_root(project.map_or("", |p| &p.root).into());
        state.set_overview(project.map_or("", |p| &p.overview).into());
        state.set_instructions(project.map_or("", |p| &p.instructions).into());
        self.render_order(&state, shown, hue);
        update_fields(&self.rows.project_notes, shown.notes.iter().map(note_row).collect());
        let digests = shown.digests.iter().map(|d| DigestRow {
            area: d.area.as_str().into(),
            hue: hue(&d.area),
            text: d.body.as_str().into(),
        });
        update(&self.rows.digests, digests.collect());

        // The card is known at once; the long texts arrive with the next snapshot.
        let card = shown.cards.iter().find(|c| Some(c.id) == self.view.task);
        let details = shown.task.as_ref().filter(|(task, _)| Some(task.card.id) == self.view.task);
        if let Some(card) = card {
            state.set_task_title(card.title.as_str().into());
            state.set_task_area(card.area.as_str().into());
            state.set_task_hue(hue(&card.area));
            state.set_task_priority(place_of(card.priority));
            state.set_task_unsure(card.unsure);
            state.set_task_remember(card.remember);
            state.set_task_asks(card.asks());
            state.set_task_worktree(checkout_name(&card.worktree, project.map_or("", |p| &p.root)).into());
            let agent = card.agent.as_ref().filter(|_| card.status == Status::Doing);
            state.set_task_agent(sign_of(card));
            state.set_task_agent_name(agent.map_or("", |agent| client_name(&agent.name)).into());
            state.set_task_agent_seen(agent.map_or("", |agent| &agent.seen).into());
            state.set_task_number(card.number as i32);
            state.set_task_archived(card.archived_at.is_some());
            state.set_task_column(Status::ALL.iter().position(|s| *s == card.status).unwrap_or(0) as i32);
        }
        if let Some((task, notes)) = details {
            state.set_task_body(task.body.as_str().into());
            state.set_task_summary(task.summary.as_str().into());
            state.set_task_files(task.files.as_str().into());
            update_fields(&self.rows.task_notes, notes.iter().map(note_row).collect());
            update_questions(&self.rows.task_questions, &task.questions);
        }
        state.set_task_loaded(details.is_some());
        state.set_task_id(card.map_or(0, |c| c.id as i32));
        state.set_loaded(true);
    }

    /// The dialog for delegating: what can be delegated, to whom, and who is at work.
    fn render_order(&self, state: &State, shown: &Snapshot, hue: impl Fn(&str) -> i32) {
        let picks = open_to_agents(shown).into_iter().map(|c| PickRow {
            id: c.id as i32,
            number: c.number as i32,
            title: c.title.as_str().into(),
            area: c.area.as_str().into(),
            hue: hue(&c.area),
            picked: self.order.tasks.contains(&c.id),
        });
        let picks: Vec<PickRow> = picks.collect();
        state.set_picked(picks.iter().filter(|row| row.picked).count() as i32);
        update(&self.rows.picks, picks);
        let stresses = shown.notes.iter().filter(|n| n.author == Author::Owner).map(|n| StressRow {
            id: n.id as i32,
            text: shive_core::first_line(&n.body).into(),
            picked: self.order.notes.contains(&n.id),
        });
        update(&self.rows.stresses, stresses.collect());

        let installed = self.order.installed;
        let programs = Program::ALL.iter().enumerate().map(|(place, program)| ProgramRow {
            name: program.name().into(),
            command: program.command().into(),
            missing: installed.is_some_and(|installed| !installed[place]),
        });
        update(&self.rows.programs, programs.collect());
        let program = self.program(shown);
        let offer = &shown.offers[program];
        let model = chosen_model(offer);
        update(&self.rows.models, offer.models.iter().map(|model| model.name.as_str().into()).collect());
        update(
            &self.rows.efforts,
            model.iter().flat_map(|m| &m.efforts).map(|e| Program::ALL[program].effort_name(e).into()).collect(),
        );
        state.set_program(program as i32);
        state.set_model(offer.models.iter().position(|m| Some(m) == model).map_or(-1, |place| place as i32));
        let effort = model.and_then(|model| model.efforts.iter().position(|effort| *effort == offer.effort));
        state.set_effort(effort.map_or(-1, |place| place as i32));
        state.set_asking(self.order.asking);
        state.set_starting(self.order.starting);

        let root = shown.project.as_ref().map_or("", |project| &project.root);
        let named = |ids: &[i64]| {
            let tasks = ids.iter().filter_map(|id| shown.cards.iter().find(|c| c.id == *id));
            tasks.map(|c| format!("#{} {}", c.number, c.title)).collect::<Vec<_>>().join(", ")
        };
        let run_row = |run: &Run| {
            // Where its latest task is, as the agent told.
            let at_work = |c: &&Card| run.tasks.contains(&c.id) && c.status == Status::Doing && !c.worktree.is_empty();
            let place = shown.cards.iter().rfind(at_work).map_or(root, |c| &c.worktree);
            let working = run.state == RunState::Working;
            RunRow {
                id: run.id as i32,
                name: agents::program_name(run).into(),
                model: run.model.as_str().into(),
                effort: agents::effort_name(run).into(),
                tasks: named(&run.tasks).into(),
                place: if working { checkout_name(place, root).into() } else { SharedString::new() },
                words: run.words.as_str().into(),
                state: match run.state {
                    RunState::Working => 0,
                    RunState::Finished => 1,
                    RunState::Failed => 2,
                    RunState::Stopped => 3,
                },
            }
        };
        // Conversations that the owner has begun elsewhere.
        let mine: HashSet<i64> = working(shown).flat_map(|run| run.tasks.iter().copied()).collect();
        let others = shown.cards.iter().filter(|c| sign_of(c) == 1 && !mine.contains(&c.id)).map(|c| RunRow {
            name: c.agent.as_ref().map_or("", |agent| client_name(&agent.name)).into(),
            tasks: named(&[c.id]).into(),
            place: checkout_name(&c.worktree, root).into(),
            ..RunRow::default()
        });
        let ended = shown.runs.iter().filter(|run| run.state != RunState::Working).map(run_row);
        let runs: Vec<RunRow> = working(shown).map(run_row).chain(others).chain(ended).collect();
        let reading = self.reading.and_then(|(id, _)| runs.iter().find(|row| i64::from(row.id) == id));
        state.set_reading(reading.cloned().unwrap_or_default());
        state.set_agents_at_work(runs.iter().filter(|row| row.state == 0).count() as i32);
        update(&self.rows.runs, runs);
    }
}

/// The tasks that can be delegated, in the order in which agents take them: those an agent has left
/// first, then the queue. What a working agent already got is not among them.
fn open_to_agents(shown: &Snapshot) -> Vec<&Card> {
    let taken: HashSet<i64> = working(shown).flat_map(|run| run.tasks.iter().copied()).collect();
    let free = |c: &&Card| !c.is_draft() && !c.asks() && !taken.contains(&c.id);
    let left = |c: &&Card| c.status == Status::Doing && c.agent.as_ref().is_some_and(|agent| !agent.here);
    let mut queue: Vec<&Card> = shown.cards.iter().filter(|c| c.status == Status::Todo).filter(free).collect();
    queue.sort_by_key(|c| std::cmp::Reverse(c.priority));
    shown.cards.iter().filter(left).filter(free).chain(queue).collect()
}

fn working(shown: &Snapshot) -> impl Iterator<Item = &Run> {
    shown.runs.iter().filter(|run| run.state == RunState::Working)
}

/// The model that the owner has chosen, or the preferred one while that is not offered.
fn chosen_model(offer: &Offer) -> Option<&agents::Model> {
    offer.models.iter().find(|model| model.id == offer.model).or(offer.models.first())
}

fn toggle(set: &mut HashSet<i64>, id: i64) {
    if !set.remove(&id) {
        set.insert(id);
    }
}

/// What is known about the agent of a card: 0 nothing, 1 it is there, 2 it has left.
fn sign_of(card: &Card) -> i32 {
    match &card.agent {
        Some(agent) if card.status == Status::Doing => 2 - i32::from(agent.here),
        _ => 0,
    }
}

/// The name of the program behind an MCP client.
fn client_name(client: &str) -> &str {
    match client {
        "claude-code" => Program::Claude.name(),
        "codex-mcp-client" => Program::Codex.name(),
        other => other,
    }
}

/// The message about a folder that did not become a project.
fn refusal(problem: FolderProblem) -> ToastKind {
    match problem {
        FolderProblem::Name => ToastKind::BadName,
        FolderProblem::Unreachable => ToastKind::BadPlace,
        FolderProblem::Taken => ToastKind::PlaceTaken,
        FolderProblem::System => ToastKind::NotAProject,
        FolderProblem::NotMade => ToastKind::FolderNotMade,
        FolderProblem::NotWritten => ToastKind::FilesNotWritten,
    }
}

/// A checkout as the owner knows it: inside the project folder relative to it, "." for that
/// folder itself, and the full path elsewhere.
fn checkout_name(checkout: &str, project: &str) -> String {
    let inside = checkout.get(..project.len()).filter(|start| start.eq_ignore_ascii_case(project));
    match inside.map(|_| &checkout[project.len()..]) {
        Some("") => ".".into(),
        Some(rest) if rest.starts_with('\\') => rest[1..].into(),
        _ => checkout.into(),
    }
}

fn model<T: Clone + 'static>(rows: &Rc<VecModel<T>>) -> ModelRc<T> {
    ModelRc::from(rows.clone())
}

fn update<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        return model.set_vec(rows);
    }
    for (i, row) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}

/// Keeps the rows that are there, so that the owner can go on typing in one of them.
fn update_fields<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    model.extend(rows[model.row_count()..].iter().cloned());
    update(model, rows);
}

/// Every area keeps its row while others come and go, so that the owner can go on typing its
/// name. Both lists are in alphabetical order.
fn update_areas(model: &VecModel<AreaRow>, rows: Vec<AreaRow>) {
    let name_at = |i| model.row_data(i).map(|row| row.name);
    for i in (0..model.row_count()).rev() {
        if !rows.iter().any(|row| Some(&row.name) == name_at(i).as_ref()) {
            model.remove(i);
        }
    }
    for (i, row) in rows.iter().enumerate() {
        if name_at(i).as_ref() != Some(&row.name) {
            model.insert(i, row.clone());
        }
    }
    update(model, rows);
}

/// Lists of options are compared by content, so that an update from outside does not replace
/// the field in which the owner is typing an answer.
fn update_questions(model: &VecModel<QuestionRow>, questions: &[Question]) {
    let rows = questions.iter().enumerate().map(|(i, question)| {
        let options: Vec<SharedString> = question.options.iter().map(SharedString::from).collect();
        let same = model.row_data(i).filter(|row| row.options.iter().eq(options.iter().cloned()));
        QuestionRow {
            id: question.id as i32,
            text: question.body.as_str().into(),
            options: same.map_or_else(|| ModelRc::new(VecModel::from(options)), |row| row.options),
            answer: question.answer.as_str().into(),
            chosen: question.options.iter().position(|o| *o == question.answer).map_or(-1, |place| place as i32),
        }
    });
    update(model, rows.collect());
}

fn place_of(priority: Priority) -> i32 {
    Priority::ALL.iter().position(|p| *p == priority).unwrap_or(0) as i32
}

fn project_row(project: &Project) -> ProjectRow {
    ProjectRow {
        id: project.id as i32,
        name: project.name.as_str().into(),
        root: project.root.as_str().into(),
        tasks: project.tasks as i32,
        shared: project.shared,
        initial: project.name.chars().take(1).flat_map(char::to_uppercase).collect::<String>().into(),
    }
}

/// Cards that are new since an older snapshot of the same project.
fn added(old: &Snapshot, new: &Snapshot) -> HashSet<i64> {
    if old.project.as_ref().map(|p| p.id) != new.project.as_ref().map(|p| p.id) {
        return HashSet::new();
    }
    let known: HashSet<i64> = old.cards.iter().map(|c| c.id).collect();
    new.cards.iter().map(|c| c.id).filter(|id| !known.contains(id)).collect()
}

fn card_row(card: &Card, hue: i32) -> CardRow {
    CardRow {
        id: card.id as i32,
        number: card.number as i32,
        title: card.title.as_str().into(),
        area: card.area.as_str().into(),
        hue,
        notes: card.notes as i32,
        worked_on: card.worked_on(),
        priority: place_of(card.priority),
        asks: card.asks(),
        outside: card.outside,
        agent: sign_of(card),
        ..CardRow::default()
    }
}

fn note_row(note: &Note) -> NoteRow {
    NoteRow { id: note.id as i32, text: note.body.as_str().into(), owner: note.author == Author::Owner }
}

/// All areas in alphabetical order, also while a change is not written yet.
fn area_names(shown: &Snapshot) -> BTreeSet<&str> {
    let used = shown.cards.iter().map(|c| &c.area).chain(shown.digests.iter().map(|d| &d.area));
    shown.areas.iter().chain(used).map(String::as_str).collect()
}

/// Areas with the number of tasks that are not accepted yet.
fn areas(shown: &Snapshot, hue: impl Fn(&str) -> i32) -> Vec<AreaRow> {
    let row = |name: &str| AreaRow {
        name: name.into(),
        hue: hue(name),
        open: shown.cards.iter().filter(|c| c.area == name && c.status != Status::Done).count() as i32,
        empty: !shown.cards.iter().any(|c| c.area == name) && !shown.digests.iter().any(|d| d.area == name),
    };
    area_names(shown).into_iter().map(row).collect()
}

/// Colours of all areas. A name keeps its own hue unless an alphabetically earlier area
/// already took it; colours only repeat when there are more areas than hues.
fn hues(shown: &Snapshot) -> HashMap<String, i32> {
    const HUES: u32 = 12;
    let mut taken = [false; HUES as usize];
    let mut hues = HashMap::new();
    for name in area_names(shown) {
        let hash = name.bytes().fold(2166136261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619));
        let own = (hash >> 8) % HUES;
        // Steps of five visit all twelve hues and keep neighbours far apart.
        let free = (0..HUES).map(|step| (own + step * 5) % HUES).find(|h| !taken[*h as usize]).unwrap_or(own);
        taken[free as usize] = true;
        hues.insert(name.to_owned(), (free * 30 + 15) as i32);
    }
    hues
}
