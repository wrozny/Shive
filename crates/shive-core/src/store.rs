use crate::folder::{Seen, brings_tasks};
use crate::place::{checkout_root, is_linked, is_workspace, new_root, project_root};
use crate::{
    Agent, Author, Card, DEFAULT_AREA, Digest, Error, FolderProblem, NewQuestion, NewTask, News, Note, Priority,
    Process, Project, Question,
};
use crate::{Result, Spot, Status, Task, TaskEdit, first_line, landing, schema};
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant},
};

/// Columns read by [`card`], in order. The beginning of a summary is enough to find its first line.
const CARD: &str = "t.id, t.title, t.area, t.status, substr(t.summary, 1, 600), \
    (SELECT count(*) FROM note n WHERE n.task_id = t.id AND n.deleted_at IS NULL), t.digested, \
    t.priority, t.unsure, t.remember, (SELECT count(*) FROM question q WHERE q.task_id = t.id), \
    (SELECT count(*) FROM question q WHERE q.task_id = t.id AND q.answer = ''), \
    t.archived_at, t.outside > 0, t.number, t.created_at, t.worktree, t.agent, t.agent_process, t.agent_began, \
    strftime(iif(date(t.agent_seen, 'unixepoch', 'localtime') = date('now', 'localtime'), '%H:%M', '%Y-%m-%d %H:%M'), \
    t.agent_seen, 'unixepoch', 'localtime')";

/// How long to wait for other processes that write.
const PATIENCE: Duration = Duration::from_secs(5);

/// How long an accepted task stays on the board, in seconds.
const ON_BOARD: i64 = 24 * 60 * 60;

/// The order of the cards in a column.
const ORDER: &str = "t.position, t.id";

fn card(r: &Row) -> rusqlite::Result<Card> {
    let status = Status::parse(&r.get::<_, String>(3)?);
    // Asking Windows costs a little, and only work in progress has somebody who does it.
    let process = r.get::<_, Option<u32>>(18)?.zip(r.get(19)?).filter(|_| status == Status::Doing);
    let agent = process.map(|(id, began)| {
        let process = Process { id, began };
        Ok::<_, rusqlite::Error>(Agent { name: r.get(17)?, process, here: process.runs(), seen: r.get(20)? })
    });
    Ok(Card {
        id: r.get(0)?,
        title: r.get(1)?,
        area: r.get(2)?,
        status,
        gist: first_line(r.get_ref(4)?.as_str()?),
        notes: r.get(5)?,
        digested: r.get(6)?,
        priority: Priority::from_number(r.get(7)?),
        unsure: r.get(8)?,
        remember: r.get(9)?,
        questions: r.get(10)?,
        open_questions: r.get(11)?,
        archived_at: r.get(12)?,
        outside: r.get(13)?,
        number: r.get(14)?,
        created_at: r.get(15)?,
        worktree: r.get(16)?,
        agent: agent.transpose()?,
    })
}

const PROJECT: &str = "p.id, p.name, p.root, p.overview, p.hidden, \
    (SELECT count(*) FROM task t WHERE t.project_id = p.id AND t.deleted_at IS NULL), ifnull(p.shared, 0), p.instructions";

fn project(r: &Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        name: r.get(1)?,
        root: r.get(2)?,
        overview: r.get(3)?,
        hidden: r.get(4)?,
        tasks: r.get(5)?,
        shared: r.get(6)?,
        instructions: r.get(7)?,
    })
}

fn rule<T>(text: impl Into<String>) -> Result<T> {
    Err(Error::Rule(text.into()))
}

