pub mod affine;
pub mod atlas;
mod border_units;
mod fit;
pub mod frame;
mod holes;
pub mod json;
pub mod letter_page;
pub mod letters;
pub mod mark_hands;
mod ornament_svg;
pub mod ornaments;
pub mod qvp2svg;
mod surah_font;
pub mod surah_names;
pub mod svg2qvp;
pub mod words_index;
pub mod zoom_levels;

pub use qvp2svg::to_svg;
pub use svg2qvp::{convert, Converted, Drawn};

use qvp_format::{SignKind, SignRec};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Where the quran-svg bundle keeps one JSON record per page: `index/by-page/NNN.json`.
pub fn default_words_index(svg_dir: &Path) -> Option<PathBuf> {
    let d = svg_dir.parent()?.join("index").join("by-page");
    d.is_dir().then_some(d)
}

/// Give the words of a converted page their texts and signs from the page's words index, and
/// tie each sign to the paths that draw it. A word the index does not list, and a drawn sign
/// that no word of the page lists, are errors. A sign the page does not draw is kept with no
/// paths, and reported in the warnings.
pub fn attach_index(c: &mut Converted, json: &[u8]) -> Result<(), String> {
    let index = words_index::parse(json)?;
    c.page.riwayah = words_index::riwayah(json)?.unwrap_or_default();
    let mut strings: HashMap<String, u16> =
        c.page.strings.iter().enumerate().map(|(i, s)| (s.clone(), i as u16)).collect();
    let mut drawn: HashMap<(&str, u8), Vec<u32>> = HashMap::new();
    for d in &c.drawn {
        drawn.entry((d.word_key.as_str(), d.index)).or_default().push(d.path);
    }
    let page = &mut c.page;
    page.signs.clear();
    for (w, key) in c.word_keys.iter().enumerate() {
        let entry = index.get(key).ok_or_else(|| format!("word {key}: not in the words index"))?;
        let mut intern = |s: &str| {
            *strings.entry(s.to_owned()).or_insert_with(|| {
                page.strings.push(s.to_owned());
                page.strings.len() as u16 - 1
            })
        };
        let (text, text_standard, search) = (intern(&entry.text), intern(&entry.text_standard), intern(&entry.search));
        let first_sign = page.signs.len() as u16;
        for (i, s) in entry.signs.iter().enumerate() {
            let paths = drawn.remove(&(key.as_str(), i as u8)).unwrap_or_default();
            let first_path = paths.first().copied().unwrap_or(0);
            if paths.iter().enumerate().any(|(k, &p)| p != first_path + k as u32) {
                return Err(format!("word {key}: the paths of sign {i} are not one run: {paths:?}"));
            }
            // one index serves every word a drawing names, so each word must list there the
            // sign that the drawing is
            let is_it = |&p: &u32| {
                let mark = page.paths[p as usize].mark.as_str();
                match s.kind {
                    SignKind::Division => mark == "hizb",
                    SignKind::Sajdah => mark == "sajdah_mark",
                    SignKind::SajdahLine => mark == "sajdah_line",
                    SignKind::Waqf => mark.starts_with("waqf") || mark == "saktah",
                }
            };
            if let Some(&p) = paths.iter().find(|p| !is_it(p)) {
                let mark = page.paths[p as usize].mark.as_str();
                return Err(format!("word {key}: sign {i} is {}, and a path of it draws {mark:?}", s.kind.as_str()));
            }
            if paths.is_empty() {
                c.report.warnings.push(format!("word {key}: sign {i} ({}) is drawn by no path", s.kind.as_str()));
            }
            page.signs.push(SignRec {
                kind: s.kind,
                before: s.before,
                sign: s.sign,
                first_path,
                n_paths: paths.len() as u16,
            });
        }
        let word = &mut page.words[w];
        (word.text, word.text_standard, word.search) = (text, text_standard, search);
        (word.first_sign, word.n_signs) = (first_sign, entry.signs.len() as u8);
    }
    // A sign drawn here can name a word of the next or the previous page too.
    let here: std::collections::HashSet<&str> = c.word_keys.iter().map(String::as_str).collect();
    if let Some((key, i)) = drawn.keys().find(|(k, _)| here.contains(k)) {
        return Err(format!("word {key}: a path draws sign {i}, which the word does not list"));
    }
    for (key, i) in drawn.keys() {
        c.report.warnings.push(format!("sign {i} of word {key} is drawn here, and the word is not on the page"));
    }
    Ok(())
}

/// Escape for JSON string values.
pub fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                o.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
