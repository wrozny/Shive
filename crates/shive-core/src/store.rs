use crate::{Author, Card, DEFAULT_AREA, Digest, Error, NewTask, Note, Project, Result, Status, Task, TaskEdit};
use crate::{place::is_workspace, project_root, schema};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};
use std::{path::Path, time::Duration};

/// Columns read by [`card`], in order.
const CARD: &str = "t.id, t.title, t.area, t.status, \
    substr(t.summary, 1, instr(t.summary || char(10), char(10)) - 1), \
    (SELECT count(*) FROM note n WHERE n.task_id = t.id AND n.deleted_at IS NULL), t.digested";

fn card(r: &Row) -> rusqlite::Result<Card> {
    Ok(Card {
        id: r.get(0)?,
        title: r.get(1)?,
        area: r.get(2)?,
        status: Status::parse(&r.get::<_, String>(3)?),
        gist: r.get::<_, String>(4)?.trim_end().to_owned(),
        notes: r.get(5)?,
        digested: r.get(6)?,
    })
}

fn project(r: &Row) -> rusqlite::Result<Project> {
    Ok(Project { id: r.get(0)?, name: r.get(1)?, root: r.get(2)?, overview: r.get(3)? })
}

fn rule<T>(text: impl Into<String>) -> Result<T> {
    Err(Error::Rule(text.into()))
}

fn clean_area(area: &str) -> String {
    let area = area.trim().to_lowercase();
    if area.is_empty() { DEFAULT_AREA.to_owned() } else { area }
}

fn clean_title(title: &str) -> Result<String> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() { rule("A task needs a title.") } else { Ok(title) }
}

