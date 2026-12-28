//! Folders on the disk of the owner: the one for new projects and the dialog that chooses one.

use shive_core::Project;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::UI::Shell::{CSIDL_PERSONAL, SHGetFolderPathW};

/// Where the owner most likely wants a new project: beside the one used last.
pub fn for_new_project(projects: &[Project]) -> PathBuf {
    projects.first().and_then(|last| Path::new(&last.root).parent()).map_or_else(documents, Path::to_path_buf)
}

/// Lets the owner choose a folder. The dialog runs its own message loop, so it gets its own thread.
/// It belongs to `window`, which Windows blocks until the answer. A dialog takes a moment to
/// appear, and whoever asks for one until it is closed gets no second one.
pub fn choose(window: &slint::Window, start: Option<PathBuf>, chosen: impl FnOnce(PathBuf) + Send + 'static) {
    // A scenario cannot reach the dialog of Windows, so it gives the answer in advance.
    #[cfg(feature = "test-driver")]
    if let Ok(answer) = std::env::var("SHIVE_CHOOSES") {
        // `@file` reads it anew each time, for a scenario with several answers.
        let answer = answer.strip_prefix('@').map_or(answer.clone(), |file| std::fs::read_to_string(file).unwrap());
        return chosen(answer.into());
    }
    static OPEN: AtomicBool = AtomicBool::new(false);
    if OPEN.swap(true, Ordering::Relaxed) {
        return;
    }
    let dialog = rfd::FileDialog::new().set_parent(&window.window_handle());
    let dialog = match start {
        Some(start) => dialog.set_directory(start),
        None => dialog,
    };
    std::thread::spawn(|| {
        let folder = dialog.pick_folder();
        OPEN.store(false, Ordering::Relaxed);
        folder.map(chosen)
    });
}

/// Asked from Windows, because the owner or OneDrive may have moved it.
fn documents() -> PathBuf {
    let mut path = [0u16; 260];
    // SAFETY: the buffer has the length that Windows prescribes for this call.
    unsafe {
        SHGetFolderPathW(std::ptr::null_mut(), CSIDL_PERSONAL as i32, std::ptr::null_mut(), 0, path.as_mut_ptr())
    };
    let end = path.iter().position(|unit| *unit == 0).unwrap_or(path.len());
    PathBuf::from(String::from_utf16_lossy(&path[..end]))
}
