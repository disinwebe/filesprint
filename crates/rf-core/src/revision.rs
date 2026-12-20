//! A drawing's revision, read from its file name. FileSprint marks the highest revision of each drawing in the results of a
//! search ("Latest"), can hide the older ones, and writes the revision in the list it copies for a spreadsheet.
//!
//! The forms that are read, all at the end of the name, before the extension:
//!
//! * `SA-2200009.002.pdf`: digits set off by a dot;
//! * `SA-2200009_Rev A.pdf`, `SA-2200009 REV.02.pdf`, `SA-2200009-revB.pdf`, `SA-2200009 (Rev 3).pdf`: the word "rev" (any
//!   letter case) with a number or one or two letters;
//! * `SA-2200009_R1.pdf`, `SA-2200009-r02.pdf`: "R" with a number;
//! * `SA-2200009-B.pdf`, `SA-2200009_C.pdf`: one capital letter after a dash or an underscore, when a digit stands before it
//!   (a drawing number ends in digits; `Section-B.pdf` is not a revision).
//!
//! A number is a later revision than any letter (letters are the issues for review, numbers the issues for construction).
//! Names without such a part have no revision (`report.pdf`, `photo 2024.jpg`, `review.pdf`, `v1.2`).

/// What a file name says about its revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    /// The drawing the file is a revision of: its name without the revision, with the extension, in lower case
    /// (`sa-2200009.pdf`). Two files with the same drawing are revisions of one another.
    pub drawing: String,
    /// The revision's place among the others: a higher one is later.
    pub rank: u64,
    /// The revision as the name writes it: `002`, `A`, `3`.
    pub text: String,
}

const SEPARATORS: &[char] = &[' ', '_', '-', '.', '('];
const NUMBERS: u64 = 1_000_000;

fn rank_of(token: &str) -> Option<(u64, String)> {
    if token.is_empty() {
        return None;
    }
    if token.bytes().all(|b| b.is_ascii_digit()) {
        return (token.len() <= 6).then(|| (NUMBERS + token.parse::<u64>().unwrap_or(0), token.to_string()));
    }
    if token.len() <= 2 && token.bytes().all(|b| b.is_ascii_alphabetic()) {
        let rank = token.bytes().fold(0u64, |r, b| r * 26 + (b.to_ascii_uppercase() - b'A') as u64 + 1);
        return Some((rank, token.to_ascii_uppercase()));
    }
    None
}

/// The revision in `name`, if it carries one.
pub fn parse(name: &str) -> Option<Revision> {
    let (stem, ext) = name.rsplit_once('.')?;
    // (an extension is letters and digits with a letter in it: "1.2.3" is a version number, not a drawing with the extension "3")
    if ext.is_empty() || ext.len() > 8 || !ext.chars().all(char::is_alphanumeric) || !ext.chars().any(char::is_alphabetic) {
        return None;
    }
    let stem = stem.strip_suffix(')').unwrap_or(stem);
    // the last run of letters and digits, and what stands before it
    let at = stem.rfind(|c: char| !c.is_ascii_alphanumeric()).map(|i| i + stem[i..].chars().next().map_or(1, char::len_utf8)).unwrap_or(0);
    let (before, token) = stem.split_at(at);
    let last = before.chars().next_back()?;
    if !SEPARATORS.contains(&last) {
        return None;
    }
    let lower = token.to_ascii_lowercase();
    let head = before.trim_end_matches(SEPARATORS);
    let head_lower = head.to_ascii_lowercase();
    let word = head_lower.strip_suffix("rev").filter(|b| b.chars().next_back().is_some_and(|c| SEPARATORS.contains(&c)));
    let found: Option<(&str, (u64, String))> = if let Some(base) = word {
        // SA-2200009_Rev A, SA-2200009 REV.02, SA-2200009 (Rev 3)
        rank_of(token).map(|r| (&head[..base.len()], r))
    } else if last == '.' && !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) {
        // SA-2200009.002
        rank_of(token).map(|r| (before, r))
    } else if let Some(rest) = lower.strip_prefix("rev").filter(|r| !r.is_empty()) {
        // SA-2200009_RevA, SA-2200009-rev02
        rank_of(&token[3..3 + rest.len()]).map(|r| (before, r))
    } else if let Some(rest) = lower.strip_prefix('r').filter(|r| !r.is_empty() && r.len() <= 3 && r.bytes().all(|b| b.is_ascii_digit())) {
        // SA-2200009_R1
        rank_of(rest).map(|r| (before, r))
    } else if token.len() == 1
        && token.as_bytes()[0].is_ascii_uppercase()
        && matches!(last, '-' | '_')
        && before[..before.len() - 1].chars().next_back().is_some_and(|c| c.is_ascii_digit())
    {
        // SA-2200009-B
        rank_of(token).map(|r| (before, r))
    } else {
        None
    };
    let (base, (rank, text)) = found?;
    let base = base.trim_end_matches(SEPARATORS);
    if base.is_empty() {
        return None;
    }
    Some(Revision { drawing: format!("{}.{}", base.to_lowercase(), ext.to_lowercase()), rank, text })
}

