//! The tools agents call. Descriptions are sent to every client on every session, so they
//! stay short and say only what the schema does not.

use crate::text;
use serde_json::{Value, json};
use shive_core::board_path;
use shive_core::{
    Author, Card, Error, NewQuestion, NewTask, Priority, Process, Project, Result, Spot, Store, TaskEdit,
};
use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

/// The overview is part of every session, so agents have to keep it short.
const OVERVIEW: usize = 2000;

/// The owner reads every description, so agents have to keep them short.
const BODY: usize = 1000;

pub fn definitions() -> Value {
    let id = json!({ "type": "integer" });
    let string = json!({ "type": "string" });
    let flag = json!({ "type": "boolean" });
    let priority = json!({ "type": "string", "enum": Priority::ALL.map(Priority::as_str) });
    let tool = |name: &str, read_only: bool, description: &str, required: &[&str], properties: Value| {
        // Only what differs from the defaults of the protocol.
        let hint = if read_only { "readOnlyHint" } else { "destructiveHint" };
        json!({
            "name": name,
            "description": description,
            "inputSchema": { "type": "object", "properties": properties, "required": required },
            "annotations": { hint: read_only },
        })
    };
    json!([
        tool(
            "brief",
            true,
            "The project at a glance: overview, owner notes, tasks, areas. With `area`: its full digest.",
            &[],
            json!({ "area": string, "project": { "type": "string", "description": "Name or folder. Default: here." } }),
        ),
        tool("get_task", true, "One task in full.", &["id"], json!({ "id": id, "project": string })),
        tool(
            "search",
            true,
            "Find tasks that contain all the words, open ones first.",
            &["query"],
            json!({ "query": string, "project": string }),
        ),
        tool(
            "add_tasks",
            false,
            "Append tasks in working order. Each must be finishable and checkable on its own.",
            &["tasks"],
            json!({
                "tasks": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": string,
                            "body": { "type": "string", "description": "Why, what, where, how to tell it is done." },
                            "area": { "type": "string", "description": "One short word, e.g. ui. Reuse known areas." },
                            "priority": { "type": "string", "enum": priority["enum"], "description": "Only if the owner says so." },
                            "unsure": { "type": "boolean", "description": "Propose before building." },
                            "remember": { "type": "boolean", "description": "Later agents will need the outcome." },
                        },
                        "required": ["title", "body", "area"],
                    },
                },
                "project": string,
            }),
        ),
        tool(
            "start_task",
            false,
            "Claim a task and read it in full.",
            &["id"],
            json!({
                "id": id, "project": string,
                "worktree": { "type": "string", "description": "Full path of your checkout." },
            }),
        ),
        tool(
            "finish_task",
            false,
            "Hand a task to the owner for review, or correct the summary of one in review.",
            &["id", "summary"],
            json!({
                "id": id, "project": string,
                "summary": {
                    "type": "string",
                    "description": "The result, then decisions and pitfalls, for an agent that will not see the diff.",
                },
                "files": {
                    "type": "array",
                    "items": string,
                    "description": "Key places only, each as `path - what is there`.",
                },
                "routine": { "type": "boolean", "description": "A fix or chore later agents need not know about." },
            }),
        ),
        tool(
            "ask_owner",
            false,
            "Hand a task to the owner for a decision and stop working on it. start_task shows the answers.",
            &["id", "proposal", "questions"],
            json!({
                "id": id, "project": string,
                "proposal": { "type": "string", "description": "What you suggest and why." },
                "questions": {
                    "type": "array",
                    "maxItems": 4,
                    "items": {
                        "type": "object",
                        "properties": {
                            "question": string,
                            "options": {
                                "type": "array",
                                "items": string,
                                "description": "2 to 4, the recommended one first. The owner can also answer freely.",
                            },
                        },
                        "required": ["question", "options"],
                    },
                },
            }),
        ),
        tool(
            "update_task",
            false,
            "Correct a task, put it on the board `before` another queued task or `release` one you cannot finish.",
            &["id"],
            json!({
                "id": id, "project": string, "title": string, "body": string, "area": string, "priority": priority,
                "worktree": string, "before": id, "release": flag,
            }),
        ),
        tool(
            "add_note",
            false,
            "Leave a finding for the owner on a task, or on the whole project without `task`.",
            &["text"],
            json!({ "text": string, "task": id, "project": string }),
        ),
        tool(
            "write_digest",
            false,
            "Replace the digest of an area with one that also contains the outcomes in `covers`; those tasks then \
             leave brief. Current state, not history. Without `area`: the overview.",
            &["text"],
            json!({
                "text": string, "area": string,
                "covers": { "type": "array", "items": id },
                "project": string,
            }),
        ),
    ])
}

