//! FileSprint as one EXE file. The file holds the whole portable folder (as its zip). Started, it unpacks the folder once into
//! `%LOCALAPPDATA%\FileSprint-standalone` and starts the FileSprint in it; the next starts find the folder there and start it at
//! once. A newer one-file EXE unpacks itself over the older programs; the settings (the folder's `data\`) are kept.
//!
//! Nothing is installed: no shortcut, no registry entry. Deleting the EXE and that folder removes everything.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The portable zip (see build.rs). Empty in a build that was given none.
static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.zip"));

/// The folder the zip unpacks into (its one top folder).
const FOLDER: &str = "FileSprint-portable";

fn main() -> ExitCode {
    if PAYLOAD.is_empty() {
        say("This FileSprint.exe was built without its programs.");
        return ExitCode::FAILURE;
    }
    let Some(home) = std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("FileSprint-standalone")) else {
        say("FileSprint could not find the folder for its programs (LOCALAPPDATA).");
        return ExitCode::FAILURE;
    };
    let app = home.join(FOLDER);
    let exe = app.join("FileSprint.exe");
    let stamp_file = home.join("unpacked.txt");
    let stamp = stamp();
    let current = std::fs::read_to_string(&stamp_file).ok();
    if current.as_deref() != Some(stamp.as_str()) || !exe.exists() {
        // (an older FileSprint still running from the folder: its programs cannot be written over, so that one is used this time)
        if !in_use(&app.join("current").join("filesprint.exe")) {
            match unpack(&home) {
                Ok(()) => {
                    let _ = std::fs::write(&stamp_file, &stamp);
                }
                Err(e) if !exe.exists() => {
                    say(&format!("FileSprint could not unpack its programs into\n{}\n\n{e}", home.display()));
                    return ExitCode::FAILURE;
                }
                Err(_) => {}
            }
        }
    }
    match std::process::Command::new(&exe).args(std::env::args_os().skip(1)).current_dir(&app).spawn() {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            say(&format!("FileSprint could not be started:\n{}\n\n{e}", exe.display()));
            ExitCode::FAILURE
        }
    }
}

/// What tells one build's payload from another's: the version, the size and a sum over the bytes.
fn stamp() -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in PAYLOAD.iter().step_by(257) {
        h = (h ^ *b as u32).wrapping_mul(0x0100_0193);
    }
    format!("{}-{}-{h:08x}", env!("CARGO_PKG_VERSION"), PAYLOAD.len())
}

/// Is the file there and held open by a running program?
fn in_use(file: &Path) -> bool {
    file.exists() && std::fs::OpenOptions::new().write(true).open(file).is_err()
}

/// Unpacks the payload into `home` (files there are written over; anything else in the folder, the settings, stays).
fn unpack(home: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(home)?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(PAYLOAD))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        // (a name that would leave the folder is no file of ours)
        let Some(name) = entry.enclosed_name() else { continue };
        let to = home.join(name);
        if entry.is_dir() {
            std::fs::create_dir_all(&to)?;
            continue;
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&to)?;
        std::io::copy(&mut entry, &mut out)?;
    }
    Ok(())
}

#[cfg(windows)]
fn say(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(owner: *mut core::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (text, caption) = (wide(text), wide("FileSprint"));
    // (MB_ICONWARNING)
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x30) };
}

#[cfg(not(windows))]
fn say(text: &str) {
    eprintln!("{text}");
}
