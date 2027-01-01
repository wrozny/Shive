use rusqlite::{Connection, TransactionBehavior};

/// Each entry upgrades the board by one version. Entries only ever add tables or columns,
/// so an older Shive can keep working on a board that a newer one has upgraded.
const MIGRATIONS: &[&str] = &[
    "
    CREATE TABLE project (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        root TEXT NOT NULL COLLATE NOCASE,
        overview TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL DEFAULT (unixepoch()),
        opened_at INTEGER NOT NULL DEFAULT 0,
        deleted_at INTEGER
    );
    CREATE TABLE task (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        title TEXT NOT NULL,
        body TEXT NOT NULL DEFAULT '',
        area TEXT NOT NULL,
        status TEXT NOT NULL DEFAULT 'todo',
        position INTEGER NOT NULL DEFAULT 0,
        summary TEXT NOT NULL DEFAULT '',
        files TEXT NOT NULL DEFAULT '',
        digested INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL DEFAULT (unixepoch()),
        deleted_at INTEGER
    );
    CREATE INDEX task_board ON task(project_id, status, position);
    CREATE TABLE note (
        id INTEGER PRIMARY KEY,
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        task_id INTEGER REFERENCES task(id) ON DELETE CASCADE,
        author TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL DEFAULT (unixepoch()),
        deleted_at INTEGER
    );
    CREATE INDEX note_place ON note(project_id, task_id);
    CREATE INDEX note_task ON note(task_id);
    CREATE TABLE digest (
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        area TEXT NOT NULL,
        body TEXT NOT NULL,
        PRIMARY KEY (project_id, area)
    ) WITHOUT ROWID;
",
    "
    CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
",
    "
    ALTER TABLE task ADD COLUMN priority INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE task ADD COLUMN unsure INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE task ADD COLUMN remember INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE question (
        id INTEGER PRIMARY KEY,
        task_id INTEGER NOT NULL REFERENCES task(id) ON DELETE CASCADE,
        body TEXT NOT NULL,
        options TEXT NOT NULL,
        answer TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL DEFAULT (unixepoch())
    );
    CREATE INDEX question_task ON question(task_id);
",
    "
    CREATE TABLE area (
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        name TEXT NOT NULL,
        PRIMARY KEY (project_id, name)
    ) WITHOUT ROWID;
    INSERT INTO area SELECT project_id, area FROM task WHERE deleted_at IS NULL
        UNION SELECT project_id, area FROM digest;
",
    "
    ALTER TABLE project ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
",
    "
    ALTER TABLE task ADD COLUMN done_at INTEGER;
    ALTER TABLE task ADD COLUMN archived_at INTEGER;
    UPDATE task SET done_at = unixepoch() WHERE status = 'done';
",
    "
    ALTER TABLE note ADD COLUMN position INTEGER;
",
    "
    ALTER TABLE task ADD COLUMN handed INTEGER NOT NULL DEFAULT 1;
    UPDATE task SET handed = 0 WHERE title = '';
",
    // The queue used to be sorted by priority. Its cards stay where they were seen last.
    "
    UPDATE task SET position = queue.place FROM (
        SELECT id, row_number() OVER (PARTITION BY project_id ORDER BY priority DESC, position, id) AS place
        FROM task WHERE status NOT IN ('doing', 'review', 'done')
    ) AS queue WHERE queue.id = task.id;
",
    "
    ALTER TABLE task ADD COLUMN worktree TEXT NOT NULL DEFAULT '';
",
    // `shared` is unknown until the project folder brings tasks along or the owner decides.
    // `base` is the text on which a file and the board agreed last.
    "
    ALTER TABLE project ADD COLUMN shared INTEGER;
    CREATE TABLE file (
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        path TEXT NOT NULL,
        task_id INTEGER REFERENCES task(id) ON DELETE SET NULL,
        base TEXT NOT NULL,
        present INTEGER NOT NULL,
        PRIMARY KEY (project_id, path)
    ) WITHOUT ROWID;
    CREATE INDEX file_task ON file(task_id);
",
    // What files did to a task the owner has not opened since: 1 changed it, 2 added it, and 3
    // when the owner was told about it.
    "
    ALTER TABLE task ADD COLUMN outside INTEGER NOT NULL DEFAULT 0;
",
    // Every project counts its tasks from 1. Those that are there keep their numbers, because texts,
    // commits and files name them. The trigger also serves an older Shive, which adds tasks without
    // a number. `numbers` is the highest one ever given, so that none is used twice.
    // Nobody hands tasks over any more; an older Shive would go on hiding those that were not.
    "
    ALTER TABLE project ADD COLUMN numbers INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE task ADD COLUMN number INTEGER;
    UPDATE task SET number = id, handed = 1;
    UPDATE project SET numbers = ifnull((SELECT max(number) FROM task WHERE project_id = project.id), 0);
    CREATE UNIQUE INDEX task_number ON task(project_id, number);
    CREATE TRIGGER task_numbered AFTER INSERT ON task BEGIN
        UPDATE project SET numbers = max(numbers + (new.number IS NULL), ifnull(new.number, 0))
            WHERE id = new.project_id;
        UPDATE task SET number = (SELECT numbers FROM project WHERE id = new.project_id)
            WHERE id = new.id AND number IS NULL;
    END;
",
    // Who has taken a task up, as the process of its server, and what Shive itself has started.
    "
    ALTER TABLE task ADD COLUMN agent TEXT NOT NULL DEFAULT '';
    ALTER TABLE task ADD COLUMN agent_process INTEGER;
    ALTER TABLE task ADD COLUMN agent_began INTEGER;
    ALTER TABLE task ADD COLUMN agent_seen INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE project ADD COLUMN instructions TEXT NOT NULL DEFAULT '';
    CREATE TABLE run (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        project_id INTEGER NOT NULL REFERENCES project(id) ON DELETE CASCADE,
        agent TEXT NOT NULL,
        model TEXT NOT NULL,
        effort TEXT NOT NULL,
        state TEXT NOT NULL DEFAULT 'working',
        words TEXT NOT NULL DEFAULT '',
        process INTEGER,
        began INTEGER,
        created_at INTEGER NOT NULL DEFAULT (unixepoch()),
        ended_at INTEGER
    );
    CREATE INDEX run_project ON run(project_id);
    CREATE TABLE run_task (
        run_id INTEGER NOT NULL REFERENCES run(id) ON DELETE CASCADE,
        task_id INTEGER NOT NULL REFERENCES task(id) ON DELETE CASCADE,
        place INTEGER NOT NULL,
        PRIMARY KEY (run_id, task_id)
    ) WITHOUT ROWID;
    CREATE INDEX run_task_task ON run_task(task_id);
",
];

pub fn upgrade(db: &mut Connection) -> rusqlite::Result<()> {
    let version = |db: &Connection| db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0));
    if version(db)? as usize >= MIGRATIONS.len() {
        return Ok(());
    }
    // Several processes may open a fresh board at once: re-check under the write lock.
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version(&tx)? as usize) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
    }
    tx.commit()
}
