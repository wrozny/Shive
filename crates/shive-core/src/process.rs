//! Programs that run on this computer, and whether they still do.

use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, WAIT_TIMEOUT};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, WaitForSingleObject,
};

/// Identifies a process for good. Windows gives the number of one that has ended to another one,
/// but not the time at which it began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub(crate) began: i64,
}

impl Process {
    /// The process in which this code runs.
    pub fn current() -> Option<Process> {
        Process::with_id(std::process::id())
    }

    /// `None` when there is none with this number any more.
    pub fn with_id(id: u32) -> Option<Process> {
        // SAFETY: the handle is used only here and closed once.
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, id);
            if handle.is_null() {
                return None;
            }
            // One that has ended stays known as long as somebody holds on to it.
            let began = (WaitForSingleObject(handle, 0) == WAIT_TIMEOUT).then(|| began(handle)).flatten();
            CloseHandle(handle);
            began.map(|began| Process { id, began })
        }
    }

    pub fn runs(self) -> bool {
        Process::with_id(self.id) == Some(self)
    }
}

/// # Safety
/// `handle` has to be an open process.
unsafe fn began(handle: HANDLE) -> Option<i64> {
    let [mut began, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    // SAFETY: all four are valid for writing.
    let known = unsafe { GetProcessTimes(handle, &mut began, &mut ended, &mut kernel, &mut user) } != 0;
    known.then(|| (i64::from(began.dwHighDateTime) << 32) | i64::from(began.dwLowDateTime))
}
