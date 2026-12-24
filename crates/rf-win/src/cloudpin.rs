//! FileSprint: "Always keep on this device" and "Free up space" for the files of a cloud folder (OneDrive and the other Files
//! On-Demand folders), set as File Explorer sets them: the pin in the file's attributes (`rf_core::cloudpin`). A folder's own mark
//! is set and so is that of everything in it.

use std::path::Path;

use windows::Win32::Storage::FileSystem::{FILE_FLAGS_AND_ATTRIBUTES, GetFileAttributesW, SetFileAttributesW};
use windows::core::PCWSTR;

/// At most this many items of one folder are marked one by one (the folder's own mark covers the rest for the sync program).
const MAX_ITEMS: usize = 100_000;

fn set_one(path: &Path, keep: bool) -> std::io::Result<()> {
    let w = crate::wide::wide(path);
    // SAFETY: plain calls with a NUL-ended path
    let now = unsafe { GetFileAttributesW(PCWSTR(w.as_ptr())) };
    if now == u32::MAX {
        return Err(std::io::Error::last_os_error());
    }
    let next = rf_core::cloudpin::attrs(now, keep);
    unsafe { SetFileAttributesW(PCWSTR(w.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES(next)) }.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))
}

/// Marks `path` (and, for a folder, what is in it) to be kept on this device (`keep`) or to give its space back. The first error
/// is returned once everything was tried; how many items were marked comes with success.
pub fn set(path: &Path, keep: bool) -> std::io::Result<usize> {
    let mut done = 0usize;
    let mut first_error: Option<std::io::Error> = None;
    let mut todo = vec![path.to_path_buf()];
    while let Some(p) = todo.pop() {
        match set_one(&p, keep) {
            Ok(()) => done += 1,
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
        if done + todo.len() >= MAX_ITEMS {
            continue;
        }
        // (the listing's own file type: a cloud folder is a folder here, whatever its tag)
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir())
            && let Ok(children) = std::fs::read_dir(&p)
        {
            todo.extend(children.flatten().map(|c| c.path()));
        }
    }
    match first_error {
        Some(e) if done == 0 => Err(e),
        _ => Ok(done),
    }
}
