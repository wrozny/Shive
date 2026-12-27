//! Where the board file lives and which folder identifies a project.

use crate::{Error, FolderProblem, Result};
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
    let checkout = checkout_root(dir);
    main_checkout(&checkout).unwrap_or(checkout)
}

/// The top folder of the checkout containing `dir`, linked or main, or `dir` itself outside Git.
pub(crate) fn checkout_root(dir: &Path) -> PathBuf {
    let dir = plain(&dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()));
    let root = dir.ancestors().find(|folder| folder.join(".git").exists());
    root.map(Path::to_path_buf).unwrap_or(dir)
}

/// Whether `dir` is in a linked worktree and not in a main checkout.
pub(crate) fn is_linked(dir: &Path) -> bool {
    main_checkout(&checkout_root(dir)).is_some()
}

/// Whether a folder may become a project on its own. Packaged MCP clients start servers in
/// system folders, which must not end up on the board.
pub(crate) fn is_workspace(root: &Path) -> bool {
    let inside = |var| std::env::var_os(var).is_some_and(|dir| root.starts_with(dir));
    let above_home = std::env::home_dir().is_some_and(|home| home.starts_with(root));
    !(above_home || inside("SystemRoot") || inside("ProgramFiles") || inside("ProgramFiles(x86)"))
}

/// The folder that a project called `name` gets in `place`, once it is certain that the folder
/// would identify this project and no other. It may be there already.
pub(crate) fn new_root(place: &Path, name: &str) -> Result<PathBuf> {
    let refuse = |problem, about: &Path| Err(Error::Folder(problem, about.display().to_string()));
    let name = name.trim();
    if !is_file_name(name) {
        return refuse(FolderProblem::Name, Path::new(name));
    }
    let folder = match place.canonicalize() {
        Ok(found) if found.is_dir() => plain(&found).join(name),
        _ => return refuse(FolderProblem::Unreachable, place),
    };
    // Written as it is on the disk, where upper and lower case may differ from `name`.
    let folder = folder.canonicalize().map_or(folder, |found| plain(&found));
    let root = project_root(&folder);
    if root != folder {
        return refuse(FolderProblem::Taken, &root);
    }
    if !is_workspace(&folder) {
        return refuse(FolderProblem::System, &folder);
    }
    Ok(folder)
}

/// Whether Windows allows a file or folder with this name. Some names stand for devices, also
/// with an extension, and a dot at the end is dropped silently.
pub(crate) fn is_file_name(name: &str) -> bool {
    let device = name.split('.').next().unwrap_or_default().trim_end().to_uppercase();
    let numbered =
        |prefix| device.strip_prefix(prefix).is_some_and(|n| n.chars().count() == 1 && "123456789¹²³".contains(n));
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$");
    let forbidden = |c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c);
    !(name.is_empty()
        || name.ends_with('.')
        || name.contains(forbidden)
        || reserved
        || numbered("COM")
        || numbered("LPT"))
}

/// The checkout a linked worktree belongs to. Its `.git` is a file that reads
/// `gitdir: <main>/.git/worktrees/<name>`.
fn main_checkout(checkout: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(checkout.join(".git")).ok()?;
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
