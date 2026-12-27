//! The tools agents call. Descriptions are sent to every client on every session, so they
//! stay short and say only what the schema does not.

use crate::text;
use serde_json::{Value, json};
use shive_core::board_path;
use shive_core::{Author, Card, Error, NewQuestion, NewTask, Priority, Project, Result, Spot, Store, TaskEdit};
use std::path::Path;

/// The overview is part of every session, so agents have to keep it short.
const OVERVIEW: usize = 2000;

pub fn definitions() -> Value {
    let project = json!({ "type": "string", "description": "Name or folder. Default: here." });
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
            "Call first. Everything needed to start working: overview, owner notes, tasks, areas. With `area`: its \
             full digest.",
            &[],
            json!({ "area": string, "project": project }),
        ),
        tool("get_task", true, "One task in full.", &["id"], json!({ "id": id })),
        tool(
            "search",
            true,
            "Find tasks, open or finished, containing all the words.",
            &["query"],
            json!({ "query": string, "project": project }),
        ),
        tool(
            "add_tasks",
            false,
            "Append tasks to the plan in working order. Each must be finishable and checkable on its own.",
            &["tasks"],
            json!({
                "tasks": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": string,
                            "body": { "type": "string", "description": "Why, what, where in the project, how to tell it is done." },
                            "area": { "type": "string", "description": "One short word, e.g. ui. Reuse areas from brief." },
                            "priority": { "type": "string", "enum": priority["enum"], "description": "Only if the owner says so." },
                            "unsure": { "type": "boolean", "description": "Propose before building." },
                            "remember": { "type": "boolean", "description": "Later agents will need the outcome." },
                        },
                        "required": ["title", "body", "area"],
                    },
                },
                "project": project,
            }),
        ),
        tool(
            "start_task",
            false,
            "Claim a task and read it in full. Fails if another agent has it.",
            &["id"],
            json!({ "id": id, "worktree": { "type": "string", "description": "Full path of your checkout." } }),
        ),
        tool(
            "finish_task",
            false,
            "Hand a task to the owner for review, or correct the summary of one in review.",
            &["id", "summary"],
            json!({
                "id": id,
                "summary": {
                    "type": "string",
                    "description": "For an agent that will not see the diff. First line: the result in one sentence. Then decisions and pitfalls.",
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
                "id": id,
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
                "id": id, "title": string, "body": string, "area": string, "priority": priority,
                "worktree": string, "before": id, "release": flag,
            }),
        ),
        tool(
            "add_note",
            false,
            "Leave a finding for the owner on a task, or on the whole project without `task`.",
            &["text"],
            json!({ "text": string, "task": id, "project": project }),
        ),
        tool(
            "write_digest",
            false,
            "Replace the digest of an area with one that also contains the outcomes in `covers`; those tasks then \
             leave brief. Current state, not history. First line: one sentence. Without `area`: the overview of \
             the app.",
            &["text"],
            json!({
                "text": string, "area": string,
                "covers": { "type": "array", "items": id },
                "project": project,
            }),
        ),
    ])
}

/// Opens the board on the first call, so an idle server holds nothing but its code.
#[derive(Default)]
pub struct Tools {
    store: Option<Store>,
}

impl Tools {
    /// `None` when there is no such tool.
    pub fn call(&mut self, name: &str, args: &Value) -> Option<Result<String>> {
        let run = match name {
            "brief" => brief,
            "get_task" => get_task,
            "search" => search,
            "add_tasks" => add_tasks,
            "start_task" => start_task,
            "finish_task" => finish_task,
            "ask_owner" => ask_owner,
            "update_task" => update_task,
            "add_note" => add_note,
            "write_digest" => write_digest,
            _ => return None,
        };
        Some(self.store().and_then(|store| {
            sync(store, args);
            let answer = run(store, args);
            sync(store, args);
            answer
        }))
    }

    fn store(&mut self) -> Result<&mut Store> {
        if self.store.is_none() {
            self.store = Some(Store::open(&board_path())?);
        }
        Ok(self.store.as_mut().expect("opened above"))
    }
}

/// Makes the project of a call and its folder the same. The board works without the folder too, so
/// a failure must not stop the agent; the window tells the owner about it.
fn sync(store: &mut Store, args: &Value) {
    let here = find_project(store, args).ok().flatten().map(|project| project.id);
    let task = args["id"].as_i64().or(args["task"].as_i64());
    here.into_iter().for_each(|project| drop(store.sync(project)));
    let other = task.and_then(|task| store.task(task).ok()).map(|task| task.project_id);
    other.filter(|other| Some(*other) != here).into_iter().for_each(|project| drop(store.sync(project)));
}

