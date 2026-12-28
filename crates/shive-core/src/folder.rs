//! Keeps `.shive` in the folder of a project and its board the same.
//!
//! The board remembers for every file the text on which both sides last agreed. What only one
//! side has changed since then is taken from it; where both did, the file wins and the text of
//! the board becomes a note. So an interrupted run is simply finished by the next one.

mod text;

use crate::place::is_file_name;
use crate::store::{Store, area_name, area_names, arrange, insert_note, place, remember_area};
use crate::{Author, Error, FolderProblem, Priority, Result, Spot, Status};
use rusqlite::{OptionalExtension, Transaction, params};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{fs, io};
use text::{DigestText, Entry, NoteText, ProjectText, QuestionText, TaskText, plain};

/// Not `.shive` alone: in the home folder of the owner that is where the board itself lies.
const PROJECT: &str = "project.md";

/// Tell agents that have only the files how to work with them. The skill is found by Claude Code by
/// itself, the other one by whoever looks into the folder. Shive keeps both up to date.
const SKILL: &str = "../.claude/skills/shive/SKILL.md";
const README: &str = "README.md";
const GUIDE: &str = include_str!("folder/SKILL.md");
/// Where the guide begins, below what only a skill needs. Files without it are somebody else's.
const GUIDE_TITLE: &str = "# Tasks of this project";

/// Git and archives write one file after the other. A missing file means something only when
/// nothing has come or gone for this long.
const SETTLED: Duration = Duration::from_secs(3);

/// The state of the project folder as the other form of the board.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Folder {
    /// The tasks are only on the board.
    #[default]
    Off,
    Same,
    /// The files were there and are not any more, for example on another branch. The board waits.
    Gone,
    /// The files cannot be written, for this reason.
    Unwritten(String),
}

#[derive(Clone, Debug, Default)]
pub struct Synced {
    pub folder: Folder,
    /// Something came from the files to the board.
    pub changed: bool,
    /// Files that are left alone until somebody repairs them.
    pub refused: BTreeMap<String, Unreadable>,
}

/// Why a file cannot be understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// Git left two versions in it.
    Conflict,
    /// It is empty or not a text.
    NoText,
}

/// Size and time of every file, which tell cheaply whether something has changed.
type Listing = BTreeMap<String, (u64, SystemTime)>;

/// What a process saw when both sides were the same.
#[derive(Default)]
pub(crate) struct Seen {
    board: (i64, u64),
    listing: Listing,
    refused: BTreeMap<String, Unreadable>,
}

struct Row {
    task: Option<i64>,
    base: String,
    /// The file was there when both sides were the same.
    present: bool,
}

/// Whether a folder brings its tasks along.
pub(crate) fn brings_tasks(root: &Path) -> bool {
    root.join(".shive").join(PROJECT).is_file()
}

impl Store {
    /// Makes the board and the folder of a project the same. Cheap when nothing has changed.
    pub fn sync(&mut self, project: i64) -> Result<Synced> {
        let found = self
            .db
            .prepare_cached("SELECT root, shared FROM project WHERE id = ? AND deleted_at IS NULL")?
            .query_row([project], |r| Ok((PathBuf::from(r.get::<_, String>(0)?), r.get::<_, Option<bool>>(1)?)))
            .optional()?;
        let Some((root, shared)) = found else { return Ok(Synced::default()) };
        if shared == Some(false) || shared.is_none() && !brings_tasks(&root) {
            return Ok(Synced::default());
        }
        let done = |folder| Ok(Synced { folder, ..Synced::default() });
        let dir = root.join(".shive");
        let Ok(listing) = list(&dir) else { return done(Folder::Same) };
        let seen = self.seen.remove(&project).unwrap_or_default();
        if seen.listing == listing && seen.board == (self.version()?, self.db.total_changes()) {
            let refused = seen.refused.clone();
            self.seen.insert(project, seen);
            return Ok(Synced { folder: Folder::Same, changed: false, refused });
        }

        let (synced, now) = join(self.write()?, project, &root, seen)?;
        if let Some(mut now) = now {
            now.board.1 = self.db.total_changes();
            self.seen.insert(project, now);
        }
        Ok(synced)
    }

    /// Starts or stops keeping the tasks in the project folder. Stopping removes the files that
    /// both sides agree on and nothing else; starting again writes them as they were.
    pub fn set_shared(&mut self, project: i64, shared: bool) -> Result<()> {
        if shared {
            self.db.execute("UPDATE project SET shared = 1 WHERE id = ?", [project])?;
            if let Folder::Unwritten(reason) = self.sync(project)?.folder {
                self.db.execute("UPDATE project SET shared = 0 WHERE id = ?", [project])?;
                return Err(Error::Folder(FolderProblem::NotWritten, reason));
            }
            return Ok(());
        }
        self.sync(project)?;
        self.seen.remove(&project);
        let tx = self.write()?;
        let root: String = tx.query_row("SELECT root FROM project WHERE id = ?", [project], |r| r.get(0))?;
        let root = Path::new(&root);
        let dir = root.join(".shive");
        for (path, row) in rows(&tx, project)? {
            let file = dir.join(path);
            if row.present && fs::read_to_string(&file).is_ok_and(|text| text == row.base) {
                let _ = fs::remove_file(file);
            }
        }
        let skill = root.join(".claude").join("skills").join("shive");
        let skills = skill.ancestors().take(3).map(Path::to_path_buf);
        for folder in [dir.join("tasks"), dir.join("areas"), dir].into_iter().chain(skills) {
            // Refused as long as something of somebody else is in it.
            let _ = fs::remove_dir(folder);
        }
        tx.execute("UPDATE file SET present = 0 WHERE project_id = ?", [project])?;
        tx.execute("UPDATE project SET shared = 0 WHERE id = ?", [project])?;
        Ok(tx.commit()?)
    }
}

