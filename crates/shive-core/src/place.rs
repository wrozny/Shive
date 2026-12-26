//! Where the board file lives and which folder identifies a project.

use std::path::{Path, PathBuf};

/// `%SHIVE_HOME%\shive.db`, by default `%USERPROFILE%\.shive\shive.db`.
///
/// Not `%APPDATA%`: Windows redirects that folder for packaged (MSIX) apps, so an MCP
/// server started by such an app would silently write to a different board.
pub fn board_path() -> PathBuf {
    let home = std::env::var_os("SHIVE_HOME").map(PathBuf::from);
    home.or_else(|| std::env::home_dir().map(|h| h.join(".shive")))
        .unwrap_or_else(|| PathBuf::from(".shive"))
        .join("shive.db")
}

/// The folder that identifies the project containing `dir`: the main checkout of its Git
/// repository, or `dir` itself outside Git. Linked worktrees map to the main checkout, so
/// agents working in parallel worktrees share one board.
pub fn project_root(dir: &Path) -> PathBuf {
    let dir = plain(&dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()));
    for candidate in dir.ancestors() {
        let git = candidate.join(".git");
        if git.is_dir() {
            return candidate.to_path_buf();
        }
        if git.is_file() {
            return main_checkout(&git).unwrap_or_else(|| candidate.to_path_buf());
        }
    }
    dir
}

/// Whether a folder may become a project on its own. Packaged MCP clients start servers in
/// system folders, which must not end up on the board.
pub(crate) fn is_workspace(root: &Path) -> bool {
    let inside = |var| std::env::var_os(var).is_some_and(|dir| root.starts_with(dir));
    let above_home = std::env::home_dir().is_some_and(|home| home.starts_with(root));
    !(above_home || inside("SystemRoot") || inside("ProgramFiles") || inside("ProgramFiles(x86)"))
}

/// A worktree's `.git` file reads `gitdir: <main>/.git/worktrees/<name>`.
fn main_checkout(git_file: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(git_file).ok()?;
    let gitdir = text.strip_prefix("gitdir:")?.trim().replace('\\', "/");
    let main = &gitdir[..gitdir.find("/.git/worktrees/")?];
    Some(plain(&Path::new(main).canonicalize().ok()?))
}

/// Drops the `\\?\` prefix that `canonicalize` adds on Windows.
fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\UNC\") {
        Some(share) => PathBuf::from(format!(r"\\{share}")),
        None => PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text)),
    }
}
