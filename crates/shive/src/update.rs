//! A newer Shive that was installed while this one runs.

use std::{path::PathBuf, process::Command, time::SystemTime};

/// Leads the text that one window leaves to the next.
const WORDS: &str = "--words";

/// The file this program was started from, as it was then.
pub struct Origin {
    file: PathBuf,
    written: Option<SystemTime>,
}

impl Origin {
    pub fn new() -> Origin {
        // Installing renames the running file, but Windows keeps telling the path from the start.
        let file = std::env::current_exe().unwrap_or_default();
        let written = written(&file);
        Origin { file, written }
    }

    /// Whether another, newer file has taken its place.
    pub fn replaced(&self) -> bool {
        self.written.is_some() && written(&self.file) > self.written
    }
}

fn written(file: &PathBuf) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|about| about.modified()).ok()
}

/// Starts the Shive that is installed now. It gets what the owner has typed for an agent, which is
/// not on the board.
pub fn start(words: &str) -> std::io::Result<()> {
    Command::new(std::env::current_exe()?).args([WORDS, words]).spawn().map(drop)
}

/// What the window before this one has left.
pub fn words() -> String {
    let mut arguments = std::env::args().skip_while(|argument| argument != WORDS).skip(1);
    arguments.next().unwrap_or_default()
}
