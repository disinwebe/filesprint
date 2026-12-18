//! The preview picture AutoCAD saves inside a drawing (`.dwg`): where it is. Pure: the caller reads the bytes.
//!
//! A DWG file starts with its version (`AC1015`, `AC1032` ...). The four bytes at 0x0D are the place of the preview section in
//! the file. That section is: a 16-byte sentinel, the section's size (4 bytes), the number of pictures (1 byte), and for each
//! picture a code (1 byte: 1 = header data, 2 = a bitmap without its file header, 3 = a WMF, 6 = a PNG, written by AutoCAD
//! 2013 and later), its place in the file (4 bytes, from the start of the file) and its size (4 bytes). Numbers are little-endian.

/// Where the preview section's place is written.
pub const SEEKER_AT: u64 = 0x0D;
const SENTINEL: [u8; 16] = [0x1F, 0x25, 0x6D, 0x07, 0xD4, 0x36, 0x28, 0x28, 0x9D, 0x57, 0xCA, 0x3F, 0x9D, 0x44, 0x10, 0x2B];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A device-independent bitmap: a BMP file without its 14-byte file header.
    Bitmap,
    Png,
}

/// The picture in the preview section: its kind, its place in the file and its size. `section` is the file's bytes from the
/// section's start on (its first few hundred bytes are enough). The PNG is taken when there is one (it is the larger picture).
pub fn locate(section: &[u8]) -> Option<(Kind, u64, u64)> {
    if section.len() < 21 || section[..16] != SENTINEL {
        return None;
    }
    let count = section[20] as usize;
    let mut found: Option<(Kind, u64, u64)> = None;
    for i in 0..count {
        let at = 21 + i * 9;
        let entry = section.get(at..at + 9)?;
        let start = u32::from_le_bytes([entry[1], entry[2], entry[3], entry[4]]) as u64;
        let size = u32::from_le_bytes([entry[5], entry[6], entry[7], entry[8]]) as u64;
        if size == 0 {
            continue;
        }
        match entry[0] {
            6 => return Some((Kind::Png, start, size)),
            2 if found.is_none() => found = Some((Kind::Bitmap, start, size)),
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(entries: &[(u8, u32, u32)]) -> Vec<u8> {
        let mut s = SENTINEL.to_vec();
        s.extend_from_slice(&0u32.to_le_bytes());
        s.push(entries.len() as u8);
        for (code, start, size) in entries {
            s.push(*code);
            s.extend_from_slice(&start.to_le_bytes());
            s.extend_from_slice(&size.to_le_bytes());
        }
        s
    }

    #[test]
    fn the_bitmap_is_found_after_the_header_entry() {
        assert_eq!(locate(&section(&[(1, 0x200, 80), (2, 0x250, 9000)])), Some((Kind::Bitmap, 0x250, 9000)));
    }

    #[test]
    fn a_png_is_taken_before_a_bitmap() {
        assert_eq!(locate(&section(&[(1, 0x200, 80), (2, 0x250, 9000), (6, 0x3000, 40000)])), Some((Kind::Png, 0x3000, 40000)));
    }

    #[test]
    fn no_picture_no_sentinel_or_a_cut_section_gives_none() {
        assert_eq!(locate(&section(&[(1, 0x200, 80), (3, 0x250, 9000)])), None);
        assert_eq!(locate(&section(&[(2, 0x250, 0)])), None);
        assert_eq!(locate(&[0u8; 64]), None);
        let mut cut = section(&[(1, 0x200, 80), (2, 0x250, 9000)]);
        cut.truncate(25);
        assert_eq!(locate(&cut), None);
    }
}