/// Opens the board on the first call, so an idle server holds nothing but its code.
#[derive(Default)]
pub struct Tools {
    store: Option<Store>,
    /// What the client calls itself, empty while it has not said so.
    client: String,
    told: Told,
}

/// What this conversation has been told and need not hear again. Texts that have changed since count as new.
#[derive(Default)]
struct Told(HashSet<u64>);

impl Told {
    /// Notes that a text of a project is being told. True when it was not before.
    fn first(&mut self, project: i64, text: &str) -> bool {
        let mut hasher = DefaultHasher::new();
        (project, text).hash(&mut hasher);
        self.0.insert(hasher.finish())
    }
}

impl Tools {
    /// The client has introduced itself.
    pub fn meet(&mut self, client: &str) {
        self.client = client.into();
    }

    /// `None` when there is no such tool.
    pub fn call(&mut self, name: &str, args: &Value) -> Option<Result<String>> {
        let store = match &mut self.store {
            Some(store) => store,
            none => match Store::open(&board_path()) {
                Ok(store) => none.insert(store),
                Err(e) => return Some(Err(e)),
            },
        };
        let told = &mut self.told;
        sync(store, args);
        let answer = match name {
            "brief" => brief(store, args, told),
            "get_task" => get_task(store, args),
            "search" => search(store, args),
            "add_tasks" => add_tasks(store, args),
            "start_task" => start_task(store, args, told),
            "finish_task" => finish_task(store, args),
            "ask_owner" => ask_owner(store, args),
            "update_task" => update_task(store, args),
            "add_note" => add_note(store, args),
            "write_digest" => write_digest(store, args, told),
            _ => return None,
        };
        sync(store, args);
        if answer.is_ok() {
            sign(store, name, args, &self.client);
        }
        Some(answer)
    }
}

/// Makes the project of a call and its folder the same. The board works without the folder too, so
/// a failure must not stop the agent; the window tells the owner about it.
fn sync(store: &mut Store, args: &Value) {
    let project = find_project(store, args).ok().flatten();
    project.into_iter().for_each(|project| drop(store.sync(project.id)));
}

/// Leaves a sign of the agent on the tasks it works on. Who starts a task or names the worktree for it
/// is the one who does. Others read and correct it too. Nothing depends on it, so a failure is not one
/// of the call.
fn sign(store: &mut Store, tool: &str, args: &Value, client: &str) {
    let Some(process) = Process::current() else { return };
    let takes = tool == "start_task" || tool == "update_task" && args["worktree"].is_string();
    if takes && let Ok((_, id)) = task(store, args, "id") {
        // Set by the window for the conversations that it starts.
        if let Some(run) = std::env::var("SHIVE_RUN").ok().and_then(|run| run.parse().ok()) {
            let _ = store.join_run(run, id);
        }
        let _ = store.set_agent(id, client, process);
    }
    let _ = store.agent_called(process);
}

/// Always complete, because the agent may have lost what it was told.
fn brief(store: &mut Store, args: &Value, told: &mut Told) -> Result<String> {
    let Some(project) = find_project(store, args)? else {
        return Ok("This project has no board yet. add_tasks creates it.".into());
    };
    let area = optional(args, "area").filter(|a| !a.trim().is_empty());
    let cards = ready(store.cards(project.id, area)?);
    let notes = store.notes(project.id, None)?;
    let digests = store.digests(project.id)?;
    for note in &notes {
        told.first(project.id, &note.body);
    }
    if let Some(digest) = area.and_then(|area| text::digest_of(&digests, area)) {
        told.first(project.id, &digest.body);
    }
    Ok(match area {
        Some(area) => text::area_brief(&project, area, &notes, &cards, &digests),
        None => text::brief(&project, &notes, &cards, &store.areas(project.id)?, &digests),
    })
}

/// Leaves out what the owner has only begun.
fn ready(mut cards: Vec<Card>) -> Vec<Card> {
    cards.retain(|c| !c.is_draft());
    cards
}

fn get_task(store: &mut Store, args: &Value) -> Result<String> {
    let (_, id) = task(store, args, "id")?;
    let task = store.task(id)?;
    Ok(text::task(&task, &store.notes(task.project_id, Some(task.card.id))?))
}

fn search(store: &mut Store, args: &Value) -> Result<String> {
    let query = required(args, "query")?;
    Ok(match find_project(store, args)? {
        Some(project) => text::hits(&ready(store.search(project.id, query)?)),
        None => text::hits(&[]),
    })
}