fn brief(store: &mut Store, args: &Value) -> Result<String> {
    let Some(project) = find_project(store, args)? else {
        return Ok("This project has no board yet. add_tasks creates it.".into());
    };
    let area = optional(args, "area").filter(|a| !a.trim().is_empty());
    let cards = ready(store.cards(project.id, area)?);
    let notes = store.notes(project.id, None)?;
    let digests = store.digests(project.id)?;
    Ok(match area {
        Some(area) => text::area_brief(&project, area, &notes, &cards, &digests),
        None => text::brief(&project, &notes, &cards, &store.areas(project.id)?, &digests),
    })
}

/// Leaves out what the owner has not handed over.
fn ready(mut cards: Vec<Card>) -> Vec<Card> {
    cards.retain(|c| !c.with_owner());
    cards
}

fn get_task(store: &mut Store, args: &Value) -> Result<String> {
    let task = store.task(id(args, "id")?)?;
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
            body: optional(item, "body").unwrap_or_default().into(),
            area: optional(item, "area").unwrap_or_default().into(),
            priority: priority(item)?.unwrap_or_default(),
            unsure: flag(item, "unsure"),
            remember: flag(item, "remember"),
        });
    }
    let project = open_project(store, args)?;
    let ids = store.add_tasks(project.id, &tasks)?;
    let ids: Vec<String> = ids.iter().map(|id| format!("#{id}")).collect();
    Ok(format!("Added {} to {}.", ids.join(", "), project.name))
}

fn start_task(store: &mut Store, args: &Value) -> Result<String> {
    let here = std::env::current_dir().unwrap_or_default();
    let task = store.start(id(args, "id")?, optional(args, "worktree").map(Path::new), &here)?;
    let notes = store.notes(task.project_id, Some(task.card.id))?;
    // Agents are often sent straight to a task, so the standing rules come along.
    let standing = store.notes(task.project_id, None)?;
    Ok(text::task(&task, &notes) + &text::owner_notes(&standing) + &text::approach(&task))
}

fn finish_task(store: &mut Store, args: &Value) -> Result<String> {
    let id = id(args, "id")?;
    let files: Vec<&str> = args["files"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let card = store.finish(id, required(args, "summary")?, &files.join("\n"), flag(args, "routine"))?;
    Ok(text::finished_task(&card))
}

fn ask_owner(store: &mut Store, args: &Value) -> Result<String> {
    let id = id(args, "id")?;
    let mut questions = Vec::new();
    for item in args["questions"].as_array().into_iter().flatten() {
        let options = item["options"].as_array().into_iter().flatten().filter_map(Value::as_str);
        questions
            .push(NewQuestion { body: required(item, "question")?.into(), options: options.map(Into::into).collect() });
    }
    store.ask(id, required(args, "proposal")?, &questions)?;
    Ok(format!("#{id} is waiting for the owner's answer. Do not work on it until then."))
}

fn update_task(store: &mut Store, args: &Value) -> Result<String> {
    use shive_core::Status::{Doing, Todo};
    let id = id(args, "id")?;
    let status = store.task(id)?.card.status;
    let release = flag(args, "release");
    let before = args["before"].as_i64();
    if release && status != Doing {
        return Err(Error::Rule(format!("#{id} is not in progress.")));
    }
    if before.is_some() && !release && status != Todo {
        return Err(Error::Rule(format!("#{id} is not in the queue, so it cannot be reordered.")));
    }
    let edit = TaskEdit {
        title: optional(args, "title").map(Into::into),
        body: optional(args, "body").map(Into::into),
        area: optional(args, "area").map(Into::into),
        priority: priority(args)?,
        worktree: optional(args, "worktree").map(Into::into),
        ..TaskEdit::default()
    };
    store.edit_task(id, &edit)?;
    if release || before.is_some() {
        store.place(id, Todo, before.map_or(Spot::Natural, Spot::Before))?;
    }
    Ok(format!("#{id} updated."))
}

fn add_note(store: &mut Store, args: &Value) -> Result<String> {
    let text = required(args, "text")?;
    let (project, task) = match args["task"].as_i64() {
        Some(id) => (store.task(id)?.project_id, Some(id)),
        None => (open_project(store, args)?.id, None),
    };
    store.add_note(project, task, Author::Agent, text)?;
    Ok("Noted.".into())
}

fn write_digest(store: &mut Store, args: &Value) -> Result<String> {
    let text = required(args, "text")?;
    let covers: Vec<i64> = args["covers"].as_array().into_iter().flatten().filter_map(Value::as_i64).collect();
    let project = open_project(store, args)?;
    match optional(args, "area").filter(|a| !a.trim().is_empty()) {
        Some(area) => store.write_digest(project.id, area, text, &covers)?,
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

fn id(args: &Value, key: &str) -> Result<i64> {
    args[key].as_i64().ok_or_else(|| invalid(key, "a task number"))
}

fn invalid(key: &str, expected: &str) -> Error {
    Error::Rule(format!("`{key}` must be {expected}."))
}
