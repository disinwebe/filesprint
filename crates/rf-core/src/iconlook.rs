//! FileSprint: how the app's line icons look: a thicker line, and a colour for the icons of the toolbar and the navigation row.
//!
//! The icons are SVG outlines drawn with a line 2 units wide on a 24-unit square. At 16 pixels that is a line of about 1.3
//! pixels, which reads thin beside Windows' own text; [`bolder`] widens it.

/// The line's width in the icons as they come, and the width they are drawn with.
const THIN: &[u8] = b"stroke-width=\"2\"";
const BOLD: &[u8] = b"stroke-width=\"2.6\"";

/// The SVG of an icon with its line widened; `None` when it has no such line to widen (a filled icon, a window button).
pub fn bolder(svg: &[u8]) -> Option<Vec<u8>> {
    let at = svg.windows(THIN.len()).position(|w| w == THIN)?;
    let mut out = Vec::with_capacity(svg.len() + 2);
    out.extend_from_slice(&svg[..at]);
    out.extend_from_slice(BOLD);
    out.extend_from_slice(&svg[at + THIN.len()..]);
    Some(out)
}

/// The colour (0xRRGGBB) of a toolbar or navigation icon, by the icon's file name ("arrow-left", "trash-2"): one colour for
/// each kind of action, so that a button is found by its colour as well as its shape. Mid tones, readable on the light and on
/// the dark window alike. `None`: the icon keeps the text's colour.
///
/// - blue: moving about (back, forward, up) and looking (view, search)
/// - green: making and refreshing (new, refresh)
/// - orange: cut; teal: copy and its kin; purple: paste and panes; amber: rename
/// - red: delete; grey: properties and tools
pub fn tint(name: &str) -> Option<u32> {
    const BLUE: u32 = 0x0090FF;
    const GREEN: u32 = 0x30A46C;
    const ORANGE: u32 = 0xF76B15;
    const TEAL: u32 = 0x12A594;
    const PURPLE: u32 = 0x8E4EC6;
    const AMBER: u32 = 0xD99A00;
    const RED: u32 = 0xE5484D;
    const GREY: u32 = 0x8B8D98;
    Some(match name {
        "arrow-left" | "arrow-right" | "arrow-up" | "house" => BLUE,
        "rotate-cw" | "refresh-cw" | "circle-plus" | "plus" | "folder-plus" | "file-plus" => GREEN,
        "scissors" => ORANGE,
        "copy" | "clipboard-copy" | "share-2" | "arrow-up-down" | "arrow-down-up" => TEAL,
        "clipboard-paste" | "panel-right" | "columns-2" => PURPLE,
        "text-cursor-input" | "pencil" | "list-filter" | "filter" => AMBER,
        "trash" | "trash-2" => RED,
        "wrench" | "settings" | "info" => GREY,
        "layout-grid" | "search" | "eye" | "eye-off" | "undo" | "undo-2" | "redo" | "redo-2" => BLUE,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_of_an_outline_icon_is_widened_once() {
        let svg = b"<svg stroke=\"currentColor\"\n  stroke-width=\"2\"\n  stroke-linecap=\"round\"><path d=\"M19 12H5\" /></svg>";
        let bold = bolder(svg).unwrap();
        let text = String::from_utf8(bold).unwrap();
        assert!(text.contains("stroke-width=\"2.6\"") && !text.contains("stroke-width=\"2\""));
        assert!(text.ends_with("<path d=\"M19 12H5\" /></svg>") && text.starts_with("<svg stroke=\"currentColor\""));
        assert_eq!(bolder(b"<svg fill=\"currentColor\"><path d=\"M0 0\"/></svg>"), None);
        assert_eq!(bolder(b"<svg stroke-width=\"20\"/>"), None, "another width is left alone");
        assert_eq!(bolder(b""), None);
    }

    #[test]
    fn actions_of_a_kind_share_a_colour() {
        assert_eq!(tint("arrow-left"), tint("arrow-up"));
        assert_eq!(tint("trash-2"), Some(0xE5484D));
        assert_ne!(tint("scissors"), tint("copy"));
        assert_ne!(tint("copy"), tint("clipboard-paste"));
        assert_eq!(tint("ellipsis"), None);
    }
}