fn add_tasks(store: &mut Store, args: &Value) -> Result<String> {
    let items =
        args["tasks"].as_array().filter(|t| !t.is_empty()).ok_or_else(|| invalid("tasks", "a list of tasks"))?;
    let mut tasks = Vec::with_capacity(items.len());
    for item in items {
        tasks.push(NewTask {
            title: required(item, "title")?.into(),
            body: short(optional(item, "body").unwrap_or_default(), 0)?.into(),
            area: optional(item, "area").unwrap_or_default().into(),
            priority: priority(item)?.unwrap_or_default(),
            unsure: flag(item, "unsure"),
            remember: flag(item, "remember"),
        });
    }
    let project = open_project(store, args)?;
    let known = store.areas(project.id)?;
    let numbers = store.add_tasks(project.id, &tasks)?;
    let numbers: Vec<String> = numbers.iter().map(|number| format!("#{number}")).collect();
    let added = format!("Added {} to {}.", numbers.join(", "), project.name);
    Ok(added + &text::new_areas(&known, &store.areas(project.id)?))
}

/// Agents are often sent straight to a task, so the context comes along, but only what is new to them.
fn start_task(store: &mut Store, args: &Value, told: &mut Told) -> Result<String> {
    let here = std::env::current_dir().unwrap_or_default();
    let (_, id) = task(store, args, "id")?;
    let task = store.start(id, optional(args, "worktree").map(Path::new), &here)?;
    let notes = store.notes(task.project_id, Some(task.card.id))?;
    let mut standing = store.notes(task.project_id, None)?;
    standing.retain(|note| told.first(task.project_id, &note.body));
    let digests = store.digests(task.project_id)?;
    let digest = text::digest_of(&digests, &task.card.area).filter(|d| told.first(task.project_id, &d.body));
    let approach = text::approach(&task, |rule| told.first(task.project_id, rule));
    Ok(text::task(&task, &notes)
        + &text::owner_notes(&standing)
        + &digest.map(text::area_gist).unwrap_or_default()
        + &approach)
}