/// The form in which an area is stored, so that every spelling of a name means the same one.
pub fn area_name(area: &str) -> String {
    let area = one_line(area).to_lowercase();
    if area.is_empty() { DEFAULT_AREA.to_owned() } else { area }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_title(title: &str) -> Result<String> {
    let title = one_line(title);
    if title.is_empty() { rule("A task needs a title.") } else { Ok(title) }
}

/// One connection to the board. Not shared between threads; open one per thread.
pub struct Store {
    pub(crate) db: Connection,
    /// Project folders as they were when they last said the same as the board.
    pub(crate) seen: HashMap<i64, Seen>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Storage(format!("{}: {e}", dir.display())))?;
        }
        let mut db = Connection::open(path)?;
        db.busy_timeout(PATIENCE)?;
        use_wal(&db)?;
        // The small page cache keeps idle MCP servers tiny; the board fits in it anyway.
        db.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON; PRAGMA cache_size = -512;")?;
        schema::upgrade(&mut db)?;
        Ok(Store { db, seen: HashMap::new() })
    }

    /// Changes whenever another connection has written to the board.
    pub fn version(&self) -> Result<i64> {
        Ok(self.db.query_row("PRAGMA data_version", [], |r| r.get(0))?)
    }

    /// Permanently drops what was deleted more than a week ago.
    pub fn purge(&self) -> Result<()> {
        Ok(self.db.execute_batch(
            "DELETE FROM note WHERE deleted_at < unixepoch() - 604800; \
             DELETE FROM task WHERE deleted_at < unixepoch() - 604800; \
             DELETE FROM project WHERE deleted_at < unixepoch() - 604800; \
             DELETE FROM run WHERE ended_at < unixepoch() - 604800;",
        )?)
    }

    pub(crate) fn write(&mut self) -> Result<Transaction<'_>> {
        Ok(self.db.transaction_with_behavior(TransactionBehavior::Immediate)?)
    }

    // Settings of the window

    /// Language of the window; `None` until its first start.
    pub fn window_language(&self) -> Result<Option<String>> {
        self.setting("language")
    }

    pub fn set_window_language(&self, language: &str) -> Result<()> {
        self.set_setting("language", language)
    }

    /// Theme of the window; `None` until the owner chooses one.
    pub fn window_theme(&self) -> Result<Option<String>> {
        self.setting("theme")
    }

    pub fn set_window_theme(&self, theme: &str) -> Result<()> {
        self.set_setting("theme", theme)
    }

    /// Size of the text in the window; `None` until the owner chooses one.
    pub fn window_text_size(&self) -> Result<Option<String>> {
        self.setting("text_size")
    }

    pub fn set_window_text_size(&self, size: &str) -> Result<()> {
        self.set_setting("text_size", size)
    }

    /// What the window knows about a program that can do tasks, in a form of its own.
    pub fn agent_setting(&self, name: &str) -> Result<Option<String>> {
        self.setting(&format!("agent.{name}"))
    }

    pub fn set_agent_setting(&self, name: &str, value: &str) -> Result<()> {
        self.set_setting(&format!("agent.{name}"), value)
    }

    fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self.db.query_row("SELECT value FROM setting WHERE key = ?", [key], |r| r.get(0)).optional()?)
    }

    fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.db.execute("REPLACE INTO setting (key, value) VALUES (?, ?)", [key, value])?;
        Ok(())
    }

    // Projects

    /// All projects, the one used last first. A project counts as used when it is added.
    pub fn projects(&self) -> Result<Vec<Project>> {
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {PROJECT} FROM project p WHERE p.deleted_at IS NULL \
             ORDER BY max(p.opened_at, p.created_at * 1000) DESC, p.id DESC"
        ))?;
        Ok(q.query_map([], project)?.collect::<rusqlite::Result<_>>()?)
    }

    /// The project whose root contains `dir`, if it is already on the board or brings its tasks
    /// along.
    pub fn find_project(&mut self, dir: &Path) -> Result<Option<Project>> {
        let root = project_root(dir);
        match find_root(&self.db, &root)? {
            None if brings_tasks(&root) && is_workspace(&root) => self.open_project(&root).map(Some),
            found => Ok(found),
        }
    }

    /// Like [`Store::find_project`], but adds the project when it is missing.
    pub fn open_project(&mut self, dir: &Path) -> Result<Project> {
        let root = project_root(dir);
        let tx = self.write()?;
        if let Some(found) = find_root(&tx, &root)? {
            return Ok(found);
        }
        if !is_workspace(&root) {
            return Err(Error::Folder(FolderProblem::System, root.display().to_string()));
        }
        let path = root.to_string_lossy();
        // A deleted project whose folder kept the tasks comes back with their numbers.
        let back = brings_tasks(&root)
            && tx.execute(
                "UPDATE project SET deleted_at = NULL WHERE id = \
                 (SELECT max(id) FROM project WHERE root = ? AND shared = 1)",
                [&path],
            )? > 0;
        if !back {
            let name = root.file_name().map_or(path.clone(), |n| n.to_string_lossy());
            tx.execute("INSERT INTO project (name, root) VALUES (?, ?)", params![name, path])?;
        }
        let created = find_root(&tx, &root)?;
        tx.commit()?;
        if let Some(created) = &created {
            self.sync(created.id)?;
        }
        find_root(&self.db, &root)?.ok_or_else(|| Error::Storage("project was not saved".into()))
    }

    /// Makes the folder of a new project in `place` and opens it. Tells whether the folder was
    /// there before; then nothing in it changes.
    pub fn create_project(&mut self, place: &Path, name: &str) -> Result<(Project, bool)> {
        let folder = new_root(place, name)?;
        let existed = folder.is_dir();
        if !existed {
            std::fs::create_dir(&folder).map_err(|e| Error::Folder(FolderProblem::NotMade, e.to_string()))?;
        }
        Ok((self.open_project(&folder)?, existed))
    }

    /// Remembers what the window shows: a project, or the start screen for `None`. Showing a
    /// hidden project brings it back.
    pub fn set_shown_project(&mut self, project: Option<i64>) -> Result<()> {
        let tx = self.write()?;
        tx.execute(
            "REPLACE INTO setting (key, value) VALUES ('project', ?)",
            [project.unwrap_or_default().to_string()],
        )?;
        tx.execute("UPDATE project SET opened_at = unixepoch('subsec') * 1000, hidden = 0 WHERE id = ?", [project])?;
        Ok(tx.commit()?)
    }

    /// What the window showed last. Before it showed anything this is the project used last,
    /// so the first one that an agent adds opens by itself.
    pub fn shown_project(&self) -> Result<Option<i64>> {
        match self.setting("project")? {
            Some(id) => Ok(id.parse().ok().filter(|id| *id != 0)),
            None => Ok(self.projects()?.first().map(|p| p.id)),
        }
    }

    pub fn set_overview(&self, project: i64, overview: &str) -> Result<()> {
        self.db.execute("UPDATE project SET overview = ? WHERE id = ?", params![overview.trim(), project])?;
        Ok(())
    }

    pub fn set_instructions(&self, project: i64, text: &str) -> Result<()> {
        self.db.execute("UPDATE project SET instructions = ? WHERE id = ?", params![text.trim(), project])?;
        Ok(())
    }

    pub fn set_project_hidden(&self, id: i64, hidden: bool) -> Result<()> {
        self.db.execute("UPDATE project SET hidden = ? WHERE id = ?", params![hidden, id])?;
        Ok(())
    }

    pub fn set_project_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        set_deleted(&self.db, "project", id, deleted)
    }

    // Tasks

    /// All tasks of a project in board order, optionally limited to one area.
    pub fn cards(&self, project: i64, area: Option<&str>) -> Result<Vec<Card>> {
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {CARD} FROM task t WHERE t.project_id = ?1 AND t.deleted_at IS NULL \
             AND (?2 IS NULL OR t.area = ?2) ORDER BY {ORDER}"
        ))?;
        Ok(q.query_map(params![project, area.map(area_name)], card)?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn task(&self, id: i64) -> Result<Task> {
        load_task(&self.db, id)
    }

    /// The task that a project calls by this number.
    pub fn numbered(&self, project: i64, number: i64) -> Result<i64> {
        let sql = "SELECT id FROM task WHERE project_id = ? AND number = ? AND deleted_at IS NULL";
        let id = self.db.prepare_cached(sql)?.query_row([project, number], |r| r.get(0)).optional()?;
        id.map_or_else(|| missing(number), Ok)
    }

    /// Tasks whose text, notes or questions contain every word of `query`, newest first.
    pub fn search(&self, project: i64, query: &str) -> Result<Vec<Card>> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        // Matching happens here because SQLite only folds the case of ASCII letters.
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {CARD}, t.title || char(10) || t.area || char(10) || t.body || char(10) || t.summary || char(10) || t.files \
             || char(10) || ifnull((SELECT group_concat(n.body, char(10)) FROM note n WHERE n.task_id = t.id AND n.deleted_at IS NULL), '') \
             || char(10) || ifnull((SELECT group_concat(q.body || char(10) || q.answer, char(10)) FROM question q WHERE q.task_id = t.id), '') \
             AS text FROM task t WHERE t.project_id = ? AND t.deleted_at IS NULL ORDER BY t.id DESC"
        ))?;
        let mut rows = q.query([project])?;
        let mut hits = Vec::new();
        while let Some(row) = rows.next()? {
            let text = row.get::<_, String>("text")?.to_lowercase();
            if words.iter().all(|w| text.contains(w.as_str())) {
                hits.push(card(row)?);
            }
        }
        Ok(hits)
    }

    /// Adds tasks to `Todo`, at the end and in their order, and returns their numbers. All of them
    /// or none.
    pub fn add_tasks(&mut self, project: i64, tasks: &[NewTask]) -> Result<Vec<i64>> {
        let tx = self.write()?;
        let mut numbers = Vec::with_capacity(tasks.len());
        for task in tasks {
            let id = insert_task(&tx, project, &clean_title(&task.title)?, task)?;
            numbers.push(tx.query_row("SELECT number FROM task WHERE id = ?", [id], |r| r.get(0))?);
        }
        tx.commit()?;
        Ok(numbers)
    }

    /// Adds an empty task for the owner to fill in.
    pub fn add_draft(&self, project: i64, area: &str) -> Result<i64> {
        insert_task(&self.db, project, "", &NewTask { area: area.into(), ..NewTask::default() })
    }

    /// Removes a draft in which nothing was written. Any other task stays.
    pub fn discard_empty(&self, id: i64) -> Result<()> {
        self.db.execute(
            "UPDATE task SET deleted_at = unixepoch() WHERE id = ? AND title = '' AND body = '' AND deleted_at IS NULL \
             AND NOT EXISTS (SELECT 1 FROM note n WHERE n.task_id = task.id AND n.deleted_at IS NULL)",
            [id],
        )?;
        Ok(())
    }

    pub fn edit_task(&mut self, id: i64, edit: &TaskEdit) -> Result<()> {
        let title = edit.title.as_deref().map(clean_title).transpose()?;
        let tx = self.write()?;
        let project = load_task(&tx, id)?.project_id;
        let worktree = edit.worktree.as_deref().map(|folder| named_checkout(&tx, project, folder)).transpose()?;
        // A digest describes one area, so an outcome that changes area is no longer covered.
        tx.execute(
            "UPDATE task SET title = ifnull(?2, title), body = ifnull(?3, body), \
             digested = iif(?4 IS NULL OR ?4 = area, digested, 0), area = ifnull(?4, area), \
             priority = ifnull(?5, priority), unsure = ifnull(?6, unsure), remember = ifnull(?7, remember), \
             worktree = ifnull(?8, worktree) WHERE id = ?1",
            params![
                id,
                title,
                edit.body.as_deref().map(str::trim),
                edit.area.as_deref().map(area_name),
                edit.priority.map(Priority::number),
                edit.unsure,
                edit.remember,
                worktree
            ],
        )?;
        if let Some(area) = &edit.area {
            remember_area(&tx, project, &area_name(area))?;
        }
        Ok(tx.commit()?)
    }

    /// Puts a task into a column.
    pub fn place(&mut self, id: i64, status: Status, spot: Spot) -> Result<()> {
        let tx = self.write()?;
        place(&tx, id, status, spot)?;
        Ok(tx.commit()?)
    }

    /// Takes back a move to `from`, unless the task has moved on since, for example to an agent.
    pub fn take_back(&mut self, id: i64, from: Status, status: Status, spot: Spot) -> Result<()> {
        let tx = self.write()?;
        if load_task(&tx, id)?.card.status == from {
            place(&tx, id, status, spot)?;
        }
        Ok(tx.commit()?)
    }

    /// Puts the cards of a column into this order. Those it does not name follow at the end.
    pub fn arrange(&mut self, project: i64, status: Status, order: &[i64]) -> Result<()> {
        let tx = self.write()?;
        arrange(&tx, project, status, |id| order.iter().position(|other| *other == id))?;
        Ok(tx.commit()?)
    }

    /// Claims a task for the calling agent. Exactly one of several concurrent callers wins.
    ///
    /// `worktree` is a folder of the checkout the agent says it works in. Without it, `here`, the
    /// folder of its server, counts if that is a linked worktree. The main checkout proves
    /// nothing: clients start servers there for agents that work elsewhere.
    pub fn start(&mut self, id: i64, worktree: Option<&Path>, here: &Path) -> Result<Task> {
        let tx = self.write()?;
        let Task { card, project_id, .. } = load_task(&tx, id)?;
        let number = card.number;
        if card.asks() {
            return waits(number);
        }
        if card.is_draft() {
            return rule(format!("#{number} has no title yet: the owner is still writing it. Pick another task."));
        }
        match card.status {
            Status::Todo => place(&tx, id, Status::Doing, Spot::Natural)?,
            Status::Doing => {
                return rule(format!(
                    "#{number} is already in progress. Resuming it yourself? Read it with get_task. Otherwise pick another task."
                ));
            }
            Status::Review | Status::Done => {
                return rule(format!("#{number} is already finished. Only the owner can send it back."));
            }
        }
        let worktree = match worktree {
            Some(folder) => named_checkout(&tx, project_id, folder)?,
            None if is_linked(here) => checkout(&tx, project_id, here)?.unwrap_or_default(),
            None => String::new(),
        };
        // Whoever had it before is out of it, also when nobody tells who has it now.
        tx.execute("UPDATE task SET worktree = ?, agent_process = NULL WHERE id = ?", params![worktree, id])?;
        let task = load_task(&tx, id)?;
        tx.commit()?;
        Ok(task)
    }

    /// Records who works on a task in progress: the client by its name, and the process of its server.
    /// Any other task stays as it is.
    pub fn set_agent(&self, task: i64, name: &str, process: Process) -> Result<()> {
        self.db.execute(
            "UPDATE task SET agent = ?, agent_process = ?, agent_began = ?, agent_seen = unixepoch() \
             WHERE id = ? AND status = 'doing'",
            params![name.trim(), process.id, process.began, task],
        )?;
        Ok(())
    }

    /// Notes a sign of life of the agent with this server. Twice a minute is enough, because every
    /// write makes the window read the board.
    pub fn agent_called(&self, process: Process) -> Result<()> {
        self.db
            .prepare_cached(
                "UPDATE task SET agent_seen = unixepoch() WHERE status = 'doing' AND agent_process = ? \
                 AND agent_began = ? AND agent_seen < unixepoch() - 30",
            )?
            .execute(params![process.id, process.began])?;
        Ok(())
    }

    /// Records the outcome and hands the task to the owner for review. A `routine` outcome
    /// needs no digest, unless the owner wants the task remembered.
    pub fn finish(&mut self, id: i64, summary: &str, files: &str, routine: bool) -> Result<Card> {
        if summary.trim().is_empty() {
            return rule("A finished task needs a summary: it is all the next agent will read.");
        }
        let tx = self.write()?;
        let card = load_task(&tx, id)?.card;
        let number = card.number;
        if card.status == Status::Done {
            return rule(format!("#{number} is already accepted by the owner. Add a new task for further changes."));
        }
        if card.asks() {
            return waits(number);
        }
        if card.unsure {
            return rule(format!(
                "The owner is not sure about #{number}, so it needs a proposal first: hand it over with ask_owner. \
                 Only the owner can clear the mark, in the window."
            ));
        }
        tx.execute(
            "UPDATE task SET summary = ?2, files = ?3, digested = ?4 AND NOT remember WHERE id = ?1",
            params![id, summary.trim(), files.trim(), routine],
        )?;
        if card.status != Status::Review {
            place(&tx, id, Status::Review, Spot::Natural)?;
        }
        let card = load_task(&tx, id)?.card;
        tx.commit()?;
        Ok(card)
    }

    /// Hands a task to the owner with a proposal, which becomes a note, and questions.
    pub fn ask(&mut self, id: i64, proposal: &str, questions: &[NewQuestion]) -> Result<()> {
        if proposal.trim().is_empty() {
            return rule("The owner needs a proposal to decide on: say what you suggest and why.");
        }
        if !(1..=4).contains(&questions.len()) {
            return rule("Ask one to four questions.");
        }
        let tx = self.write()?;
        let task = load_task(&tx, id)?;
        let number = task.card.number;
        if task.card.asks() {
            return waits(number);
        }
        if matches!(task.card.status, Status::Review | Status::Done) {
            return rule(format!("#{number} is already finished. Ask in a note with add_note."));
        }
        insert_note(&tx, task.project_id, Some(id), Author::Agent, proposal)?;
        for question in questions {
            // One option per line, so each has to be a single line itself.
            let options: Vec<String> = question.options.iter().map(|o| one_line(o)).filter(|o| !o.is_empty()).collect();
            if question.body.trim().is_empty() || !(2..=4).contains(&options.len()) {
                return rule("Each question needs text and two to four options. The owner can always answer freely.");
            }
            tx.execute(
                "INSERT INTO question (task_id, body, options) VALUES (?, ?, ?)",
                params![id, question.body.trim(), options.join("\n")],
            )?;
        }
        tx.execute("UPDATE task SET unsure = 0 WHERE id = ?", [id])?;
        place(&tx, id, Status::Review, Spot::Natural)?;
        Ok(tx.commit()?)
    }

    /// Records the owner's answer. The last open one sends a task in review back to `Todo`.
    pub fn answer(&mut self, task: i64, question: i64, answer: &str) -> Result<()> {
        if answer.trim().is_empty() {
            return rule("An answer needs text.");
        }
        let tx = self.write()?;
        let asked = load_task(&tx, task)?.card.asks();
        tx.execute(
            "UPDATE question SET answer = ? WHERE id = ? AND task_id = ?",
            params![answer.trim(), question, task],
        )?;
        let card = load_task(&tx, task)?.card;
        if asked && !card.asks() && card.status == Status::Review {
            place(&tx, task, Status::Todo, Spot::Natural)?;
        }
        Ok(tx.commit()?)
    }

    /// Takes accepted tasks off the board or brings them back, where their time starts again.
    /// All of them or none.
    pub fn set_archived(&mut self, ids: &[i64], archived: bool) -> Result<()> {
        let tx = self.write()?;
        for id in ids {
            tx.execute(
                "UPDATE task SET archived_at = iif(?2, unixepoch(), NULL), done_at = iif(?2, done_at, unixepoch()) \
                 WHERE id = ?1 AND status = 'done'",
                params![id, archived],
            )?;
        }
        Ok(tx.commit()?)
    }

    /// Archives what was accepted long enough ago and tells when the next task is due, as a
    /// Unix time.
    pub fn archive_old(&self) -> Result<Option<i64>> {
        let next = "SELECT min(done_at) + ?1, min(done_at) + ?1 <= unixepoch() FROM task \
                    WHERE status = 'done' AND archived_at IS NULL AND deleted_at IS NULL";
        let next = || self.db.query_row(next, [ON_BOARD], |r| Ok((r.get(0)?, r.get::<_, Option<bool>>(1)?)));
        let (due, overdue) = next()?;
        if overdue != Some(true) {
            return Ok(due);
        }
        self.db.execute(
            "UPDATE task SET archived_at = unixepoch() WHERE status = 'done' AND archived_at IS NULL \
             AND done_at + ? <= unixepoch()",
            [ON_BOARD],
        )?;
        Ok(next()?.0)
    }

    pub fn set_task_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        set_deleted(&self.db, "task", id, deleted)
    }

    /// What the files have changed since the last call. The marks of the tasks stay.
    pub fn take_news(&self, project: i64) -> Result<Option<News>> {
        let of_project = "project_id = ? AND outside IN (1, 2) AND deleted_at IS NULL";
        let news = self
            .db
            .prepare_cached(&format!(
                "SELECT count(*) FILTER (WHERE status = 'review'), count(*) FILTER (WHERE status <> 'review' AND outside = 2), \
                 count(*) FILTER (WHERE status <> 'review' AND outside = 1) FROM task WHERE {of_project}"
            ))?
            .query_row([project], |r| Ok(News { review: r.get(0)?, added: r.get(1)?, changed: r.get(2)? }))?;
        if news == News::default() {
            return Ok(None);
        }
        self.db.execute(&format!("UPDATE task SET outside = 3 WHERE {of_project}"), [project])?;
        Ok(Some(news))
    }

    /// The owner sees the task, whatever has changed it.
    pub fn set_opened(&self, id: i64) -> Result<()> {
        self.db.prepare_cached("UPDATE task SET outside = 0 WHERE id = ? AND outside <> 0")?.execute([id])?;
        Ok(())
    }

    // Areas

    /// All areas of a project in alphabetical order. An older Shive remembers none, so those
    /// of tasks and digests are added.
    pub fn areas(&self, project: i64) -> Result<Vec<String>> {
        area_names(&self.db, project)
    }

    pub fn add_area(&self, project: i64, name: &str) -> Result<()> {
        remember_area(&self.db, project, &area_name(name))
    }

    /// Takes the tasks and the digest of the area along. A name that is in use is refused,
    /// because nothing could separate the two areas again.
    pub fn rename_area(&mut self, project: i64, old: &str, new: &str) -> Result<()> {
        let (old, new) = (area_name(old), area_name(new));
        if old == new {
            return Ok(());
        }
        if self.areas(project)?.contains(&new) {
            return rule(format!("There is already an area \"{new}\"."));
        }
        let tx = self.write()?;
        for sql in [
            "UPDATE task SET area = ?3 WHERE project_id = ?1 AND area = ?2",
            "UPDATE digest SET area = ?3 WHERE project_id = ?1 AND area = ?2",
            "UPDATE area SET name = ?3 WHERE project_id = ?1 AND name = ?2",
        ] {
            tx.execute(sql, params![project, old, new])?;
        }
        Ok(tx.commit()?)
    }

    /// Forgets an area. It stays as long as a task or a digest belongs to it.
    pub fn remove_area(&self, project: i64, name: &str) -> Result<()> {
        self.db.execute("DELETE FROM area WHERE project_id = ? AND name = ?", params![project, area_name(name)])?;
        Ok(())
    }

    // Notes

    /// Notes of one task, or the standing notes of the whole project, in the owner's order.
    pub fn notes(&self, project: i64, task: Option<i64>) -> Result<Vec<Note>> {
        let mut q = self.db.prepare_cached(
            "SELECT id, author, body FROM note WHERE project_id = ? AND task_id IS ? \
             AND deleted_at IS NULL ORDER BY ifnull(position, id), id",
        )?;
        let rows = q.query_map(params![project, task], |r| {
            let author = if r.get::<_, String>(1)? == "owner" { Author::Owner } else { Author::Agent };
            Ok(Note { id: r.get(0)?, author, body: r.get(2)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_note(&self, project: i64, task: Option<i64>, author: Author, body: &str) -> Result<()> {
        if body.trim().is_empty() {
            return rule("A note needs text.");
        }
        insert_note(&self.db, project, task, author, body)
    }

    /// The author stays the same, whoever corrects the text.
    pub fn edit_note(&self, id: i64, body: &str) -> Result<()> {
        if body.trim().is_empty() {
            return rule("A note needs text.");
        }
        self.db.execute("UPDATE note SET body = ? WHERE id = ?", params![body.trim(), id])?;
        Ok(())
    }

    /// Moves a note in front of another one of its list, or to the end. The positions of the
    /// list are only dealt out anew, so deleted notes keep their places.
    pub fn move_note(&mut self, id: i64, before: Option<i64>) -> Result<()> {
        let tx = self.write()?;
        let list: Vec<(i64, i64)> = tx
            .prepare(
                "SELECT n.id, ifnull(n.position, n.id) AS place FROM note n JOIN note moved \
                 ON n.project_id = moved.project_id AND n.task_id IS moved.task_id \
                 WHERE moved.id = ? AND n.deleted_at IS NULL ORDER BY place, n.id",
            )?
            .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut order: Vec<i64> = list.iter().map(|(note, _)| *note).collect();
        order.retain(|note| *note != id);
        let to = order.iter().position(|note| Some(*note) == before).unwrap_or(order.len());
        order.insert(to, id);
        for (note, (_, place)) in order.iter().zip(&list) {
            tx.execute("UPDATE note SET position = ? WHERE id = ?", params![place, note])?;
        }
        Ok(tx.commit()?)
    }

    pub fn set_note_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        set_deleted(&self.db, "note", id, deleted)
    }

    // Digests

    pub fn digests(&self, project: i64) -> Result<Vec<Digest>> {
        let mut q = self.db.prepare_cached("SELECT area, body FROM digest WHERE project_id = ? ORDER BY area")?;
        let rows = q.query_map([project], |r| Ok(Digest { area: r.get(0)?, body: r.get(1)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Replaces the digest of an area. `covers` are the numbers of the finished tasks whose outcomes
    /// it now contains; naming them keeps a task finished in the meantime from being lost.
    pub fn write_digest(&mut self, project: i64, area: &str, body: &str, covers: &[i64]) -> Result<()> {
        let area = area_name(area);
        if body.trim().is_empty() {
            return rule("A digest needs text.");
        }
        let tx = self.write()?;
        for number in covers {
            let covered = tx.execute(
                "UPDATE task SET digested = 1 WHERE number = ? AND project_id = ? AND area = ? \
                 AND (status = 'done' OR status = 'review' AND NOT EXISTS \
                 (SELECT 1 FROM question q WHERE q.task_id = task.id AND q.answer = '')) AND deleted_at IS NULL",
                params![number, project, area],
            )?;
            if covered == 0 {
                return rule(format!("#{number} is not a finished task in area \"{area}\"."));
            }
        }
        tx.execute(
            "INSERT INTO digest (project_id, area, body) VALUES (?, ?, ?) \
             ON CONFLICT DO UPDATE SET body = excluded.body",
            params![project, area, body.trim()],
        )?;
        remember_area(&tx, project, &area)?;
        Ok(tx.commit()?)
    }
}

/// Several processes may open a fresh board at once. SQLite does not wait for the others while it
/// changes the journal, so this does.
fn use_wal(db: &Connection) -> Result<()> {
    let start = Instant::now();
    loop {
        match db.execute_batch("PRAGMA journal_mode = WAL") {
            Err(e) if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy) && start.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(10));
            }
            result => return Ok(result?),
        }
    }
}

/// Hides a row or brings it back; [`Store::purge`] removes hidden rows after a week.
fn set_deleted(db: &Connection, table: &str, id: i64, deleted: bool) -> Result<()> {
    let sql = format!("UPDATE {table} SET deleted_at = iif(?, unixepoch(), NULL) WHERE id = ?");
    db.execute(&sql, params![deleted, id])?;
    Ok(())
}

/// Adds a task to the end of `Todo`.
fn insert_task(db: &Connection, project: i64, title: &str, task: &NewTask) -> Result<i64> {
    let area = area_name(&task.area);
    remember_area(db, project, &area)?;
    db.execute(
        "INSERT INTO task (project_id, title, body, area, priority, unsure, remember, position) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, \
         (SELECT ifnull(max(position), 0) + 1 FROM task WHERE project_id = ?1 AND status = 'todo'))",
        params![project, title, task.body.trim(), area, task.priority.number(), task.unsure, task.remember],
    )?;
    Ok(db.last_insert_rowid())
}

pub(crate) fn area_names(db: &Connection, project: i64) -> Result<Vec<String>> {
    let mut q = db.prepare_cached(
        "SELECT name FROM area WHERE project_id = ?1 \
         UNION SELECT area FROM task WHERE project_id = ?1 AND deleted_at IS NULL \
         UNION SELECT area FROM digest WHERE project_id = ?1 ORDER BY 1",
    )?;
    Ok(q.query_map([project], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// Areas outlive their last task, so that the owner can go on choosing them.
pub(crate) fn remember_area(db: &Connection, project: i64, area: &str) -> Result<()> {
    db.execute("INSERT OR IGNORE INTO area (project_id, name) VALUES (?, ?)", params![project, area])?;
    Ok(())
}

pub(crate) fn insert_note(db: &Connection, project: i64, task: Option<i64>, author: Author, body: &str) -> Result<()> {
    db.execute(
        "INSERT INTO note (project_id, task_id, author, body, position) VALUES (?1, ?2, ?3, ?4, \
         (SELECT max(ifnull(position, id)) + 1 FROM note WHERE project_id = ?1 AND task_id IS ?2))",
        params![project, task, author.as_str(), body.trim()],
    )?;
    Ok(())
}

fn waits<T>(number: i64) -> Result<T> {
    rule(format!("#{number} is waiting for the owner's answer. Pick another task until then."))
}

fn missing<T>(number: i64) -> Result<T> {
    rule(format!("There is no task #{number}."))
}

fn find_root(db: &Connection, root: &Path) -> Result<Option<Project>> {
    let sql = format!("SELECT {PROJECT} FROM project p WHERE p.root = ? AND p.deleted_at IS NULL");
    Ok(db.query_row(&sql, [root.to_string_lossy()], project).optional()?)
}

/// The checkout that contains a folder, if both exist and belong to the project.
fn checkout(db: &Connection, project: i64, folder: &Path) -> Result<Option<String>> {
    if !folder.is_absolute() || !folder.is_dir() {
        return Ok(None);
    }
    let owner = find_root(db, &project_root(folder))?.filter(|p| p.id == project);
    Ok(owner.map(|_| checkout_root(folder).to_string_lossy().into_owned()))
}

/// Like [`checkout`], for a folder an agent has named.
fn named_checkout(db: &Connection, project: i64, folder: &Path) -> Result<String> {
    checkout(db, project, folder)?.ok_or_else(|| {
        Error::Rule(format!(
            "{} is not a folder of this project. Pass the full path of the checkout you work in, or leave `worktree` out.",
            folder.display()
        ))
    })
}

fn load_task(db: &Connection, id: i64) -> Result<Task> {
    let sql = format!(
        "SELECT {CARD}, t.project_id, t.body, t.summary, t.files FROM task t \
         JOIN project p ON p.id = t.project_id \
         WHERE t.id = ? AND t.deleted_at IS NULL AND p.deleted_at IS NULL"
    );
    let task = db
        .prepare_cached(&sql)?
        .query_row([id], |r| {
            Ok(Task {
                card: card(r)?,
                project_id: r.get("project_id")?,
                body: r.get("body")?,
                summary: r.get("summary")?,
                files: r.get("files")?,
                questions: Vec::new(),
            })
        })
        .optional()?;
    let Some(mut task) = task else { return missing(id) };
    if task.card.questions > 0 {
        task.questions = db
            .prepare_cached("SELECT id, body, options, answer FROM question WHERE task_id = ? ORDER BY id")?
            .query_map([id], |r| {
                let options = r.get::<_, String>(2)?.lines().map(str::to_owned).collect();
                Ok(Question { id: r.get(0)?, body: r.get(1)?, options, answer: r.get(3)? })
            })?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(task)
}

pub(crate) fn place(tx: &Transaction, id: i64, status: Status, spot: Spot) -> Result<()> {
    let task = load_task(tx, id)?;
    let mut column: Vec<i64> = tx
        .prepare_cached(&format!(
            "SELECT t.id FROM task t WHERE t.project_id = ? AND t.status = ? AND t.id <> ? \
             AND t.deleted_at IS NULL ORDER BY {ORDER}"
        ))?
        .query_map(params![task.project_id, status.as_str(), id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    column.insert(landing(&column, &task.card, status, spot), id);

    // Reopened work invalidates the digest that described it as finished.
    let reopened = matches!(status, Status::Todo | Status::Doing);
    tx.execute(
        "UPDATE task SET status = ?2, digested = iif(?3, 0, digested), \
         done_at = iif(?2 = 'done', iif(status = 'done', done_at, unixepoch()), NULL), \
         archived_at = iif(?2 = 'done', archived_at, NULL) WHERE id = ?1",
        params![id, status.as_str(), reopened],
    )?;
    let mut renumber = tx.prepare_cached("UPDATE task SET position = ?2 WHERE id = ?1 AND position <> ?2")?;
    for (position, other) in column.iter().enumerate() {
        renumber.execute(params![other, position as i64 + 1])?;
    }
    Ok(())
}

/// Orders the cards of a column by the place each one is to have. Cards without one follow.
pub(crate) fn arrange(
    tx: &Transaction,
    project: i64,
    status: Status,
    place_of: impl Fn(i64) -> Option<usize>,
) -> Result<()> {
    let mut column: Vec<i64> = tx
        .prepare_cached(&format!(
            "SELECT t.id FROM task t WHERE t.project_id = ? AND t.status = ? AND t.deleted_at IS NULL ORDER BY {ORDER}"
        ))?
        .query_map(params![project, status.as_str()], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    column.sort_by_cached_key(|id| place_of(*id).unwrap_or(usize::MAX));
    let mut renumber = tx.prepare_cached("UPDATE task SET position = ?2 WHERE id = ?1 AND position <> ?2")?;
    for (position, id) in column.iter().enumerate() {
        renumber.execute(params![id, position as i64 + 1])?;
    }
    Ok(())
}
