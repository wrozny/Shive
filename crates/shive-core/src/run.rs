//! What the owner has delegated to agents that Shive itself started.

use crate::{Process, Result, Store};
use rusqlite::{Row, params};

/// How many runs of a project are shown.
const SHOWN: i64 = 20;

const RUN: &str = "r.id, r.project_id, r.agent, r.model, r.effort, r.state, r.words, r.process, r.began, \
    ifnull((SELECT group_concat(task_id) FROM (SELECT task_id FROM run_task WHERE run_id = r.id ORDER BY place)), '')";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Working,
    Finished,
    Failed,
    /// By the owner.
    Stopped,
}

impl RunState {
    const ALL: [RunState; 4] = [RunState::Working, RunState::Finished, RunState::Failed, RunState::Stopped];

    fn as_str(self) -> &'static str {
        match self {
            RunState::Working => "working",
            RunState::Finished => "finished",
            RunState::Failed => "failed",
            RunState::Stopped => "stopped",
        }
    }
}

/// One conversation that Shive has started.
#[derive(Clone, Debug)]
pub struct Run {
    pub id: i64,
    pub project_id: i64,
    /// The program, by the name of its command.
    pub agent: String,
    /// The model as people call it.
    pub model: String,
    /// Empty for the one the model takes by itself.
    pub effort: String,
    /// What identifies its tasks, in the order in which they are to be done.
    pub tasks: Vec<i64>,
    pub state: RunState,
    /// What the agent said last, or why it failed.
    pub words: String,
    /// Unknown until the program has started.
    pub process: Option<Process>,
}

fn run(r: &Row) -> rusqlite::Result<Run> {
    let state: String = r.get(5)?;
    Ok(Run {
        id: r.get(0)?,
        project_id: r.get(1)?,
        agent: r.get(2)?,
        model: r.get(3)?,
        effort: r.get(4)?,
        // A state that only a newer Shive knows is at least not one that goes on.
        state: RunState::ALL.into_iter().find(|s| s.as_str() == state).unwrap_or(RunState::Finished),
        words: r.get(6)?,
        process: r.get::<_, Option<u32>>(7)?.zip(r.get(8)?).map(|(id, began)| Process { id, began }),
        tasks: r.get::<_, String>(9)?.split(',').filter_map(|id| id.parse().ok()).collect(),
    })
}

impl Store {
    /// Notes a run that is about to start and returns its number.
    pub fn add_run(&mut self, project: i64, agent: &str, model: &str, effort: &str, tasks: &[i64]) -> Result<i64> {
        let tx = self.write()?;
        tx.execute(
            "INSERT INTO run (project_id, agent, model, effort) VALUES (?, ?, ?, ?)",
            params![project, agent, model, effort],
        )?;
        let id = tx.last_insert_rowid();
        for (place, task) in tasks.iter().enumerate() {
            tx.execute(
                "INSERT OR IGNORE INTO run_task (run_id, task_id, place) VALUES (?, ?, ?)",
                params![id, task, place as i64],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    pub fn set_run_process(&self, run: i64, process: Process) -> Result<()> {
        let sql = "UPDATE run SET process = ?, began = ? WHERE id = ?";
        self.db.execute(sql, params![process.id, process.began, run])?;
        Ok(())
    }

    /// Notes that a run does one more task, which it has added itself.
    pub fn join_run(&self, run: i64, task: i64) -> Result<()> {
        self.db.execute(
            "INSERT OR IGNORE INTO run_task (run_id, task_id, place) SELECT r.id, t.id, \
             (SELECT count(*) FROM run_task WHERE run_id = r.id) FROM run r JOIN task t ON t.project_id = r.project_id \
             WHERE r.id = ? AND t.id = ?",
            [run, task],
        )?;
        Ok(())
    }

    /// Forgets a run that did not start.
    pub fn drop_run(&self, run: i64) -> Result<()> {
        self.db.execute("DELETE FROM run WHERE id = ?", [run])?;
        Ok(())
    }

    /// Records how a run has ended. Only the first answer counts; tells whether this was it.
    pub fn end_run(&self, run: i64, state: RunState, words: &str) -> Result<bool> {
        let ended = self.db.execute(
            "UPDATE run SET state = ?, words = ?, ended_at = unixepoch() WHERE id = ? AND state = 'working'",
            params![state.as_str(), words, run],
        )?;
        Ok(ended > 0)
    }

    /// The runs of a project, the latest first.
    pub fn runs(&self, project: i64) -> Result<Vec<Run>> {
        let sql = format!("SELECT {RUN} FROM run r WHERE r.project_id = ? ORDER BY r.id DESC LIMIT {SHOWN}");
        let mut q = self.db.prepare_cached(&sql)?;
        Ok(q.query_map([project], run)?.collect::<rusqlite::Result<_>>()?)
    }

    /// What identifies the runs that [`Store::runs`] tells for any project, and those that go on.
    pub fn listed_runs(&self) -> Result<Vec<i64>> {
        let sql = format!(
            "SELECT id FROM (SELECT id, state, row_number() OVER (PARTITION BY project_id ORDER BY id DESC) AS place \
             FROM run) WHERE place <= {SHOWN} OR state = 'working'"
        );
        let mut q = self.db.prepare_cached(&sql)?;
        Ok(q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// The runs of all projects that have not been recorded as ended.
    pub fn open_runs(&self) -> Result<Vec<Run>> {
        let mut q = self.db.prepare_cached(&format!("SELECT {RUN} FROM run r WHERE r.state = 'working'"))?;
        Ok(q.query_map([], run)?.collect::<rusqlite::Result<_>>()?)
    }
}
