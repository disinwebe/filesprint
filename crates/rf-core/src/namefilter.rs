//! What a search text asks of a file's name: a part of the name (or a `*`/`?` pattern), and, with `ext:`, its extension.
//!
//! `ext:pdf`, `ext:.pdf`, `ext:jpg,png` and `ext:jpg;png` name extensions; the words beside it are the name part as before
//! (`rapor ext:pdf,docx`). A text may hold several `ext:` words: their extensions add up. `-ext:lnk` leaves those extensions
//! out (issue 1068: the Desktop folder without its shortcuts); it goes with `ext:` and with a name part alike. The filter of the open folder, the search
//! of the subfolders on the disk and the one in the name index all read a text through this, so the three agree. (`kind:video` is
//! turned into such a list by the app before it gets here: which extensions a kind has is the app's table.)

/// The parts of a search text (see the module).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NameFilter {
    /// What is left for the name, trimmed: a substring, or a pattern when it holds `*` or `?`. Empty: every name.
    pub name: String,
    /// The extensions asked for, lower case, without the dot. Empty: any.
    pub exts: Vec<String>,
    /// The extensions left out (`-ext:` words), the same way.
    pub not_exts: Vec<String>,
}

/// Does `text` hold an `ext:` word? (The cheap question, asked before [`parse`] where every name of a folder is tested.)
pub fn has_ext_word(text: &str) -> bool {
    text.split_whitespace().any(|w| ext_list(w).is_some())
}

/// The list of an `ext:` word and whether it leaves them out (`-ext:`); `None` for any other word, and for `ext:` with nothing
/// after it: that is a name being typed.
fn ext_list(word: &str) -> Option<(bool, &str)> {
    let (out, word) = match word.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, word),
    };
    let head = word.get(..4)?;
    let rest = &word[4..];
    (head.eq_ignore_ascii_case("ext:") && !rest.trim_matches(['.', ',', ';', '=']).is_empty()).then_some((out, rest))
}

