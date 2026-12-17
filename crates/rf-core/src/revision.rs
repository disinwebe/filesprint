//! A drawing's revision, read from its file name: `SA-2200009.002.pdf` is revision 2 of the drawing `SA-2200009` (as a PDF).
//!
//! The revision is the last part of the name before the extension when that part is all digits and is set off by a dot:
//! `<drawing>.<digits>.<extension>`. Names without such a part have no revision (`report.pdf`, `photo 2024.jpg`, `v1.2`).
//! The file list marks the highest revision of each drawing (FileSprint's "Latest" label).

/// The drawing a file is a revision of (its name without the revision, with the extension, in lower case: `sa-2200009.pdf`)
/// and the revision's number. `None` when the name carries no revision.
pub fn split(name: &str) -> Option<(String, u64)> {
    let (stem, ext) = name.rsplit_once('.')?;
    let (base, digits) = stem.rsplit_once('.')?;
    if base.is_empty() || ext.is_empty() || digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // (an extension is letters and digits with a letter in it: "1.2.3" is a version number, not a drawing with the extension "3")
    if !ext.chars().all(char::is_alphanumeric) || !ext.chars().any(char::is_alphabetic) {
        return None;
    }
    Some((format!("{}.{}", base.to_lowercase(), ext.to_lowercase()), digits.parse().ok()?))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_revision_is_the_digits_before_the_extension() {
        assert_eq!(split("SA-2200009.002.pdf"), Some(("sa-2200009.pdf".into(), 2)));
        assert_eq!(split("PA-2200007.001.PDF"), Some(("pa-2200007.pdf".into(), 1)));
        assert_eq!(split("SE-2200010.004.dwg"), Some(("se-2200010.dwg".into(), 4)));
        assert_eq!(split("A.B.010.dwg"), Some(("a.b.dwg".into(), 10)));
    }

    #[test]
    fn names_without_a_revision_have_none() {
        for name in ["report.pdf", "photo 2024.jpg", "SA-2200009.pdf", "archive.tar.gz", "v1.2", "1.2.3", ".001.pdf", "notes", "a.00x.pdf"] {
            assert_eq!(split(name), None, "{name}");
        }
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
        ];
        let mut got: Vec<i32> = latest(items).into_iter().collect();
        got.sort();
        assert_eq!(got, [1, 2, 3, 5]);
    }
}