/// Joins both sides. Also tells what was seen, if they are the same now.
fn join(tx: Transaction, project: i64, root: &Path, seen: Seen) -> Result<(Synced, Option<Seen>)> {
    let done = |folder| Ok((Synced { folder, ..Synced::default() }, None));
    let dir = root.join(".shive");
    // Once more under the lock: another process may just have written.
    let Ok(listing) = list(&dir) else { return done(Folder::Same) };
    let version = tx.query_row("PRAGMA data_version", [], |r| r.get(0))?;
    let rows = rows(&tx, project)?;
    if !listing.contains_key(PROJECT) && (!root.is_dir() || rows.get(PROJECT).is_some_and(|row| row.present)) {
        return done(Folder::Gone);
    }
    let (texts, refused) = Default::default();
    let first = rows.is_empty();
    let mut run = Run { tx, project, dir, listing, seen, rows, texts, refused, first, changed: false };
    if !run.read()? {
        return done(Folder::Same);
    }
    if run.list_without_files() {
        return done(Folder::Gone);
    }
    run.tx.execute("UPDATE project SET shared = 1 WHERE id = ? AND shared IS NOT 1", [project])?;
    run.take()?;
    let failure = run.give()?;
    let Run { tx, listing, refused, changed, .. } = run;
    tx.commit()?;
    Ok(match failure {
        Some(reason) => (Synced { folder: Folder::Unwritten(reason), changed, refused }, None),
        None => (
            Synced { folder: Folder::Same, changed, refused: refused.clone() },
            Some(Seen { board: (version, 0), listing, refused }),
        ),
    })
}

/// One comparison of both sides, under the write lock of the board.
struct Run<'a> {
    tx: Transaction<'a>,
    project: i64,
    dir: PathBuf,
    listing: Listing,
    seen: Seen,
    rows: BTreeMap<String, Row>,
    /// The files as they are now, except those in `refused`.
    texts: BTreeMap<String, String>,
    refused: BTreeMap<String, Unreadable>,
    /// The board has never seen this folder.
    first: bool,
    changed: bool,
}

