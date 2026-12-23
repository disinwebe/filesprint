//! FileSprint: the layout of a "Shell IDList Array" (a `CIDA`), the form in which File Explorer names the items it copies or
//! drags: a count, then the offsets of the folder's item id list and of each item's own, then the lists themselves.
//!
//! WHY: File Explorer also offers the items as plain paths (`CF_HDROP`), and that was all FileSprint read. For an item whose
//! path is longer than 260 characters Explorer lists that format but cannot fill it ("The data area passed to a system call
//! is too small"), so a paste or a drop of such files from Explorer did nothing. The id lists are always there; the paths are
//! asked of the shell from them (`rf_win::clipboard::id_list_paths`).

/// Where the lists start in `cida`: the folder's first, then each item's. `None` when the block is not such an array (too
/// short, an offset outside it, a list that does not end inside it, or no item).
pub fn offsets(cida: &[u8]) -> Option<Vec<usize>> {
    let word = |at: usize| -> Option<usize> { Some(u32::from_le_bytes(cida.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize) };
    let count = word(0)?;
    if count == 0 || count > 1_000_000 {
        return None;
    }
    let head = 4usize.checked_add(count.checked_add(1)?.checked_mul(4)?)?;
    if head > cida.len() {
        return None;
    }
    let mut out = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let at = word(4 + 4 * i)?;
        if at < head || !list_ends_inside(cida, at) {
            return None;
        }
        out.push(at);
    }
    Some(out)
}

/// An item id list is ids one after another, each led by its length in two bytes, and ended by a length of zero.
fn list_ends_inside(cida: &[u8], mut at: usize) -> bool {
    loop {
        let Some(len) = cida.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize) else { return false };
        if len == 0 {
            return true;
        }
        if len < 2 {
            return false;
        }
        at += len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(ids: &[&[u8]]) -> Vec<u8> {
        let mut v = Vec::new();
        for id in ids {
            v.extend_from_slice(&((id.len() + 2) as u16).to_le_bytes());
            v.extend_from_slice(id);
        }
        v.extend_from_slice(&[0, 0]);
        v
    }

    fn cida(lists: &[Vec<u8>]) -> Vec<u8> {
        let n = lists.len() as u32 - 1;
        let mut out = n.to_le_bytes().to_vec();
        let mut at = 4 + 4 * lists.len() as u32;
        for l in lists {
            out.extend_from_slice(&at.to_le_bytes());
            at += l.len() as u32;
        }
        for l in lists {
            out.extend_from_slice(l);
        }
        out
    }

    #[test]
    fn the_folder_and_each_item() {
        let folder = list(&[b"drive", b"projects"]);
        let c = cida(&[folder.clone(), list(&[b"a.pdf"]), list(&[b"b.dwg"])]);
        let o = offsets(&c).unwrap();
        assert_eq!(o.len(), 3);
        assert_eq!(o[0], 16);
        assert_eq!(&c[o[0]..o[0] + folder.len()], &folder[..]);
        assert_eq!(o[2] - o[1], list(&[b"a.pdf"]).len());
        // the desktop as the folder: an empty list
        assert_eq!(offsets(&cida(&[list(&[]), list(&[b"x"])])).map(|o| o.len()), Some(2));
    }

    #[test]
    fn what_is_not_an_array_is_refused() {
        assert_eq!(offsets(&[]), None);
        assert_eq!(offsets(&[0, 0, 0, 0]), None, "no item");
        assert_eq!(offsets(&[2, 0, 0, 0, 16, 0, 0, 0]), None, "offsets cut short");
        let good = cida(&[list(&[b"f"]), list(&[b"a"])]);
        assert_eq!(offsets(&good[..good.len() - 1]), None, "a list without its end");
        let mut outside = good.clone();
        outside[8..12].copy_from_slice(&9999u32.to_le_bytes());
        assert_eq!(offsets(&outside), None);
        let mut into_head = good.clone();
        into_head[4..8].copy_from_slice(&2u32.to_le_bytes());
        assert_eq!(offsets(&into_head), None);
        assert_eq!(offsets(&[0xFF; 64]), None);
    }
}
