//! FileSprint: where the preview picture is in the summary information of an OLE compound file. MicroStation saves one in a
//! V8 DGN file when the file is closed (a capture of the lowest open view), in the `\u{5}SummaryInformation` stream, as the
//! thumbnail property the Office programs use too. This finds the picture in that stream's bytes; reading the stream out of
//! the file and decoding the picture are the caller's.
//!
//! The stream is a property set: a header (byte order FFFE, format, system, class id, number of sections), then for the
//! first section its format id and offset; the section is its size, the number of properties, an (id, offset) pair for each,
//! and the values. The thumbnail is property 17, of type VT_CF (0x47): a size, a clipboard format tag, the data. The data is
//! a device independent bitmap, a metafile that carries one, or a PNG or JPEG file, depending on the program and its version,
//! so the picture is looked for in the data rather than trusted to be of one kind.

/// What the picture is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A PNG or JPEG file.
    File,
    /// A Windows bitmap without its file header (BITMAPINFOHEADER, palette, pixels).
    Dib,
}

const THUMBNAIL: u32 = 17;
const VT_CF: u32 = 0x47;

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// The thumbnail property's data in the stream `s`: where it starts and ends.
fn thumbnail(s: &[u8]) -> Option<(usize, usize)> {
    if u16_at(s, 0)? != 0xFFFE || u32_at(s, 24)? == 0 {
        return None;
    }
    let section = u32_at(s, 44)? as usize;
    let count = u32_at(s, section.checked_add(4)?)? as usize;
    for i in 0..count.min(4096) {
        let pair = section.checked_add(8)?.checked_add(i.checked_mul(8)?)?;
        if u32_at(s, pair)? != THUMBNAIL {
            continue;
        }
        let at = section.checked_add(u32_at(s, pair + 4)? as usize)?;
        if u32_at(s, at)? & 0xFFFF != VT_CF {
            return None;
        }
        // (the size counts what follows it: the format tag and the data)
        let size = u32_at(s, at + 4)? as usize;
        let start = at + 8;
        let end = start.checked_add(size)?.min(s.len());
        return (end > start).then_some((start, end));
    }
    None
}

/// Does a BITMAPINFOHEADER start at `at`? (40 bytes; a size that a preview can have; one plane; a colour depth that exists.)
fn is_dib(d: &[u8], at: usize) -> bool {
    let ok = || -> Option<bool> {
        let (w, h) = (u32_at(d, at + 4)? as i32, u32_at(d, at + 8)? as i32);
        let (planes, bits, compression) = (u16_at(d, at + 12)?, u16_at(d, at + 14)?, u32_at(d, at + 16)?);
        Some(
            u32_at(d, at)? == 40
                && (1..=8192).contains(&w)
                && (1..=8192).contains(&h.unsigned_abs())
                && planes == 1
                && matches!(bits, 1 | 4 | 8 | 16 | 24 | 32)
                && matches!(compression, 0 | 3)
                // (the pixels are there: no fewer bytes follow than the rows need)
                && d.len() - at >= 40 + ((w as usize * bits as usize + 31) / 32 * 4) * h.unsigned_abs() as usize,
        )
    };
    ok().unwrap_or(false)
}