impl Run<'_> {
    /// Reads what may have changed. `false` when this is not the time for it: a file is locked,
    /// or somebody is just replacing the files.
    fn read(&mut self) -> Result<bool> {
        for (path, stamp) in &self.listing {
            let known = self.seen.listing.get(path) == Some(stamp);
            if let Some(why) = self.seen.refused.get(path).filter(|_| known) {
                self.refused.insert(path.clone(), *why);
                continue;
            }
            if let Some(row) = self.rows.get(path).filter(|row| known && row.present) {
                self.texts.insert(path.clone(), row.base.clone());
                continue;
            }
            match fs::read_to_string(self.dir.join(path)) {
                // Git makes an empty file first.
                Ok(text) if text.trim().is_empty() && quiet(stamp.1) => {
                    self.refused.insert(path.clone(), Unreadable::NoText);
                }
                Ok(text) if text.trim().is_empty() => return Ok(false),
                Ok(text) if in_conflict(&text) => {
                    self.refused.insert(path.clone(), Unreadable::Conflict);
                }
                Ok(text) => {
                    self.texts.insert(path.clone(), text);
                }
                Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                    self.refused.insert(path.clone(), Unreadable::NoText);
                }
                Err(_) => return Ok(false),
            }
        }
        let gone =
            self.rows.iter().any(|(path, row)| row.present && !is_guide(path) && !self.listing.contains_key(path));
        let coming = self.contents().iter().any(|entry| !self.listing.contains_key(&entry.path));
        Ok(!(gone || coming) || settled(&self.dir))
    }

    fn contents(&self) -> Vec<Entry> {
        self.texts.get(PROJECT).map(|text| ProjectText::read(text).0.tasks).unwrap_or_default()
    }

    /// Only part of the folder is there: tasks are listed, but no file of a task exists.
    fn list_without_files(&self) -> bool {
        let is_task = |path: &str| path.starts_with("tasks/");
        self.rows.iter().any(|(path, row)| is_task(path) && row.present)
            && !self.listing.keys().any(|path| is_task(path))
            && !self.contents().is_empty()
    }

    // From the files to the board

    fn take(&mut self) -> Result<()> {
        self.take_tasks()?;
        self.take_digests()?;
        self.take_project()
    }

    fn take_tasks(&mut self) -> Result<()> {
        let board = tasks(&self.tx, self.project)?;
        for path in self.missing("tasks/") {
            let row = &self.rows[&path];
            let same = row.task.and_then(|id| board.get(&id)).is_some_and(|t| *t == TaskText::read(&row.base).0);
            if let Some(id) = row.task.filter(|_| same) {
                self.tx.execute("UPDATE task SET deleted_at = unixepoch() WHERE id = ?", [id])?;
                self.changed = true;
            }
            self.absent(&path)?;
        }
        let order = self.contents();
        let place_of = |path: &String| order.iter().position(|e| e.path == *path).unwrap_or(usize::MAX);
        let mut paths = self.news("tasks/");
        // A task without a number must not take the one of a file.
        let highest = self.listing.keys().filter_map(|path| number_of(path)).max().unwrap_or(0);
        self.tx.execute("UPDATE project SET numbers = max(numbers, ?) WHERE id = ?", [highest, self.project])?;
        paths.sort_by_key(place_of);
        for path in paths {
            let text = self.texts[&path].clone();
            let row = self.rows.get(&path);
            let file = match row {
                Some(row) => TaskText::read(&text::complete(&text, &row.base)).0,
                None => TaskText::read(&text).0,
            };
            let base = row.map(|row| TaskText::read(&row.base).0);
            let known = row.and_then(|row| row.task);
            let id = match known {
                Some(id) => {
                    self.tx
                        .execute("UPDATE task SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL", [id])?;
                    id
                }
                None => self.add_task(&path)?,
            };
            let on_board = known.and_then(|id| tasks_where(&self.tx, self.project, Some(id)).ok()?.remove(&id));
            let (mut merged, lost) = match &on_board {
                Some(board) => merge(base.as_ref(), &file, board),
                None => (file, Vec::new()),
            };
            if !self.first {
                keep_rules(&mut merged, on_board.as_ref());
            }
            if on_board.as_ref() != Some(&merged) {
                self.store_task(id, on_board.as_ref(), &merged)?;
                if !self.first {
                    // One that is still to be announced as new stays new.
                    let how = if known.is_some() { 1 } else { 2 };
                    self.tx.execute("UPDATE task SET outside = iif(outside = 2, 2, ?) WHERE id = ?", [how, id])?;
                }
            }
            for (part, text) in lost {
                self.keep(Some(id), part, &text)?;
            }
            self.changed = true;
            let path = if known.is_none() { self.numbered(path, id) } else { path };
            self.agree(&path, Some(id), &text)?;
        }
        Ok(())
    }

    /// Names a new file after its task, unless its name is a number already.
    fn numbered(&mut self, path: String, id: i64) -> String {
        let name = path.trim_start_matches("tasks/").trim_end_matches(".md");
        // `12-2` is what `free` makes of a number that is taken.
        if name.splitn(2, '-').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())) {
            return path;
        }
        let Some(new) = self.number(id).map(|number| self.free("tasks", &number.to_string())) else { return path };
        if fs::rename(self.dir.join(&path), self.dir.join(&new)).is_err() {
            return path;
        }
        let stamp = self.listing.remove(&path).expect("the file was listed");
        self.listing.insert(new.clone(), stamp);
        let text = self.texts.remove(&path).expect("the file was read");
        self.texts.insert(new.clone(), text);
        new
    }

    /// A task gets the number of its file unless another one of the project has it already.
    fn add_task(&self, path: &str) -> Result<i64> {
        self.tx.execute(
            "INSERT INTO task (project_id, number, title, area) \
             VALUES (?1, (SELECT ?2 WHERE NOT EXISTS (SELECT 1 FROM task WHERE project_id = ?1 AND number = ?2)), '', '')",
            params![self.project, number_of(path)],
        )?;
        Ok(self.tx.last_insert_rowid())
    }

    fn number(&self, id: i64) -> Option<i64> {
        self.tx.query_row("SELECT number FROM task WHERE id = ?", [id], |r| r.get(0)).ok()
    }

    fn store_task(&self, id: i64, before: Option<&TaskText>, task: &TaskText) -> Result<()> {
        if before.is_none_or(|before| before.status != task.status) {
            place(&self.tx, id, task.status, Spot::Natural)?;
        }
        self.tx.execute(
            "UPDATE task SET title = ?2, area = ?3, priority = ?4, unsure = ?5, remember = ?6, \
             digested = ?7, body = ?8, summary = ?9, files = ?10, \
             done_at = iif(status = 'done', coalesce(unixepoch(?11), done_at, unixepoch()), NULL), \
             archived_at = iif(status = 'done', unixepoch(?12), NULL) WHERE id = ?1",
            params![
                id,
                task.title,
                task.area,
                task.priority.number(),
                task.unsure,
                task.remember,
                task.digested,
                task.body,
                task.summary,
                task.files,
                task.done,
                task.archived
            ],
        )?;
        remember_area(&self.tx, self.project, &task.area)?;
        if before.map(|b| &b.notes) != Some(&task.notes) {
            self.store_notes(Some(id), &task.notes)?;
        }
        if before.map(|b| &b.questions) != Some(&task.questions) {
            self.store_questions(id, &task.questions)?;
        }
        Ok(())
    }

    /// Notes that stay keep their identity, because the owner may just be reading them.
    fn store_notes(&self, task: Option<i64>, notes: &[NoteText]) -> Result<()> {
        let mut old: Vec<(i64, NoteText)> = self
            .tx
            .prepare_cached(
                "SELECT id, author, body FROM note WHERE project_id = ? AND task_id IS ? AND deleted_at IS NULL \
                 ORDER BY ifnull(position, id), id",
            )?
            .query_map(params![self.project, task], |r| Ok((r.get(0)?, note(r.get(1)?, r.get(2)?))))?
            .collect::<rusqlite::Result<_>>()?;
        for (position, note) in notes.iter().enumerate() {
            let id = match old.iter().position(|(_, known)| known == note) {
                Some(at) => old.remove(at).0,
                None => {
                    insert_note(&self.tx, self.project, task, note.author, &note.body)?;
                    self.tx.last_insert_rowid()
                }
            };
            self.tx.execute("UPDATE note SET position = ? WHERE id = ?", params![position as i64 + 1, id])?;
        }
        for (id, _) in old {
            self.tx.execute("UPDATE note SET deleted_at = unixepoch() WHERE id = ?", [id])?;
        }
        Ok(())
    }

    fn store_questions(&self, task: i64, questions: &[QuestionText]) -> Result<()> {
        let mut old: Vec<(i64, String)> = self
            .tx
            .prepare_cached("SELECT id, body FROM question WHERE task_id = ? ORDER BY id")?
            .query_map([task], |r| Ok((r.get(0)?, plain(&r.get::<_, String>(1)?))))?
            .collect::<rusqlite::Result<_>>()?;
        for question in questions {
            let known = old.iter().position(|(_, body)| *body == question.body).map(|at| old.remove(at).0);
            self.tx.execute(
                "INSERT INTO question (id, task_id, body, options, answer) VALUES (?, ?, ?, ?, ?) \
                 ON CONFLICT DO UPDATE SET options = excluded.options, answer = excluded.answer",
                params![known, task, question.body, question.options.join("\n"), question.answer],
            )?;
        }
        for (id, _) in old {
            self.tx.execute("DELETE FROM question WHERE id = ?", [id])?;
        }
        Ok(())
    }

    fn take_digests(&mut self) -> Result<()> {
        let board = digests(&self.tx, self.project)?;
        let forget = "DELETE FROM digest WHERE project_id = ? AND area = ?";
        for path in self.missing("areas/") {
            let base = DigestText::read(&self.rows[&path].base);
            if board.get(&base.area) == Some(&base.body) {
                self.tx.execute(forget, params![self.project, base.area])?;
                self.changed = true;
            }
            self.absent(&path)?;
        }
        for path in self.news("areas/") {
            let text = self.texts[&path].clone();
            let file = digest(&path, &text);
            let base = self.rows.get(&path).map(|row| digest(&path, &row.base));
            if let Some(base) =
                base.as_ref().filter(|base| base.area != file.area && board.get(&base.area) == Some(&base.body))
            {
                self.tx.execute(forget, params![self.project, base.area])?;
            }
            let on_board = board.get(&file.area);
            let base = base.filter(|base| base.area == file.area).map(|base| base.body);
            let (body, lost) = match on_board {
                Some(board) => pick(base.as_ref(), &file.body, board),
                None => (file.body, false),
            };
            if lost {
                self.keep(None, &format!("digest of \"{}\"", file.area), &board[&file.area])?;
            }
            if !body.is_empty() && on_board != Some(&body) {
                self.tx.execute(
                    "REPLACE INTO digest (project_id, area, body) VALUES (?, ?, ?)",
                    params![self.project, file.area, body],
                )?;
                remember_area(&self.tx, self.project, &file.area)?;
            }
            self.changed = true;
            self.agree(&path, None, &text)?;
        }
        Ok(())
    }

    fn take_project(&mut self) -> Result<()> {
        if self.news(PROJECT).is_empty() {
            return Ok(());
        }
        let text = self.texts[PROJECT].clone();
        let (file, _) = ProjectText::read(&text);
        let base = self.rows.get(PROJECT).map(|row| ProjectText::read(&row.base).0);
        let board = self.project_text()?;
        let base = base.as_ref();
        let name = pick(base.map(|b| &b.name), &file.name, &board.name).0;
        let (overview, lost) = pick(base.map(|b| &b.overview), &file.overview, &board.overview);
        if lost {
            self.keep(None, "overview", &board.overview)?;
        }
        self.tx.execute(
            "UPDATE project SET name = iif(?2 = '', name, ?2), overview = ?3 WHERE id = ?1",
            params![self.project, name, overview],
        )?;
        let notes =
            merge_list(base.map(|b| &b.notes[..]), &file.notes, &board.notes, PartialEq::eq, |_, f, _| f.clone());
        if notes != board.notes {
            // After `keep`, whose note is not in the list yet.
            let mut notes = notes;
            notes.extend(self.project_text()?.notes.into_iter().filter(|n| !board.notes.contains(n)));
            self.store_notes(None, &notes)?;
        }
        let areas =
            merge_list(base.map(|b| &b.areas[..]), &file.areas, &board.areas, PartialEq::eq, |_, f, _| f.clone());
        for area in board.areas.iter().filter(|a| !areas.contains(a)) {
            self.tx.execute("DELETE FROM area WHERE project_id = ? AND name = ?", params![self.project, area])?;
        }
        for area in &areas {
            remember_area(&self.tx, self.project, area)?;
        }
        let paths = |project: &ProjectText| project.tasks.iter().map(|e| e.path.clone()).collect::<Vec<_>>();
        let order = paths(&file);
        if base.map(paths).as_ref() != Some(&order) {
            self.sort_tasks(&order)?;
        }
        self.changed = true;
        self.agree(PROJECT, None, &text)
    }

    /// Puts the cards of every column into the order of the list, those not in it at the end.
    fn sort_tasks(&self, order: &[String]) -> Result<()> {
        let place_of = |id: i64| {
            let path = self.rows.iter().find(|(_, row)| row.task == Some(id)).map(|(path, _)| path);
            order.iter().position(|other| Some(other) == path)
        };
        for status in Status::ALL {
            arrange(&self.tx, self.project, status, place_of)?;
        }
        Ok(())
    }

    /// Keeps a text of the board that the folder has replaced, so that nothing is lost.
    fn keep(&self, task: Option<i64>, part: &str, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let body = format!("The folder has another {part} now. The board had this one:\n\n{text}");
        insert_note(&self.tx, self.project, task, Author::Agent, &body)
    }

    /// Files of a folder that are new, came back, or are not what both sides agreed on.
    fn news(&self, prefix: &str) -> Vec<String> {
        let changed = |(path, text): &(&String, &String)| {
            path.starts_with(prefix) && self.rows.get(*path).is_none_or(|row| !row.present || row.base != **text)
        };
        self.texts.iter().filter(changed).map(|(path, _)| path.clone()).collect()
    }

    fn missing(&self, prefix: &str) -> Vec<String> {
        let gone = |(path, row): &(&String, &Row)| {
            path.starts_with(prefix) && row.present && !self.listing.contains_key(*path)
        };
        self.rows.iter().filter(gone).map(|(path, _)| path.clone()).collect()
    }

    // From the board to the files

    /// Writes what the files do not say yet. Returns why that did not work.
    fn give(&mut self) -> Result<Option<String>> {
        let tasks = tasks(&self.tx, self.project)?;
        let digests = digests(&self.tx, self.project)?;
        let paths: BTreeMap<i64, String> =
            self.rows.iter().filter_map(|(path, row)| Some((row.task?, path.clone()))).collect();
        for (id, task) in &tasks {
            let named = || self.free("tasks", &self.number(*id).unwrap_or(*id).to_string());
            let path = paths.get(id).cloned().unwrap_or_else(named);
            let (old, unknown) = TaskText::read(self.old(&path));
            if self.texts.contains_key(&path) && old == *task {
                continue;
            }
            if let Some(reason) = self.write(&path, Some(*id), &task.write(&unknown))? {
                return Ok(Some(reason));
            }
        }
        for (area, body) in &digests {
            let known = self.rows.iter().find(|(path, row)| {
                path.starts_with("areas/") && !self.refused.contains_key(*path) && digest(path, &row.base).area == *area
            });
            let path = known.map(|(path, _)| path.clone());
            let path = path.unwrap_or_else(|| self.free("areas", area));
            let text = DigestText { area: area.clone(), body: body.clone() };
            if self.texts.get(&path).is_some_and(|old| digest(&path, old) == text) {
                continue;
            }
            if let Some(reason) = self.write(&path, None, &text.write())? {
                return Ok(Some(reason));
            }
        }
        let left: Vec<String> = self.texts.keys().filter(|path| *path != PROJECT && !is_guide(path)).cloned().collect();
        for path in left {
            let wanted = match self.rows.get(&path) {
                Some(Row { task: Some(id), .. }) => tasks.contains_key(id),
                Some(row) if path.starts_with("areas/") => digests.contains_key(&digest(&path, &row.base).area),
                _ => false,
            };
            if wanted {
                continue;
            }
            match fs::remove_file(self.dir.join(&path)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Ok(Some(e.to_string())),
                _ => self.absent(&path)?,
            }
            self.listing.remove(&path);
        }
        let guide = plain(GUIDE);
        let readme = &guide[guide.find(GUIDE_TITLE).expect("the guide has its title")..];
        for (path, text) in [(README, readme), (SKILL, &guide)] {
            match self.texts.get(path) {
                Some(old) if plain(old) == text => self.agree(path, None, &old.clone())?,
                Some(old) if !old.contains(GUIDE_TITLE) => {}
                _ => {
                    if let Some(reason) = self.write(path, None, &format!("{text}\n"))? {
                        return Ok(Some(reason));
                    }
                }
            }
        }
        if self.refused.contains_key(PROJECT) {
            return Ok(None);
        }
        let project = self.project_text()?;
        let (old, unknown) = ProjectText::read(self.old(PROJECT));
        if self.texts.contains_key(PROJECT) && old == project {
            return Ok(None);
        }
        self.write(PROJECT, None, &project.write(&unknown))
    }

    /// The file as it is, or as it was last.
    fn old(&self, path: &str) -> &str {
        self.texts.get(path).or(self.rows.get(path).map(|row| &row.base)).map_or("", String::as_str)
    }

    /// A name that Windows allows and no other file has.
    fn free(&self, folder: &str, name: &str) -> String {
        let name: String = name.chars().map(|c| if is_file_name(&format!("a{c}a")) { c } else { '-' }).collect();
        let name = if is_file_name(&name) { name } else { format!("{}-", name.trim_end_matches('.')) };
        let taken = |path: &String| self.rows.contains_key(path) || self.listing.contains_key(path);
        let names = std::iter::once(String::new()).chain((2..).map(|n| format!("-{n}")));
        names.map(|n| format!("{folder}/{name}{n}.md")).find(|path| !taken(path)).expect("numbers never end")
    }

    /// Replaces a file in one step, so that nobody ever reads half of it.
    fn write(&mut self, path: &str, task: Option<i64>, text: &str) -> Result<Option<String>> {
        if self.refused.contains_key(path) {
            return Ok(None);
        }
        let old = self.texts.get(path);
        let text = if old.is_some_and(|old| old.contains("\r\n")) { text.replace('\n', "\r\n") } else { text.into() };
        if old == Some(&text) {
            return Ok(None);
        }
        let file = self.dir.join(path);
        let replace = || {
            fs::create_dir_all(file.parent().expect("a file in .shive"))?;
            let new = self.dir.join("shive.tmp");
            fs::write(&new, &text)?;
            let stamp = stamp(&fs::metadata(&new)?)?;
            fs::rename(&new, &file).inspect_err(|_| drop(fs::remove_file(&new)))?;
            Ok::<_, io::Error>(stamp)
        };
        match replace() {
            Ok(stamp) => {
                self.listing.insert(path.into(), stamp);
                self.agree(path, task, &text)?;
                Ok(None)
            }
            Err(e) => Ok(Some(e.to_string())),
        }
    }

    // What both sides agreed on

    fn agree(&mut self, path: &str, task: Option<i64>, text: &str) -> Result<()> {
        self.tx
            .prepare_cached("REPLACE INTO file (project_id, path, task_id, base, present) VALUES (?, ?, ?, ?, 1)")?
            .execute(params![self.project, path, task, text])?;
        self.rows.insert(path.into(), Row { task, base: text.into(), present: true });
        Ok(())
    }

    fn absent(&mut self, path: &str) -> Result<()> {
        self.tx
            .execute("UPDATE file SET present = 0 WHERE project_id = ? AND path = ?", params![self.project, path])?;
        self.rows.entry(path.into()).and_modify(|row| row.present = false);
        Ok(())
    }

    fn project_text(&self) -> Result<ProjectText> {
        let (name, overview): (String, String) =
            self.tx.query_row("SELECT name, overview FROM project WHERE id = ?", [self.project], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
        let notes = self
            .tx
            .prepare_cached(
                "SELECT author, body FROM note WHERE project_id = ? AND task_id IS NULL AND deleted_at IS NULL \
                 ORDER BY ifnull(position, id), id",
            )?
            .query_map([self.project], |r| Ok(note(r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let shown = tasks(&self.tx, self.project)?;
        let mut order: Vec<i64> = self
            .tx
            .prepare_cached("SELECT id FROM task WHERE project_id = ? ORDER BY position, id")?
            .query_map([self.project], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        order.retain(|id| shown.get(id).is_some_and(|task| task.archived.is_empty()));
        order.sort_by_key(|id| Status::ALL.iter().position(|s| *s == shown[id].status));
        let paths: BTreeMap<i64, &String> =
            self.rows.iter().filter_map(|(path, row)| Some((row.task?, path))).collect();
        let entry = |id: &i64| {
            let task = &shown[id];
            Some(Entry {
                path: (*paths.get(id)?).clone(),
                title: task.title.clone(),
                column: text::column(task.status).into(),
            })
        };
        Ok(ProjectText {
            name,
            overview: plain(&overview),
            notes,
            areas: area_names(&self.tx, self.project)?,
            tasks: order.iter().filter_map(entry).collect(),
        })
    }
}

// Both sides together

/// The value both sides get, and whether a text of the board is replaced by it for good.
fn pick<T: Clone + PartialEq>(base: Option<&T>, file: &T, board: &T) -> (T, bool) {
    if base == Some(file) || file == board { (board.clone(), false) } else { (file.clone(), base != Some(board)) }
}

/// Joins two lists. An item that one side has removed is gone, unless the other has changed it.
fn merge_list<T: Clone + PartialEq>(
    base: Option<&[T]>,
    file: &[T],
    board: &[T],
    same: impl Fn(&T, &T) -> bool,
    join: impl Fn(Option<&T>, &T, &T) -> T,
) -> Vec<T> {
    if base == Some(file) {
        return board.to_vec();
    }
    let base = base.unwrap_or_default();
    let find = |list: &'_ [T], item: &T| list.iter().position(|other| same(other, item));
    let mut merged = Vec::new();
    for item in file {
        let before = find(base, item).map(|at| &base[at]);
        match find(board, item) {
            Some(at) => merged.push(join(before, item, &board[at])),
            None if before == Some(item) => {}
            None => merged.push(item.clone()),
        }
    }
    for item in board {
        let unchanged = find(base, item).is_some_and(|at| base[at] == *item);
        if find(file, item).is_none() && !unchanged {
            merged.push(item.clone());
        }
    }
    merged
}

/// The task as both sides want it, and the texts of the board that had to give way.
fn merge(base: Option<&TaskText>, file: &TaskText, board: &TaskText) -> (TaskText, Vec<(&'static str, String)>) {
    let mut lost = Vec::new();
    let mut long = |part, base: Option<&String>, file: &String, board: &String| {
        let (text, replaced) = pick(base, file, board);
        if replaced {
            lost.push((part, board.clone()));
        }
        text
    };
    let title = long("title", base.map(|b| &b.title), &file.title, &board.title);
    let body = long("description", base.map(|b| &b.body), &file.body, &board.body);
    let summary = long("outcome", base.map(|b| &b.summary), &file.summary, &board.summary);
    let answers = |base: Option<&QuestionText>, file: &QuestionText, board: &QuestionText| QuestionText {
        body: file.body.clone(),
        options: pick(base.map(|b| &b.options), &file.options, &board.options).0,
        answer: pick(base.map(|b| &b.answer), &file.answer, &board.answer).0,
    };
    macro_rules! field {
        ($name:ident) => {
            pick(base.map(|b| &b.$name), &file.$name, &board.$name).0
        };
    }
    let merged = TaskText {
        title,
        status: field!(status),
        area: field!(area),
        priority: field!(priority),
        unsure: field!(unsure),
        remember: field!(remember),
        digested: field!(digested),
        done: field!(done),
        archived: field!(archived),
        body,
        summary,
        files: field!(files),
        questions: merge_list(
            base.map(|b| &b.questions[..]),
            &file.questions,
            &board.questions,
            |a, b| a.body == b.body,
            answers,
        ),
        notes: merge_list(base.map(|b| &b.notes[..]), &file.notes, &board.notes, PartialEq::eq, |_, f, _| f.clone()),
    };
    (merged, lost)
}

/// A file may say anything, but only the owner accepts tasks, and there has to be something to
/// review. `before` is the task on this board, if it was there.
fn keep_rules(task: &mut TaskText, before: Option<&TaskText>) {
    let status = before.map(|task| task.status);
    let asks = |task: &TaskText| task.questions.iter().any(|q| q.answer.is_empty());
    let asks_now = asks(task) && !before.is_some_and(asks);
    if task.status == Status::Done && !matches!(status, Some(Status::Review | Status::Done)) {
        task.status = Status::Review;
        task.done.clear();
        task.archived.clear();
    }
    if asks_now && task.status != Status::Done {
        task.status = Status::Review;
        task.unsure = false;
    }
    if task.status == Status::Review && status != Some(Status::Review) && task.summary.is_empty() && !asks(task) {
        task.status = Status::Doing;
    }
}

// The board as texts

fn note(author: String, body: String) -> NoteText {
    NoteText { author: if author == "owner" { Author::Owner } else { Author::Agent }, body: plain(&body) }
}

fn tasks(tx: &Transaction, project: i64) -> Result<BTreeMap<i64, TaskText>> {
    tasks_where(tx, project, None)
}

/// The tasks of a project, or one of them. A draft in which nothing was written is no task yet.
fn tasks_where(tx: &Transaction, project: i64, only: Option<i64>) -> Result<BTreeMap<i64, TaskText>> {
    let mut tasks = BTreeMap::new();
    let mut query = tx.prepare_cached(
        "SELECT id, title, status, area, priority, unsure, remember, digested, \
         ifnull(strftime('%Y-%m-%dT%H:%M:%SZ', done_at, 'unixepoch'), ''), \
         ifnull(strftime('%Y-%m-%dT%H:%M:%SZ', archived_at, 'unixepoch'), ''), body, summary, files \
         FROM task WHERE project_id = ?1 AND deleted_at IS NULL AND id = ifnull(?2, id)",
    )?;
    let mut rows = query.query(params![project, only])?;
    while let Some(r) = rows.next()? {
        let status = Status::parse(&r.get::<_, String>(2)?);
        let done = status == Status::Done;
        let task = TaskText {
            title: plain(&r.get::<_, String>(1)?),
            status,
            area: r.get(3)?,
            priority: Priority::from_number(r.get(4)?),
            unsure: r.get(5)?,
            remember: r.get(6)?,
            digested: r.get(7)?,
            done: if done { r.get(8)? } else { String::new() },
            archived: if done { r.get(9)? } else { String::new() },
            body: plain(&r.get::<_, String>(10)?),
            summary: plain(&r.get::<_, String>(11)?),
            files: plain(&r.get::<_, String>(12)?),
            questions: Vec::new(),
            notes: Vec::new(),
        };
        tasks.insert(r.get::<_, i64>(0)?, task);
    }
    let mut query = tx.prepare_cached(
        "SELECT task_id, author, body FROM note WHERE project_id = ?1 AND task_id IS NOT NULL AND deleted_at IS NULL \
         AND task_id = ifnull(?2, task_id) ORDER BY ifnull(position, id), id",
    )?;
    let mut rows = query.query(params![project, only])?;
    while let Some(r) = rows.next()? {
        if let Some(task) = tasks.get_mut(&r.get(0)?) {
            task.notes.push(note(r.get(1)?, r.get(2)?));
        }
    }
    let mut query = tx.prepare_cached(
        "SELECT q.task_id, q.body, q.options, q.answer FROM question q JOIN task t ON t.id = q.task_id \
         WHERE t.project_id = ?1 AND t.id = ifnull(?2, t.id) ORDER BY q.id",
    )?;
    let mut rows = query.query(params![project, only])?;
    while let Some(r) = rows.next()? {
        if let Some(task) = tasks.get_mut(&r.get(0)?) {
            task.questions.push(QuestionText {
                body: plain(&r.get::<_, String>(1)?),
                options: r.get::<_, String>(2)?.lines().map(str::to_owned).collect(),
                answer: plain(&r.get::<_, String>(3)?),
            });
        }
    }
    tasks.retain(|_, task| !(task.title.is_empty() && task.body.is_empty() && task.notes.is_empty()));
    Ok(tasks)
}

fn digests(tx: &Transaction, project: i64) -> Result<BTreeMap<String, String>> {
    let mut query = tx.prepare_cached("SELECT area, body FROM digest WHERE project_id = ?")?;
    let rows = query.query_map([project], |r| Ok((r.get(0)?, plain(&r.get::<_, String>(1)?))))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn rows(tx: &Transaction, project: i64) -> Result<BTreeMap<String, Row>> {
    let mut query = tx.prepare_cached("SELECT path, task_id, base, present FROM file WHERE project_id = ?")?;
    let rows = query
        .query_map([project], |r| Ok((r.get(0)?, Row { task: r.get(1)?, base: r.get(2)?, present: r.get(3)? })))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

// The files

fn is_guide(path: &str) -> bool {
    path == README || path == SKILL
}

/// The number that the name of a file gives to a task.
fn number_of(path: &str) -> Option<i64> {
    let name = path.strip_prefix("tasks/")?.trim_end_matches(".md");
    name.parse().ok().filter(|number| (1..1_000_000).contains(number))
}

/// Without a heading the area is the name of the file.
fn digest(path: &str, text: &str) -> DigestText {
    let mut digest = DigestText::read(text);
    if digest.area.is_empty() {
        digest.area = area_name(path.trim_start_matches("areas/").trim_end_matches(".md"));
    }
    digest
}

fn list(dir: &Path) -> io::Result<Listing> {
    let mut listing = Listing::new();
    for name in [PROJECT, README, SKILL] {
        match fs::metadata(dir.join(name)) {
            Ok(file) => drop(listing.insert(name.into(), stamp(&file)?)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    for folder in ["areas", "tasks"] {
        let entries = match fs::read_dir(dir.join(folder)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            if let Some(name) = name.to_str().filter(|name| name.ends_with(".md")) {
                let file = entry.metadata()?;
                if file.is_file() {
                    listing.insert(format!("{folder}/{name}"), stamp(&file)?);
                }
            }
        }
    }
    Ok(listing)
}

fn stamp(file: &fs::Metadata) -> io::Result<(u64, SystemTime)> {
    Ok((file.len(), file.modified()?))
}

/// Whether no file has come or gone for a while.
fn settled(dir: &Path) -> bool {
    let folders = [dir.to_path_buf(), dir.join("areas"), dir.join("tasks")];
    folders.iter().all(|folder| fs::metadata(folder).and_then(|f| f.modified()).is_ok_and(quiet) || !folder.exists())
}

fn quiet(since: SystemTime) -> bool {
    // A time in the future comes from another clock and tells nothing.
    since.elapsed().map_or(true, |age| age >= SETTLED)
}

/// Git could not join two versions and left both in the file.
fn in_conflict(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("<<<<<<< ")) && text.lines().any(|l| l.starts_with(">>>>>>> "))
}
