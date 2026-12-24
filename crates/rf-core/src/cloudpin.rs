//! FileSprint: a cloud file's "pin" in its attributes, which is what File Explorer's "Always keep on this device" and "Free up
//! space" change for a file of OneDrive or another Files On-Demand folder (the same two bits `attrib +P -U` and `attrib +U -P`
//! set). The sync program sees the change and downloads the file, or takes its data off the disk and leaves it online.

/// "Always keep on this device".
pub const PINNED: u32 = 0x0008_0000;
/// "Free up space": the data may leave the disk.
pub const UNPINNED: u32 = 0x0010_0000;

/// The attributes a program may set on a file (the others say what the file is, and Windows keeps them).
const SETTABLE: u32 = 0x1 | 0x2 | 0x4 | 0x20 | 0x100 | 0x1000 | 0x2000 | PINNED | UNPINNED;
const NORMAL: u32 = 0x80;

/// The attributes to set on a file that has `now`, to keep it on this device (`keep`) or to free its space.
pub fn attrs(now: u32, keep: bool) -> u32 {
    let rest = now & SETTABLE & !(PINNED | UNPINNED);
    let next = rest | if keep { PINNED } else { UNPINNED };
    if next == 0 { NORMAL } else { next }
}

/// Is `label` (a row of a Windows menu as it is written there: "&Share", "Share…", "View online") one of `wanted`? The mark of
/// its access key, the dots of "opens a window" and the letters' case are not part of a command's name.
pub fn label_is(label: &str, wanted: &[&str]) -> bool {
    let plain = |t: &str| t.replace('&', "").trim().trim_end_matches("...").trim_end_matches('\u{2026}').trim().to_lowercase();
    let label = plain(label);
    !label.is_empty() && wanted.iter().any(|w| plain(w) == label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_the_two_marks_and_the_files_other_attributes_kept() {
        // a read-only, archived, online-only placeholder (offline, a reparse point, recalled on data access)
        let placeholder = 0x1 | 0x20 | 0x400 | 0x1000 | 0x40_0000 | UNPINNED;
        let kept = attrs(placeholder, true);
        assert_eq!(kept & (PINNED | UNPINNED), PINNED);
        assert_eq!(kept & 0x21, 0x21, "read-only and archive stay");
        assert_eq!(kept & (0x400 | 0x40_0000), 0, "what Windows decides is not written");
        let freed = attrs(kept, false);
        assert_eq!(freed & (PINNED | UNPINNED), UNPINNED);
        assert_eq!(attrs(0x10, true), PINNED, "a folder");
        assert_eq!(attrs(NORMAL, false), UNPINNED);
    }

    #[test]
    fn a_menu_rows_name_without_its_marks() {
        assert!(label_is("&Share", &["Share"]));
        assert!(label_is("Share\u{2026}", &["share"]));
        assert!(label_is("  View online ", &["Share", "View online"]));
        assert!(label_is("Version history...", &["Version history"]));
        assert!(!label_is("Share with Skype", &["Share"]));
        assert!(!label_is("", &["Share"]) && !label_is("&", &[""]));
    }
}
