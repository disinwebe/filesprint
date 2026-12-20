//! FileSprint: a list of folders to make, one on each line (typed, pasted from a spreadsheet column, or read from a text
//! file), as the folders' paths under the folder they are made in. `INDEX-D` is a folder; `INDEX-D\Drawings\PDF` (or with
//! `/`) is a folder inside folders, all made. Checked before anything is made: a name Windows would refuse is reported, not
//! tried.

/// The folders the list asks for (each a path under the target folder, its parts joined with `\`), in the list's order and
/// each once, and the lines that cannot be folders (a part with a character or a name Windows does not allow).
pub fn parse(lines: &str) -> (Vec<String>, Vec<String>) {
    let (mut good, mut bad): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for line in lines.lines() {
        // (a pasted row of several columns gives its first; quotation marks around a name are taken off)
        let text = line.split('\t').next().unwrap_or("").trim().trim_matches('"').trim();
        if text.is_empty() {
            continue;
        }
        let parts: Vec<&str> = text.split(['\\', '/']).map(str::trim).filter(|p| !p.is_empty()).collect();
        if parts.is_empty() {
            continue;
        }
        // (never out of the target folder, and never a drive of its own)
        let ok = parts.iter().all(|p| *p != "." && *p != ".." && crate::rename::validate(p).is_ok());
        if !ok {
            bad.push(text.to_string());
            continue;
        }
        let path = parts.join("\\");
        if !good.iter().any(|g| g.eq_ignore_ascii_case(&path)) {
            good.push(path);
        }
    }
    (good, bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_is_a_folder_and_a_path_is_folders_inside_folders() {
        let (good, bad) = parse("INDEX-D\r\nINDEX-F\n\n  INDEX-G  \n\"INDEX-K\"\tnote\nindex-d\nINDEX-L\\Drawings/PDF\n\\INDEX-P\\\n");
        assert_eq!(good, ["INDEX-D", "INDEX-F", "INDEX-G", "INDEX-K", "INDEX-L\\Drawings\\PDF", "INDEX-P"]);
        assert!(bad.is_empty());
    }

    #[test]
    fn names_windows_refuses_are_reported_and_nothing_leaves_the_folder() {
        let (good, bad) = parse("A\nB?\nC:\\Windows\n..\\up\nCON\nok\\aux\\x\nD<1>\nfine.name\n");
        assert_eq!(good, ["A", "fine.name"]);
        assert_eq!(bad, ["B?", "C:\\Windows", "..\\up", "CON", "ok\\aux\\x", "D<1>"]);
        assert_eq!(parse("  \n\t\n"), (vec![], vec![]));
    }
}