/// One connection to the board. Not shared between threads; open one per thread.
pub struct Store {
    db: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::Storage(format!("{}: {e}", dir.display())))?;
        }
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        // The small page cache keeps idle MCP servers tiny; the board fits in it anyway.
        db.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; \
             PRAGMA foreign_keys = ON; PRAGMA cache_size = -512;",
        )?;
        schema::upgrade(&mut db)?;
        Ok(Store { db })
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
             DELETE FROM project WHERE deleted_at < unixepoch() - 604800;",
        )?)
    }

    fn write(&mut self) -> Result<Transaction<'_>> {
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
        let mut q = self.db.prepare_cached(
            "SELECT id, name, root, overview FROM project WHERE deleted_at IS NULL \
             ORDER BY max(opened_at, created_at * 1000) DESC, id DESC",
        )?;
        Ok(q.query_map([], project)?.collect::<rusqlite::Result<_>>()?)
    }

    /// The project whose root contains `dir`, if it is already on the board.
    pub fn find_project(&self, dir: &Path) -> Result<Option<Project>> {
        find_root(&self.db, &project_root(dir))
    }

    /// Like [`Store::find_project`], but adds the project when it is missing.
    pub fn open_project(&mut self, dir: &Path) -> Result<Project> {
        let root = project_root(dir);
        let tx = self.write()?;
        if let Some(found) = find_root(&tx, &root)? {
            return Ok(found);
        }
        if !is_workspace(&root) {
            return rule(format!("{} is not a project folder.", root.display()));
        }
        let path = root.to_string_lossy();
        let name = root.file_name().map_or(path.clone(), |n| n.to_string_lossy());
        tx.execute("INSERT INTO project (name, root) VALUES (?, ?)", params![name, path])?;
        let created = find_root(&tx, &root)?;
        tx.commit()?;
        created.ok_or_else(|| Error::Storage("project was not saved".into()))
    }

    /// Remembers what the window shows: a project, or the start screen for `None`.
    pub fn set_shown_project(&mut self, project: Option<i64>) -> Result<()> {
        let tx = self.write()?;
        tx.execute(
            "REPLACE INTO setting (key, value) VALUES ('project', ?)",
            [project.unwrap_or_default().to_string()],
        )?;
        tx.execute("UPDATE project SET opened_at = unixepoch('subsec') * 1000 WHERE id = ?", [project])?;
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

    pub fn set_project_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        set_deleted(&self.db, "project", id, deleted)
    }

    // Tasks

    /// All tasks of a project in board order, optionally limited to one area.
    pub fn cards(&self, project: i64, area: Option<&str>) -> Result<Vec<Card>> {
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {CARD} FROM task t WHERE t.project_id = ?1 AND t.deleted_at IS NULL \
             AND (?2 IS NULL OR t.area = ?2) ORDER BY t.position, t.id"
        ))?;
        Ok(q.query_map(params![project, area.map(clean_area)], card)?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn task(&self, id: i64) -> Result<Task> {
        load_task(&self.db, id)
    }

    /// Tasks whose text or notes contain every word of `query`, newest first.
    pub fn search(&self, project: i64, query: &str) -> Result<Vec<Card>> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        // Matching happens here because SQLite only folds the case of ASCII letters.
        let mut q = self.db.prepare_cached(&format!(
            "SELECT {CARD}, t.title || char(10) || t.area || char(10) || t.body || char(10) || t.summary || char(10) || t.files \
             || char(10) || ifnull((SELECT group_concat(n.body, char(10)) FROM note n WHERE n.task_id = t.id AND n.deleted_at IS NULL), '') \
             FROM task t WHERE t.project_id = ? AND t.deleted_at IS NULL ORDER BY t.id DESC"
        ))?;
        let mut rows = q.query([project])?;
        let mut hits = Vec::new();
        while let Some(row) = rows.next()? {
            let text = row.get::<_, String>(7)?.to_lowercase();
            if words.iter().all(|w| text.contains(w.as_str())) {
                hits.push(card(row)?);
            }
        }
        Ok(hits)
    }

    /// Adds tasks to the end of `Todo`, keeping their order. All of them or none.
    pub fn add_tasks(&mut self, project: i64, tasks: &[NewTask]) -> Result<Vec<i64>> {
        let tx = self.write()?;
        let mut ids = Vec::with_capacity(tasks.len());
        for task in tasks {
            tx.execute(
                "INSERT INTO task (project_id, title, body, area, position) VALUES (?1, ?2, ?3, ?4, \
                 (SELECT ifnull(max(position), 0) + 1 FROM task WHERE project_id = ?1 AND status = 'todo'))",
                params![project, clean_title(&task.title)?, task.body.trim(), clean_area(&task.area)],
            )?;
            ids.push(tx.last_insert_rowid());
        }
        tx.commit()?;
        Ok(ids)
    }

    pub fn edit_task(&self, id: i64, edit: &TaskEdit) -> Result<()> {
        let title = edit.title.as_deref().map(clean_title).transpose()?;
        // A digest describes one area, so an outcome that changes area is no longer covered.
        let changed = self.db.execute(
            "UPDATE task SET title = ifnull(?2, title), body = ifnull(?3, body), \
             digested = iif(?4 IS NULL OR ?4 = area, digested, 0), area = ifnull(?4, area) \
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, title, edit.body.as_deref().map(str::trim), edit.area.as_deref().map(clean_area)],
        )?;
        if changed == 0 { missing(id) } else { Ok(()) }
    }

    /// Puts a task into a column in front of `before`, or at the default spot of that
    /// column: accepted tasks go to the top, all others to the end.
    pub fn place(&mut self, id: i64, status: Status, before: Option<i64>) -> Result<()> {
        let tx = self.write()?;
        place(&tx, id, status, before)?;
        Ok(tx.commit()?)
    }

    /// Claims a task for the calling agent. Exactly one of several concurrent callers wins.
    pub fn start(&mut self, id: i64) -> Result<Task> {
        let tx = self.write()?;
        match load_task(&tx, id)?.card.status {
            Status::Todo => place(&tx, id, Status::Doing, None)?,
            Status::Doing => {
                return rule(format!(
                    "#{id} is already in progress. Resuming it yourself? Read it with get_task. Otherwise pick another task."
                ));
            }
            Status::Review | Status::Done => {
                return rule(format!("#{id} is already finished. Only the owner can send it back."));
            }
        }
        let task = load_task(&tx, id)?;
        tx.commit()?;
        Ok(task)
    }

    /// Records the outcome and hands the task to the owner for review.
    pub fn finish(&mut self, id: i64, summary: &str, files: &str) -> Result<()> {
        if summary.trim().is_empty() {
            return rule("A finished task needs a summary: it is all the next agent will read.");
        }
        let tx = self.write()?;
        let status = load_task(&tx, id)?.card.status;
        if status == Status::Done {
            return rule(format!("#{id} is already accepted by the owner. Add a new task for further changes."));
        }
        tx.execute(
            "UPDATE task SET summary = ?2, files = ?3, digested = 0 WHERE id = ?1",
            params![id, summary.trim(), files.trim()],
        )?;
        if status != Status::Review {
            place(&tx, id, Status::Review, None)?;
        }
        Ok(tx.commit()?)
    }

    pub fn set_task_deleted(&self, id: i64, deleted: bool) -> Result<()> {
        set_deleted(&self.db, "task", id, deleted)
    }

    // Notes

    /// Notes of one task, or the standing notes of the whole project. Oldest first.
    pub fn notes(&self, project: i64, task: Option<i64>) -> Result<Vec<Note>> {
        let mut q = self.db.prepare_cached(
            "SELECT id, author, body FROM note WHERE project_id = ? AND task_id IS ? \
             AND deleted_at IS NULL ORDER BY id",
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
        self.db.execute(
            "INSERT INTO note (project_id, task_id, author, body) VALUES (?, ?, ?, ?)",
            params![project, task, author.as_str(), body.trim()],
        )?;
        Ok(())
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

    /// Replaces the digest of an area. `covers` are the finished tasks whose outcomes it
    /// now contains; naming them keeps a task finished in the meantime from being lost.
    pub fn write_digest(&mut self, project: i64, area: &str, body: &str, covers: &[i64]) -> Result<()> {
        let area = clean_area(area);
        if body.trim().is_empty() {
            return rule("A digest needs text.");
        }
        let tx = self.write()?;
        for id in covers {
            let covered = tx.execute(
                "UPDATE task SET digested = 1 WHERE id = ? AND project_id = ? AND area = ? \
                 AND status IN ('review', 'done') AND deleted_at IS NULL",
                params![id, project, area],
            )?;
            if covered == 0 {
                return rule(format!("#{id} is not a finished task in area \"{area}\"."));
            }
        }
        tx.execute(
            "INSERT INTO digest (project_id, area, body) VALUES (?, ?, ?) \
             ON CONFLICT DO UPDATE SET body = excluded.body",
            params![project, area, body.trim()],
        )?;
        Ok(tx.commit()?)
    }
}

/// Hides a row or brings it back; [`Store::purge`] removes hidden rows after a week.
fn set_deleted(db: &Connection, table: &str, id: i64, deleted: bool) -> Result<()> {
    let sql = format!("UPDATE {table} SET deleted_at = iif(?, unixepoch(), NULL) WHERE id = ?");
    db.execute(&sql, params![deleted, id])?;
    Ok(())
}

fn missing<T>(id: i64) -> Result<T> {
    rule(format!("There is no task #{id}."))
}

fn find_root(db: &Connection, root: &Path) -> Result<Option<Project>> {
    let sql = "SELECT id, name, root, overview FROM project WHERE root = ? AND deleted_at IS NULL";
    Ok(db.query_row(sql, [root.to_string_lossy()], project).optional()?)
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
            Ok(Task { card: card(r)?, project_id: r.get(7)?, body: r.get(8)?, summary: r.get(9)?, files: r.get(10)? })
        })
        .optional()?;
    task.map_or_else(|| missing(id), Ok)
}

fn place(tx: &Transaction, id: i64, status: Status, before: Option<i64>) -> Result<()> {
    let task = load_task(tx, id)?;
    let mut column: Vec<i64> = tx
        .prepare_cached(
            "SELECT id FROM task WHERE project_id = ? AND status = ? AND id <> ? AND deleted_at IS NULL \
             ORDER BY position, id",
        )?
        .query_map(params![task.project_id, status.as_str(), id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let end = if status == Status::Done { 0 } else { column.len() };
    let at = before.and_then(|b| column.iter().position(|&other| other == b)).unwrap_or(end);
    column.insert(at, id);

    // Reopened work invalidates the digest that described it as finished.
    let reopened = matches!(status, Status::Todo | Status::Doing);
    tx.execute(
        "UPDATE task SET status = ?2, digested = iif(?3, 0, digested) WHERE id = ?1",
        params![id, status.as_str(), reopened],
    )?;
    let mut renumber = tx.prepare_cached("UPDATE task SET position = ?2 WHERE id = ?1 AND position <> ?2")?;
    for (position, other) in column.iter().enumerate() {
        renumber.execute(params![other, position as i64 + 1])?;
    }
    Ok(())
}
