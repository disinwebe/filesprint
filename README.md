# FileSprint

A fast file manager for Windows that never freezes: tabs, dual panes, archives opened as folders, previews on Space
(DirectLook), bulk rename, undo/redo, instant search, a built-in copy engine, LAN file transfer (Ferry), format conversion
and 49 interface languages.

FileSprint is built from open-source software by Özer Güzel, used under the MIT licence: see [LICENSE](LICENSE), which
must stay with every copy, and [NOTICE.md](NOTICE.md).

## Build and install on a Windows PC

Needs Windows 11 (x64 or ARM64) and several GB of free disk space. The first build compiles everything and can take half an hour or more.

1. Install [Rust](https://rustup.rs) 1.98 or newer.
2. Install the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the
   "Desktop development with C++" workload, and [Git](https://git-scm.com/download/win).
3. Double-click `Install-FileSprint.cmd` in this folder.

That builds the programs and installs them for the current user in `%LOCALAPPDATA%\Programs\filesprint`, with a Start menu
and a desktop shortcut. No administrator rights are needed. The same from a terminal:

```
powershell -ExecutionPolicy Bypass -File scripts\install.ps1 -Desktop            # build and install
powershell -ExecutionPolicy Bypass -File scripts\install.ps1 -Desktop -Default   # also the default file manager (Win+E, folders)
powershell -ExecutionPolicy Bypass -File scripts\install.ps1 -Uninstall          # remove
cargo run --release -p rf-app --bin filesprint                                   # run without installing
```

## Hand it to the other PCs in the office

Build once, then make a zip that installs anywhere without Rust:

```
powershell -ExecutionPolicy Bypass -File scripts\make-office-zip.ps1
```

It writes `dist\FileSprint-win-x64.zip`. On each PC: unzip it and double-click `Install-FileSprint.cmd`.

## Portable copy (nothing installed)

```
powershell -ExecutionPolicy Bypass -File scripts\make-portable-zip.ps1
```

It writes `dist\FileSprint-portable.zip`. Unzip it anywhere (a USB stick, a shared drive) and start `FileSprint.exe`. The
folder keeps its own settings in `data\`; the programs are in `current\` and have to stay beside `FileSprint.exe`.

## Build without installing anything (GitHub Actions)

Put this folder in a GitHub repository of your own. Every push to `main` builds it (or: Actions > "Build FileSprint" > Run
workflow). The finished run has two downloads: `FileSprint-portable` and `FileSprint-win-x64` (the installing zip).

## Good to know

- Windows may show a SmartScreen warning: the programs are not code-signed.
- FileSprint does not update itself, and its About page has no links to other sites.
- Settings are kept in `%APPDATA%\filesprint`.
- The add-ons (HyperDownload, HyperTask, inalterm) are separate programs by the original author, downloaded from their own
  GitHub pages when you install one. The list of them is built into FileSprint. They were made for the program's original
  name: HyperDownload's "show in the file manager" does not find FileSprint, and HyperTask and inalterm do not follow its
  accent colour and window material.
- The speed test still measures, but its "share results" card is removed (there is no FileSprint site to hold results).
- The macOS app (`macos/`, `crates/rf-mac`) is renamed as well but has to be built on a Mac (`macos/build.sh`).