/// The preview picture in the bytes of a `SummaryInformation` stream: what it is and where it starts (it runs to the end of
/// the thumbnail's data, which is the second number). `None` when the stream has no thumbnail or it holds no picture we read
/// (a metafile of drawn lines).
pub fn locate(stream: &[u8]) -> Option<(Kind, usize, usize)> {
    let (start, end) = thumbnail(stream)?;
    let d = &stream[..end];
    // (within the first bytes: after the format tag, or a metafile's headers and its one bitmap record)
    let scan_to = end.min(start + 4096);
    for at in start..scan_to {
        let rest = &d[at..];
        if rest.starts_with(b"\x89PNG\r\n\x1a\n") || rest.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Some((Kind::File, at, end));
        }
        if is_dib(d, at) {
            return Some((Kind::Dib, at, end));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A summary information stream with a title (property 2) and the given thumbnail data.
    fn stream(thumb: &[u8]) -> Vec<u8> {
        let mut s = vec![0xFE, 0xFF, 0, 0, 2, 0, 2, 0];
        s.extend_from_slice(&[0u8; 16]);
        s.extend_from_slice(&1u32.to_le_bytes());
        s.extend_from_slice(&[0xE0; 16]);
        s.extend_from_slice(&48u32.to_le_bytes());
        // the section: size, 2 properties, their (id, offset), the values
        let title: [u8; 12] = [0x1E, 0, 0, 0, 4, 0, 0, 0, b'a', b'b', b'c', 0];
        let mut sec = Vec::new();
        sec.extend_from_slice(&0u32.to_le_bytes());
        sec.extend_from_slice(&2u32.to_le_bytes());
        sec.extend_from_slice(&2u32.to_le_bytes());
        sec.extend_from_slice(&24u32.to_le_bytes());
        sec.extend_from_slice(&17u32.to_le_bytes());
        sec.extend_from_slice(&36u32.to_le_bytes());
        sec.extend_from_slice(&title);
        sec.extend_from_slice(&VT_CF.to_le_bytes());
        sec.extend_from_slice(&(thumb.len() as u32).to_le_bytes());
        sec.extend_from_slice(thumb);
        s.extend_from_slice(&sec);
        s
    }

    fn dib(w: i32, h: i32) -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&40u32.to_le_bytes());
        d.extend_from_slice(&w.to_le_bytes());
        d.extend_from_slice(&h.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&24u16.to_le_bytes());
        d.extend_from_slice(&[0u8; 24]);
        d.extend(std::iter::repeat_n(0x80u8, ((w as usize * 24 + 31) / 32 * 4) * h as usize));
        d
    }

    #[test]
    fn a_bitmap_after_the_clipboard_format_tag() {
        // tag -1 (a Windows format), format 8 (CF_DIB), the bitmap
        let mut t = Vec::new();
        t.extend_from_slice(&(-1i32).to_le_bytes());
        t.extend_from_slice(&8u32.to_le_bytes());
        t.extend_from_slice(&dib(96, 64));
        let s = stream(&t);
        let (kind, at, end) = locate(&s).unwrap();
        assert_eq!((kind, end), (Kind::Dib, s.len()));
        assert_eq!(u32_at(&s, at), Some(40));
        assert_eq!(u32_at(&s, at + 4), Some(96));
    }

    #[test]
    fn a_bitmap_inside_a_metafile_and_a_png() {
        // format 3 (a metafile picture): its headers and record words, then the bitmap of its one record
        let mut t = Vec::new();
        t.extend_from_slice(&(-1i32).to_le_bytes());
        t.extend_from_slice(&3u32.to_le_bytes());
        t.extend_from_slice(&[8, 0, 0x60, 0, 0x40, 0, 0, 0]);
        t.extend_from_slice(&[1, 0, 9, 0, 0, 3, 0x50, 0, 0, 0, 0, 0, 0x40, 0, 0, 0, 0, 0]);
        t.extend_from_slice(&[0x40, 0, 0, 0, 0x43, 0x0F, 0x20, 0, 0xCC, 0, 0, 0, 64, 0, 96, 0, 0, 0, 0, 0, 64, 0, 96, 0, 0, 0, 0, 0]);
        t.extend_from_slice(&dib(96, 64));
        let s = stream(&t);
        let (kind, at, _) = locate(&s).unwrap();
        assert_eq!(kind, Kind::Dib);
        assert_eq!(u32_at(&s, at + 8), Some(64));

        let mut t = Vec::new();
        t.extend_from_slice(&(-1i32).to_le_bytes());
        t.extend_from_slice(&0u32.to_le_bytes());
        t.extend_from_slice(b"\x89PNG\r\n\x1a\nrest of the file");
        let s = stream(&t);
        assert_eq!(locate(&s).map(|(k, _, _)| k), Some(Kind::File));
    }

    #[test]
    fn no_thumbnail_or_no_picture_is_none() {
        assert_eq!(locate(&[]), None);
        assert_eq!(locate(&[0u8; 200]), None);
        // a thumbnail of drawn lines only
        let mut t = Vec::new();
        t.extend_from_slice(&(-1i32).to_le_bytes());
        t.extend_from_slice(&3u32.to_le_bytes());
        t.extend_from_slice(&[7u8; 300]);
        assert_eq!(locate(&stream(&t)), None);
        // a header that says 40 but has no pixels behind it
        let mut t = Vec::new();
        t.extend_from_slice(&(-1i32).to_le_bytes());
        t.extend_from_slice(&8u32.to_le_bytes());
        t.extend_from_slice(&dib(96, 64)[..200]);
        assert_eq!(locate(&stream(&t)), None);
        // a stream cut short in the property table
        let s = stream(&[1, 2, 3, 4]);
        assert_eq!(locate(&s[..60]), None);
    }
}
