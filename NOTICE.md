# Notice

FileSprint 1.2.2 is built from open-source software written by Özer Güzel and published under the MIT licence. The
copyright notice and the licence text are in `LICENSE`, unchanged, and must stay with every copy of FileSprint, source or
program.

Changed for FileSprint: the name everywhere (programs, settings folder, registry keys, environment variables, interface
texts in all languages), the logo, no automatic updates, no links to other sites on the About page, no "star" and
donation prompts, no sharing of speed test results, an add-on list built into the program, and a search box of its own to the
right of the address bar (as in File Explorer) in place of the address bar turning into the search field (what is typed there
searches the folder and all its subfolders after a short pause, without Enter), and two commands that copy
the names of the selected items (or of everything in the folder) as text: "Copy names" (Ctrl+Shift+X) and "Copy names
without extensions" (Ctrl+Alt+X). In the results of a search, the Details list writes "Latest" beside the highest revision of each drawing in a folder
(names like `SA-2200009.002.pdf`, where the digits before the extension are the revision).

Also: "Open folder location" on several search results opens each folder in a tab of its own, and a tab can be given a
colour from its right-click menu ("Tab colour").

Also: tab colours are kept with the session; the search box has a "Latest revisions only" button; revisions are read from
more name styles (`.002`, `Rev A`, `_R1`, `-B`: see `crates/rf-core/src/revision.rs`); "Copy as a list (for Excel)"
(Ctrl+Shift+L) copies name, revision, folder, date and size as a table; searches can be saved and reopened from the tab
strip's right-click menu; and a DWG file shows the preview picture AutoCAD saved in it.

Also: a search text can hold several things at once, set off by `;` or `|` (`*.pdf; *.dwg`, `SA-22*|PA-22*`); and the
Details list has a Revision column where a file shown has a revision in its name, with "Revision" in the sort menu.

Third-party parts keep their own licences: the GPUI fork (Apache-2.0), the vendored Velopack library (`vendor/velopack`,
MIT), Bricolage Grotesque and Doto fonts (SIL OFL 1.1), Lucide icons (ISC), and the crates listed in `Cargo.lock`.
