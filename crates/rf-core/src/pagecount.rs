//! FileSprint: how many pages a document has, for the "Pages" column: a PDF's pages, a Word document's pages (as Word last
//! saved the number) and a PowerPoint file's slides. Read from the file itself, without the program that made it.
//!
//! A PDF keeps its pages in a tree of `/Type /Pages` nodes; each says how many pages are under it (`/Count`), so the root's
//! is the document's. The nodes are in the file as text, or (PDF 1.5 and later, most files written today) inside compressed
//! object streams, which are inflated and read the same way. An encrypted file's streams cannot be read: no number then.

use std::io::Read;
use std::path::Path;

/// File types whose pages are counted (lower case, no dot).
pub const EXTENSIONS: &[&str] = &["pdf", "docx", "docm", "pptx", "pptm"];

/// The largest PDF read for its page count, and the most one object stream may inflate to.
const PDF_MAX: u64 = 256 << 20;
const INFLATE_MAX: u64 = 64 << 20;

pub fn is_counted_ext(ext: &str) -> bool {
    EXTENSIONS.iter().any(|e| e.eq_ignore_ascii_case(ext))
}

/// The pages of the document at `path` (the slides of a presentation); `None` for other files and for documents that do not
/// say (an encrypted PDF, a Word file written by a program that leaves the number out).
pub fn count(path: &Path) -> Option<u32> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => {
            let file = std::fs::File::open(path).ok()?;
            if file.metadata().ok()?.len() > PDF_MAX {
                return None;
            }
            let mut bytes = Vec::new();
            file.take(PDF_MAX).read_to_end(&mut bytes).ok()?;
            pdf_pages(&bytes)
        }
        "docx" | "docm" => office(path, "Pages"),
        "pptx" | "pptm" => office(path, "Slides"),
        _ => None,
    }
}

/// `<Pages>12</Pages>` (or `Slides`) of `docProps/app.xml` in an Office file.
fn office(path: &Path, tag: &str) -> Option<u32> {
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(std::fs::File::open(path).ok()?)).ok()?;
    let mut xml = String::new();
    zip.by_name("docProps/app.xml").ok()?.take(1 << 20).read_to_string(&mut xml).ok()?;
    office_number(&xml, tag)
}

fn office_number(xml: &str, tag: &str) -> Option<u32> {
    let open = format!("<{tag}>");
    let at = xml.find(&open)? + open.len();
    let end = xml[at..].find('<')?;
    xml[at..at + end].trim().parse().ok().filter(|n| *n > 0)
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n' | 0x0C | 0)
}

/// Ends a PDF name: white space or a delimiter.
fn ends_name(c: Option<&u8>) -> bool {
    c.is_none_or(|c| is_space(*c) || matches!(c, b'/' | b'<' | b'>' | b'[' | b']' | b'(' | b')' | b'%'))
}

/// The dictionary (`<< … >>`) that holds position `at`: where it opens and where it closes.
fn enclosing_dict(b: &[u8], at: usize) -> Option<(usize, usize)> {
    let (mut i, mut depth, floor) = (at, 0usize, at.saturating_sub(4 << 20));
    let start = loop {
        if i < floor + 2 {
            return None;
        }
        i -= 1;
        match &b[i - 1..=i] {
            b">>" => {
                depth += 1;
                i -= 1;
            }
            b"<<" if depth == 0 => break i - 1,
            b"<<" => {
                depth -= 1;
                i -= 1;
            }
            _ => {}
        }
    };
    let (mut i, mut depth) = (start + 2, 1usize);
    while i + 1 < b.len() {
        match &b[i..i + 2] {
            b"<<" => {
                depth += 1;
                i += 2;
            }
            b">>" => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return Some((start, i));
                }
            }
            _ => i += 1,
        }
    }
    None
}

/// The number after `/Count` among the dictionary's own entries (not those of a dictionary inside it).
fn own_count(dict: &[u8]) -> Option<u32> {
    let (mut i, mut depth) = (2usize, 1usize);
    while i + 1 < dict.len() {
        match &dict[i..i + 2] {
            b"<<" => {
                depth += 1;
                i += 2;
            }
            b">>" => {
                depth -= 1;
                i += 2;
            }
            _ if depth == 1 && dict[i..].starts_with(b"/Count") && ends_name(dict.get(i + 6)) => {
                let rest = &dict[i + 6..];
                let from = rest.iter().position(|c| !is_space(*c))?;
                let digits = rest[from..].iter().take_while(|c| c.is_ascii_digit()).count();
                let n: u32 = std::str::from_utf8(&rest[from..from + digits]).ok()?.parse().ok()?;
                // ("12 0 R": the number is kept in another object, which is not followed)
                let after = &rest[from + digits..];
                let next = after.iter().position(|c| !is_space(*c)).map(|p| &after[p..]).unwrap_or(&[]);
                let reference = next.first().is_some_and(u8::is_ascii_digit);
                return (!reference).then_some(n);
            }
            _ => i += 1,
        }
    }
    None
}

/// The largest `/Count` of the `/Type /Pages` nodes written in `b` (the root's, which counts every page).
fn pages_in(b: &[u8]) -> Option<u32> {
    let mut best: Option<u32> = None;
    for at in memchr::memmem::find_iter(b, b"/Pages") {
        if !ends_name(b.get(at + 6)) {
            continue;
        }
        // "/Type /Pages", "/Type/Pages"
        let before = &b[..at];
        let name_end = before.iter().rposition(|c| !is_space(*c)).map_or(0, |p| p + 1);
        if !before[..name_end].ends_with(b"/Type") {
            continue;
        }
        let Some((start, end)) = enclosing_dict(b, at) else { continue };
        if let Some(n) = own_count(&b[start..end]) {
            best = Some(best.map_or(n, |m| m.max(n)));
        }
    }
    best
}