fn finish_task(store: &mut Store, args: &Value) -> Result<String> {
    let (_, id) = task(store, args, "id")?;
    let files: Vec<&str> = args["files"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let card = store.finish(id, required(args, "summary")?, &files.join("\n"), flag(args, "routine"))?;
    Ok(text::finished_task(&card))
}

fn ask_owner(store: &mut Store, args: &Value) -> Result<String> {
    let (number, id) = task(store, args, "id")?;
    let mut questions = Vec::new();
    for item in args["questions"].as_array().into_iter().flatten() {
        let options = item["options"].as_array().into_iter().flatten().filter_map(Value::as_str);
        questions
            .push(NewQuestion { body: required(item, "question")?.into(), options: options.map(Into::into).collect() });
    }
    store.ask(id, required(args, "proposal")?, &questions)?;
    Ok(format!("#{number} is waiting for the owner's answer. Do not work on it until then."))
}

fn update_task(store: &mut Store, args: &Value) -> Result<String> {
    use shive_core::Status::{Doing, Todo};
    let (number, id) = task(store, args, "id")?;
    let old = store.task(id)?;
    let status = old.card.status;
    let release = flag(args, "release");
    // One that is not there means the natural place, like one that is not in the queue.
    let before = args["before"].as_i64().map(|before| store.numbered(old.project_id, before).unwrap_or_default());
    if release && status != Doing {
        return Err(Error::Rule(format!("#{number} is not in progress.")));
    }
    if before.is_some() && !release && status != Todo {
        return Err(Error::Rule(format!("#{number} is not in the queue, so it cannot be reordered.")));
    }
    let edit = TaskEdit {
        title: optional(args, "title").map(Into::into),
        // What the owner wrote may be longer, and correcting it must not force cuts.
        body: optional(args, "body").map(|b| short(b, old.body.chars().count())).transpose()?.map(Into::into),
        area: optional(args, "area").map(Into::into),
        priority: priority(args)?,
        worktree: optional(args, "worktree").map(Into::into),
        ..TaskEdit::default()
    };
    store.edit_task(id, &edit)?;
    if release || before.is_some() {
        store.place(id, Todo, before.map_or(Spot::Natural, Spot::Before))?;
    }
    Ok(format!("#{number} updated."))
}

fn add_note(store: &mut Store, args: &Value) -> Result<String> {
    let text = required(args, "text")?;
    let task = args["task"].is_i64().then(|| task(store, args, "task")).transpose()?.map(|(_, id)| id);
    let project = open_project(store, args)?.id;
    store.add_note(project, task, Author::Agent, text)?;
    Ok("Noted.".into())
}

fn write_digest(store: &mut Store, args: &Value, told: &mut Told) -> Result<String> {
    let text = required(args, "text")?;
    let covers: Vec<i64> = args["covers"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
    let project = open_project(store, args)?;
    match optional(args, "area").filter(|a| !a.trim().is_empty()) {
        Some(area) => {
            store.write_digest(project.id, area, text, &covers)?;
            if let Some(digest) = text::digest_of(&store.digests(project.id)?, area) {
                told.first(project.id, &digest.body);
            }
        }
        None if text.trim().chars().count() > OVERVIEW => {
            return Err(Error::Rule(format!(
                "Every agent reads the overview in every session, so it may have {OVERVIEW} characters. Keep what the \
                 app is for, what works and where things are; move details into the digests of areas."
            )));
        }
        None if covers.is_empty() => store.set_overview(project.id, text)?,
        None => return Err(Error::Rule("`covers` needs the `area` those tasks belong to.".into())),
    }
    Ok("Saved.".into())
}

// Arguments

fn find_project(store: &mut Store, args: &Value) -> Result<Option<Project>> {
    match optional(args, "project") {
        Some(name) => named_project(store, name).map(Some),
        None => store.find_project(&current_dir()?),
    }
}

/// The addressed project; the current folder joins the board on its first write.
fn open_project(store: &mut Store, args: &Value) -> Result<Project> {
    match optional(args, "project") {
        Some(name) if Path::new(name).is_dir() && Path::new(name).is_absolute() => store.open_project(Path::new(name)),
        Some(name) => named_project(store, name),
        None => store.open_project(&current_dir()?).map_err(|e| match e {
            Error::Folder(..) => Error::Rule(format!("{e} Pass `project` with a name or an absolute folder path.")),
            other => other,
        }),
    }
}

fn named_project(store: &mut Store, name: &str) -> Result<Project> {
    if Path::new(name).is_absolute()
        && let Some(project) = store.find_project(Path::new(name))?
    {
        return Ok(project);
    }
    let all = store.projects()?;
    let mut matching = all.iter().filter(|p| p.name.to_lowercase() == name.to_lowercase());
    match (matching.next(), matching.next()) {
        (Some(project), None) => Ok(project.clone()),
        (found, _) => {
            let known: Vec<String> = all.iter().map(|p| format!("{} ({})", p.name, p.root)).collect();
            let problem = if found.is_some() { "Several projects are" } else { "No project is" };
            Err(Error::Rule(format!("{problem} named \"{name}\". Pass a folder path. Known: {}", known.join(", "))))
        }
    }
}

fn current_dir() -> Result<std::path::PathBuf> {
    std::env::current_dir().map_err(|e| Error::Storage(e.to_string()))
}

fn optional<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key].as_str()
}

fn flag(args: &Value, key: &str) -> bool {
    args[key].as_bool().unwrap_or(false)
}

fn priority(args: &Value) -> Result<Option<Priority>> {
    let Some(name) = optional(args, "priority") else { return Ok(None) };
    let known = Priority::ALL.into_iter().find(|p| p.as_str() == name);
    known.map(Some).ok_or_else(|| invalid("priority", "urgent, normal or whenever"))
}

fn required<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    optional(args, key).ok_or_else(|| invalid(key, "text"))
}

/// The number of a task in the addressed project, and what identifies it on the board.
fn task(store: &mut Store, args: &Value, key: &str) -> Result<(i64, i64)> {
    let number = args[key].as_i64().ok_or_else(|| invalid(key, "a task number"))?;
    let project = find_project(store, args)?.ok_or_else(|| {
        Error::Rule(format!(
            "There is no task #{number} here, because this folder is not on the board. Every project has its own \
             numbers: pass `project` with a name or an absolute folder path."
        ))
    })?;
    Ok((number, store.numbered(project.id, number)?))
}

/// A description that is short enough to be read, or no longer than it was `before`.
fn short(body: &str, before: usize) -> Result<&str> {
    let length = body.trim().chars().count();
    if length <= BODY.max(before) {
        return Ok(body);
    }
    Err(Error::Rule(format!(
        "The owner reads every description, so it may have {BODY} characters, and this one has {length}. Keep why, \
         what, where and how to tell it is done, in short sentences. Nothing was saved."
    )))
}

fn invalid(key: &str, expected: &str) -> Error {
    Error::Rule(format!("`{key}` must be {expected}."))
}