/// FileSprint: several things searched for at once. `*.pdf; *.dwg`, `SA-22*|PA-22*`, `valve; pump`, `valve OR pump`: the
/// parts a text is made of when `;`, `|` or the word `OR` (in capitals) stand between them, trimmed, the empty ones left out.
/// A text without them is its one part, and so is a text with an `ext:` word (its list is written with `;` too). A name is
/// found when one of the parts finds it. (A part may still hold `AND` and `NOT`: see [`clauses`].)
pub fn alternatives(text: &str) -> Vec<String> {
    if has_ext_word(text) || !(text.contains([';', '|']) || has_word(text, "OR")) {
        return vec![text.trim().to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    for piece in text.split([';', '|']) {
        let mut words: Vec<&str> = Vec::new();
        for w in piece.split_whitespace() {
            if w == "OR" {
                if !words.is_empty() {
                    parts.push(words.join(" "));
                    words.clear();
                }
            } else {
                words.push(w);
            }
        }
        if !words.is_empty() {
            parts.push(words.join(" "));
        }
    }
    if parts.is_empty() { vec![String::new()] } else { parts }
}

/// Is `word` (`AND`, `OR`, `NOT`, in capitals) one of the words of `text`?
fn has_word(text: &str, word: &str) -> bool {
    text.split_whitespace().any(|w| w == word)
}

/// FileSprint: does `text` ask for more than one thing (`a; b`, `a OR b`, `a AND b`, `a NOT b`)? Such a text is ours to
/// search: Windows' own search reads it differently.
pub fn is_compound(text: &str) -> bool {
    !has_ext_word(text) && (text.contains([';', '|']) || ["AND", "OR", "NOT"].iter().any(|w| has_word(text, w)))
}

/// FileSprint: what one part of a search (see [`alternatives`]) asks of a name: every text of the first list is in it, none
/// of the second. `valve AND pump` asks for both, `valve NOT old` for the first without the second, `NOT *.bak` for any name
/// but those. The words are read in capitals only, so a name with "and" in it is searched as before; a part without them is
/// its one text, and so is a part with an `ext:` word.
pub fn clauses(part: &str) -> (Vec<String>, Vec<String>) {
    if has_ext_word(part) || !(has_word(part, "AND") || has_word(part, "NOT")) {
        return (vec![part.trim().to_string()], Vec::new());
    }
    let (mut all, mut none): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut words: Vec<&str> = Vec::new();
    let mut negated = false;
    let mut flush = |words: &mut Vec<&str>, negated: bool| {
        if !words.is_empty() {
            if negated { &mut none } else { &mut all }.push(words.join(" "));
            words.clear();
        }
    };
    for w in part.split_whitespace() {
        match w {
            "AND" => {
                flush(&mut words, negated);
                negated = false;
            }
            "NOT" => {
                flush(&mut words, negated);
                negated = true;
            }
            _ => words.push(w),
        }
    }
    flush(&mut words, negated);
    (all, none)
}

/// FileSprint: does `name` answer the whole search `text` ([`alternatives`], each read through [`clauses`])? `one` says
/// whether a single text (a part of a name, or a `*`/`?` pattern) finds a name. An empty text finds every name.
pub fn found(text: &str, name: &str, one: &dyn Fn(&str, &str) -> bool) -> bool {
    alternatives(text).iter().any(|part| {
        let (all, none) = clauses(part);
        all.iter().all(|t| t.is_empty() || one(t, name)) && !none.iter().any(|t| !t.is_empty() && one(t, name))
    })
}

/// FileSprint: a list of search terms, one on each line (typed, pasted from a spreadsheet column, or read from a text file),
/// as the one search text that finds a name matching any of them. Empty lines are left out and a term is kept once. A tab
/// ends a term (a pasted row of several columns gives its first), and quotation marks around a term are taken off.
pub fn from_lines(lines: &str) -> String {
    let mut terms: Vec<&str> = Vec::new();
    for line in lines.lines() {
        let t = line.split('\t').next().unwrap_or("").trim().trim_matches('"').trim();
        if !t.is_empty() && !terms.iter().any(|k| k.eq_ignore_ascii_case(t)) {
            terms.push(t);
        }
    }
    terms.join("; ")
}

/// The other way ([`from_lines`]): a search text as its terms, one on each line.
pub fn to_lines(text: &str) -> String {
    if has_ext_word(text) {
        return text.trim().to_string();
    }
    text.split([';', '|']).map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n")
}

pub fn parse(text: &str) -> NameFilter {
    let (mut exts, mut not_exts): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut name: Vec<&str> = Vec::new();
    for word in text.split_whitespace() {
        match ext_list(word) {
            Some((out, list)) => {
                let exts = if out { &mut not_exts } else { &mut exts };
                // ("ext:=pdf" too: Windows' own search writes its filters with "=")
                for e in list.trim_start_matches('=').split([',', ';']) {
                    use unicode_normalization::UnicodeNormalization as _;
                    let e: String = e.trim().trim_start_matches(['*', '.']).nfc().flat_map(char::to_lowercase).collect();
                    if !e.is_empty() && !exts.contains(&e) {
                        exts.push(e);
                    }
                }
            }
            None => name.push(word),
        }
    }
    NameFilter { name: name.join(" "), exts, not_exts }
}

impl NameFilter {
    /// Is the extension of `name` one of those asked for (any, when none was)? A name with no extension, and one that is only an
    /// extension (`.gitignore`), has none.
    /// And not one of those left out.
    pub fn ext_ok(&self, name: &str) -> bool {
        if self.exts.is_empty() && self.not_exts.is_empty() {
            return true;
        }
        let ext = match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => ext,
            // no extension: not one asked for, and not one left out
            _ => return self.exts.is_empty(),
        };
        let lower = (!ext.is_ascii()).then(|| {
            use unicode_normalization::UnicodeNormalization as _;
            ext.nfc().flat_map(char::to_lowercase).collect::<String>()
        });
        // (an ASCII extension, nearly every one, is compared as it is, with nothing made for it: this runs for every name in the list)
        let one_of = |list: &[String]| match &lower {
            None => list.iter().any(|e| e.eq_ignore_ascii_case(ext)),
            Some(l) => list.iter().any(|e| e == l),
        };
        !one_of(&self.not_exts) && (self.exts.is_empty() || one_of(&self.exts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_with_semicolons_or_bars_is_several_searches() {
        assert_eq!(alternatives("*.pdf; *.dwg"), ["*.pdf", "*.dwg"]);
        assert_eq!(alternatives("SA-22*|PA-22* ; valve"), ["SA-22*", "PA-22*", "valve"]);
        assert_eq!(alternatives("  report  "), ["report"]);
        assert_eq!(alternatives("a;;b;"), ["a", "b"]);
        assert_eq!(alternatives(";"), [""]);
        assert_eq!(alternatives("plan ext:jpg;png"), ["plan ext:jpg;png"], "an ext: list keeps its semicolons");
    }

    #[test]
    fn the_words_and_or_not_in_capitals_join_texts() {
        assert_eq!(alternatives("valve OR pump"), ["valve", "pump"]);
        assert_eq!(alternatives("gate valve OR pump; *.dwg"), ["gate valve", "pump", "*.dwg"]);
        assert_eq!(alternatives("Black or white"), ["Black or white"], "small letters: a name");
        assert_eq!(clauses("valve AND pump"), (vec!["valve".to_string(), "pump".to_string()], vec![]));
        assert_eq!(clauses("valve NOT old AND *.pdf"), (vec!["valve".to_string(), "*.pdf".to_string()], vec!["old".to_string()]));
        assert_eq!(clauses("NOT *.bak"), (vec![], vec!["*.bak".to_string()]));
        assert_eq!(clauses("rock and roll"), (vec!["rock and roll".to_string()], vec![]));
        assert!(is_compound("a AND b") && is_compound("a;b") && is_compound("NOT x") && !is_compound("sand") && !is_compound("x ext:a;b"));
        let one = |t: &str, n: &str| n.to_lowercase().contains(&t.to_lowercase());
        assert!(found("valve AND pump", "Pump valve list.xlsx", &one));
        assert!(!found("valve AND pump", "valve list.xlsx", &one));
        assert!(found("valve NOT old", "valve list.xlsx", &one) && !found("valve NOT old", "valve list OLD.xlsx", &one));
        assert!(found("valve AND pump OR motor", "motor.pdf", &one) && !found("valve AND pump OR motor", "valve.pdf", &one));
        assert!(found("NOT old", "new.txt", &one) && !found("NOT old", "old.txt", &one));
        assert!(found("", "anything", &one) && found("plain", "a plain name", &one));
    }

    #[test]
    fn a_list_of_lines_is_one_search_text_and_back() {
        assert_eq!(from_lines("SA-2200009\r\n\n  PA-22*  \n\"SA-2200010\"\tRev B\nsa-2200009\n"), "SA-2200009; PA-22*; SA-2200010");
        assert_eq!(from_lines("  \n\n"), "");
        assert_eq!(to_lines("SA-2200009; PA-22*|x"), "SA-2200009\nPA-22*\nx");
        assert_eq!(alternatives(&from_lines("a\nb AND c\n")), ["a", "b AND c"]);
    }

    #[test]
    fn ext_words_are_taken_out_of_the_text() {
        assert_eq!(parse("rapor ext:pdf"), NameFilter { name: "rapor".into(), exts: vec!["pdf".into()], not_exts: vec![] });
        assert_eq!(parse("ext:.JPG,png;*.gif  yaz tatili"), NameFilter { name: "yaz tatili".into(), exts: vec!["jpg".into(), "png".into(), "gif".into()], not_exts: vec![] });
        assert_eq!(parse("EXT:=mp4 ext:mov ext:mp4").exts, ["mp4", "mov"], "several words add up, each extension once");
        // nothing to take out
        assert_eq!(parse("  my text.txt "), NameFilter { name: "my text.txt".into(), exts: vec![], not_exts: vec![] });
        assert_eq!(parse("ext:"), NameFilter { name: "ext:".into(), exts: vec![], not_exts: vec![] }, "still being typed: a name");
        assert_eq!(parse("next:pdf").exts, Vec::<String>::new());
        assert!(has_ext_word("a ext:pdf") && !has_ext_word("a.ext b") && !has_ext_word("ext:") && !has_ext_word("ext:."));
    }

    #[test]
    fn the_extension_of_a_name_is_compared_without_case() {
        let f = parse("ext:pdf,jpeg");
        assert!(f.ext_ok("Rapor.PDF") && f.ext_ok("a.b.Jpeg"));
        assert!(!f.ext_ok("rapor.pdf.txt") && !f.ext_ok("pdf") && !f.ext_ok(".pdf") && !f.ext_ok("rapor.pd"));
        assert!(parse("rapor").ext_ok("anything"), "no extension asked for: any");
        let tr = parse("ext:İŞ");
        assert!(tr.ext_ok("a.i̇ş"));
    }

    /// Issue 1068: `-ext:lnk` shows the Desktop without its shortcuts.
    #[test]
    fn a_minus_ext_word_leaves_those_extensions_out() {
        let f = parse("-ext:lnk,url");
        assert_eq!(f, NameFilter { name: String::new(), exts: vec![], not_exts: vec!["lnk".into(), "url".into()] });
        assert!(has_ext_word("-ext:lnk") && !has_ext_word("-ext:") && !has_ext_word("-lnk"));
        assert!(!f.ext_ok("Chrome.LNK") && !f.ext_ok("site.url"));
        assert!(f.ext_ok("rapor.pdf") && f.ext_ok("README") && f.ext_ok(".lnk"), "anything else stays, a name with no extension too");
        // with a list asked for and a name part
        let g = parse("rapor ext:pdf,docx -ext:docx");
        assert_eq!(g.name, "rapor");
        assert!(g.ext_ok("a.pdf") && !g.ext_ok("a.docx") && !g.ext_ok("a.txt"));
    }
}
