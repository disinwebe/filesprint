//! FileSprint: the page counts the "Pages" column shows (`rf_core::pagecount`), kept for as long as the program runs. A count
//! is read from the file once, in the background, and asked for again only when the file's size or date has changed.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// path -> (size, changed, pages; `None`: the file does not say)
fn cache() -> &'static Mutex<HashMap<PathBuf, (u64, i64, Option<u32>)>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, (u64, i64, Option<u32>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// What is known of the file as it is now: `None` not read yet, `Some(None)` read and it does not say.
pub(crate) fn get(path: &Path, size: u64, changed: i64) -> Option<Option<u32>> {
    let c = cache().lock().unwrap_or_else(|e| e.into_inner());
    c.get(path).filter(|(s, m, _)| (*s, *m) == (size, changed)).map(|(_, _, n)| *n)
}

pub(crate) fn put(path: PathBuf, size: u64, changed: i64, pages: Option<u32>) {
    let mut c = cache().lock().unwrap_or_else(|e| e.into_inner());
    // (a very long session over many folders: start again rather than grow without end)
    if c.len() > 200_000 {
        c.clear();
    }
    c.insert(path, (size, changed, pages));
}