/// The same from the compressed object streams of `b`.
fn pages_in_object_streams(b: &[u8]) -> Option<u32> {
    let mut best: Option<u32> = None;
    for at in memchr::memmem::find_iter(b, b"/ObjStm") {
        let Some((_, dict_end)) = enclosing_dict(b, at) else { continue };
        let after = &b[dict_end..];
        let Some(word) = memchr::memmem::find(&after[..after.len().min(64)], b"stream") else { continue };
        let mut data = &after[word + 6..];
        data = data.strip_prefix(b"\r\n").or_else(|| data.strip_prefix(b"\n")).or_else(|| data.strip_prefix(b"\r")).unwrap_or(data);
        let end = memchr::memmem::find(data, b"endstream").unwrap_or(data.len());
        let mut text = Vec::new();
        // (what inflates before an error is still read: a stream cut short keeps its first objects)
        let _ = flate2::read::ZlibDecoder::new(&data[..end]).take(INFLATE_MAX).read_to_end(&mut text);
        if let Some(n) = pages_in(&text) {
            best = Some(best.map_or(n, |m| m.max(n)));
        }
    }
    best
}

/// `/N 12` of the linearization dictionary at the start of a file written for the web.
fn linearized(b: &[u8]) -> Option<u32> {
    let head = &b[..b.len().min(2048)];
    let at = memchr::memmem::find(head, b"/Linearized")?;
    let (start, end) = enclosing_dict(head, at)?;
    let dict = &head[start..end];
    let n = memchr::memmem::find_iter(dict, b"/N").find(|p| ends_name(dict.get(p + 2)))?;
    let rest = &dict[n + 2..];
    let from = rest.iter().position(|c| !is_space(*c))?;
    let digits = rest[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    std::str::from_utf8(&rest[from..from + digits]).ok()?.parse().ok()
}

/// The pages of the PDF whose bytes are `b`.
pub fn pdf_pages(b: &[u8]) -> Option<u32> {
    if !b[..b.len().min(1024)].windows(5).any(|w| w == b"%PDF-") {
        return None;
    }
    let written = pages_in(b);
    let packed = pages_in_object_streams(b);
    match (written, packed) {
        (Some(a), Some(c)) => Some(a.max(c)),
        (a, c) => a.or(c).or_else(|| linearized(b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_of_the_page_tree_counts_the_pages() {
        let pdf = b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n2 0 obj\n<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 5 >>\nendobj\n\
            3 0 obj\n<</Type/Pages/Parent 2 0 R/Kids[4 0 R 5 0 R]/Count 2>>\nendobj\n4 0 obj\n<< /Type /Page /Parent 3 0 R /Resources << /Count 99 >> >>\nendobj\n";
        assert_eq!(pdf_pages(pdf), Some(5));
        assert_eq!(pdf_pages(b"%PDF-1.7\n1 0 obj\n<</Count 1/Kids[2 0 R]/Type/Pages>>\nendobj"), Some(1), "the type after the count");
        assert_eq!(pdf_pages(b"%PDF-1.7\n1 0 obj\n<</Type/Pages/Kids[2 0 R]/Resources<</Count 7>>/Count 3>>\nendobj"), Some(3), "its own count only");
        assert_eq!(pdf_pages(b"not a pdf << /Type /Pages /Count 3 >>"), None);
        assert_eq!(pdf_pages(b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj"), None, "a reference to the tree is not the tree");
        assert_eq!(pdf_pages(b"%PDF-1.4\n<< /Type /Pages /Count 9 0 R >>"), None, "a count kept in another object");
        assert_eq!(pdf_pages(b""), None);
    }

    #[test]
    fn a_page_tree_inside_a_compressed_object_stream() {
        use std::io::Write;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(b"2 0 3 40 <</Type/Catalog/Pages 3 0 R>> <</Type/Pages/Kids[4 0 R]/Count 42>>").unwrap();
        let packed = z.finish().unwrap();
        let mut pdf = b"%PDF-1.5\n1 0 obj\n<</Type/ObjStm/N 2/First 9/Filter/FlateDecode/Length 99>>\nstream\r\n".to_vec();
        pdf.extend_from_slice(&packed);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
        assert_eq!(pdf_pages(&pdf), Some(42));
    }

    #[test]
    fn a_linearized_file_says_it_at_the_start_and_office_files_in_their_properties() {
        assert_eq!(pdf_pages(b"%PDF-1.6\n1 0 obj\n<</Linearized 1/L 1234/O 3/E 99/N 17/T 1000/H [ 10 20 ]>>\nendobj\n"), Some(17));
        assert_eq!(office_number("<Properties><Template>x</Template><Pages>12</Pages><Words>3</Words></Properties>", "Pages"), Some(12));
        assert_eq!(office_number("<Properties><Slides>30</Slides></Properties>", "Slides"), Some(30));
        assert_eq!(office_number("<Properties><Pages>0</Pages></Properties>", "Pages"), None);
        assert_eq!(office_number("<Properties/>", "Pages"), None);
        assert!(is_counted_ext("PDF") && is_counted_ext("docx") && !is_counted_ext("dwg"));
    }
}