/// The drawing and the revision's rank ([`parse`]).
pub fn split(name: &str) -> Option<(String, u64)> {
    parse(name).map(|r| (r.drawing, r.rank))
}

/// The revision as the name writes it, "" when it has none (the "Revision" column of the copied list).
pub fn text(name: &str) -> String {
    parse(name).map(|r| r.text).unwrap_or_default()
}

/// Of `items` (an id, the folder the file lies in, its name), the ids of those that are the highest revision of their drawing in
/// their folder. A drawing with one revision only has that one as its highest. Of two files with the same revision, the first.
pub fn latest<I: Copy + Eq + std::hash::Hash>(items: impl IntoIterator<Item = (I, Option<String>, String)>) -> std::collections::HashSet<I> {
    let mut best: std::collections::HashMap<(Option<String>, String), (u64, I)> = std::collections::HashMap::new();
    for (id, folder, name) in items {
        let Some((drawing, rev)) = split(&name) else { continue };
        let slot = best.entry((folder, drawing)).or_insert((rev, id));
        if rev > slot.0 {
            *slot = (rev, id);
        }
    }
    best.into_values().map(|(_, id)| id).collect()
}

/// For the results of a search, where the same drawing turns up in many folders (issued copies, HISTORY and superseded
/// folders): of `items` (an id, the name, when it was last changed), the ids to mark as the latest and the ids of their
/// older copies. Files are one drawing when their names are the same once the revision is taken off, whatever folder they
/// lie in, so `SA-1.pdf`, `SA-1.002.pdf` and a second `SA-1.002.pdf` elsewhere are compared with each other. The highest
/// revision wins (a name without one is below every revision); of equal revisions, the copy changed last. A file is marked
/// when it won against another file or carries a revision; a name found once and without a revision is left unmarked.
pub fn latest_in_search<I: Copy + Eq + std::hash::Hash>(
    items: impl IntoIterator<Item = (I, String, i64)>,
) -> (std::collections::HashSet<I>, std::collections::HashSet<I>) {
    // drawing -> (rank, changed, id, how many, has a revision)
    let mut best: std::collections::HashMap<String, (u64, i64, I, usize, bool)> = std::collections::HashMap::new();
    let mut all: Vec<(I, String)> = Vec::new();
    for (id, name, changed) in items {
        let (drawing, rank, has) = match split(&name) {
            Some((d, r)) => (d, r, true),
            None => (name.to_lowercase(), 0, false),
        };
        all.push((id, drawing.clone()));
        let slot = best.entry(drawing).or_insert((rank, changed, id, 0, has));
        slot.3 += 1;
        if (rank, changed) > (slot.0, slot.1) {
            (slot.0, slot.1, slot.2, slot.4) = (rank, changed, id, has);
        }
    }
    let (mut latest, mut older) = (std::collections::HashSet::new(), std::collections::HashSet::new());
    for (id, drawing) in all {
        let Some(&(_, _, winner, n, has)) = best.get(&drawing) else { continue };
        if winner == id {
            if n > 1 || has {
                latest.insert(id);
            }
        } else {
            older.insert(id);
        }
    }
    (latest, older)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rev(name: &str) -> Option<(String, String)> {
        parse(name).map(|r| (r.drawing, r.text))
    }
    fn is(name: &str, drawing: &str, text: &str) {
        assert_eq!(rev(name), Some((drawing.to_string(), text.to_string())), "{name}");
    }

    #[test]
    fn the_revision_is_the_digits_before_the_extension() {
        is("SA-2200009.002.pdf", "sa-2200009.pdf", "002");
        is("PA-2200007.001.PDF", "pa-2200007.pdf", "001");
        is("SE-2200010.004.dwg", "se-2200010.dwg", "004");
        is("A.B.010.dwg", "a.b.dwg", "010");
        assert_eq!(split("SA-2200009.002.pdf"), Some(("sa-2200009.pdf".into(), NUMBERS + 2)));
    }

    #[test]
    fn the_word_rev_with_a_number_or_letters() {
        is("SA-2200009_Rev A.pdf", "sa-2200009.pdf", "A");
        is("SA-2200009 REV.02.pdf", "sa-2200009.pdf", "02");
        is("SA-2200009-revB.pdf", "sa-2200009.pdf", "B");
        is("SA-2200009_rev3.dwg", "sa-2200009.dwg", "3");
        is("SA-2200009 (Rev 3).pdf", "sa-2200009.pdf", "3");
        is("SA-2200009-Rev-AB.pdf", "sa-2200009.pdf", "AB");
        is("Layout plan Rev C.dgn", "layout plan.dgn", "C");
    }

    #[test]
    fn r_with_a_number_and_a_lone_capital_after_a_drawing_number() {
        is("SA-2200009_R1.pdf", "sa-2200009.pdf", "1");
        is("SA-2200009-r02.pdf", "sa-2200009.pdf", "02");
        is("SA-2200009-B.pdf", "sa-2200009.pdf", "B");
        is("SA-2200009_C.dwg", "sa-2200009.dwg", "C");
    }

    #[test]
    fn names_without_a_revision_have_none() {
        for name in [
            "report.pdf", "photo 2024.jpg", "SA-2200009.pdf", "archive.tar.gz", "v1.2", "1.2.3", ".001.pdf", "notes", "a.00x.pdf", "review.pdf",
            "revenue.pdf", "preview.png", "Section-B.pdf", "floor_a.pdf", "SA-2200009-b.pdf", "rev2.pdf", "R1.pdf", "Budget 2024-25.xlsx",
            "SA-2200009_RA.pdf", "drawing-rev.pdf", "IMG_20240101.jpg",
        ] {
            assert_eq!(parse(name), None, "{name}");
        }
    }

    #[test]
    fn a_number_is_later_than_a_letter_and_letters_go_in_order() {
        let rank = |n: &str| parse(n).unwrap().rank;
        assert!(rank("D-1_Rev B.pdf") > rank("D-1_Rev A.pdf"));
        assert!(rank("D-1_Rev AA.pdf") > rank("D-1_Rev Z.pdf"));
        assert!(rank("D-1_Rev 0.pdf") > rank("D-1_Rev Z.pdf"));
        assert!(rank("D-1.010.pdf") > rank("D-1.009.pdf"));
        assert!(rank("D-1_R2.pdf") > rank("D-1-B.pdf"));
    }

    #[test]
    fn the_highest_revision_of_each_drawing_in_each_folder_is_the_latest() {
        let f = |s: &str| Some(s.to_string());
        let items = vec![
            (0, f("90%"), "SA-2200009.001.pdf".to_string()),
            (1, f("90%"), "SA-2200009.002.pdf".to_string()),
            (2, f("90%"), "SA-2200008.001.pdf".to_string()),
            (3, f("IFC"), "SA-2200009.001.pdf".to_string()),
            (4, f("90%"), "SA-2200009.002.dwg".to_string()),
            (5, f("90%"), "SA-2200009.010.dwg".to_string()),
            (6, f("90%"), "readme.txt".to_string()),
            (7, f("IFC"), "PA-1_Rev A.pdf".to_string()),
            (8, f("IFC"), "PA-1_Rev 0.pdf".to_string()),
        ];
        let mut got: Vec<i32> = latest(items).into_iter().collect();
        got.sort();
        assert_eq!(got, [1, 2, 3, 5, 8]);
    }

    #[test]
    fn in_a_search_the_same_drawing_is_compared_across_folders() {
        let items = vec![
            (1, "SA-1.001.pdf".to_string(), 50),
            (2, "SA-1.002.pdf".to_string(), 10),
            (3, "SA-1.002.pdf".to_string(), 30),
            (4, "SA-1.pdf".to_string(), 99),
            (5, "A421181001VA_H & B.dgn".to_string(), 5),
            (6, "a421181001va_h & b.DGN".to_string(), 7),
            (7, "notes.txt".to_string(), 1),
            (8, "PA-7 Rev B.dwg".to_string(), 1),
        ];
        let (latest, older) = latest_in_search(items);
        assert_eq!(latest, [3, 6, 8].into_iter().collect(), "highest revision, then the newest copy; a lone revision too");
        assert_eq!(older, [1, 2, 4, 5].into_iter().collect());
    }
}
