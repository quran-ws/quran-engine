pub mod affine;
pub mod atlas;
mod border_units;
mod fit;
pub mod frame;
mod holes;
pub mod json;
pub mod letter_page;
pub mod letters;
mod ornament_svg;
pub mod ornaments;
pub mod qvp2svg;
mod surah_font;
pub mod surah_names;
pub mod svg2qvp;
pub mod zoom_levels;

pub use qvp2svg::to_svg;
pub use svg2qvp::{convert, Converted, WordText};

use std::path::{Path, PathBuf};

/// Where the quran-svg bundle keeps one JSON record per page: `index/by-page/NNN.json`.
/// Production pages carry only `data-rasm-uthmani`, so the four derived forms
/// (`rasm_imlai`, `qpc`, `rasm`, `search`) are read from there — see the bundle's
/// `schema/FORMAT.md` §6.1.
pub fn default_words_index(svg_dir: &Path) -> Option<PathBuf> {
    let d = svg_dir.parent()?.join("index").join("by-page");
    d.is_dir().then_some(d)
}

/// Merge one page's `index/by-page/NNN.json` into the words already read from the SVG.
/// Returns the number of words filled in, and pushes a warning for every word the
/// index and the page disagree about — the data is never repaired here.
pub fn merge_words_index(words: &mut [WordText], json: &[u8], warnings: &mut Vec<String>) -> usize {
    let Some(forms) = qvp_core::text::parse_words_sidecar(json) else {
        warnings.push("words index: not valid JSON, ignored".into());
        return 0;
    };
    let index: std::collections::HashMap<&str, &qvp_core::text::WordForms> =
        forms.iter().map(|(k, f)| (k.as_str(), f)).collect();
    let mut n = 0;
    for w in words.iter_mut() {
        let Some(f) = index.get(w.word_key.as_str()) else {
            warnings.push(format!("word {}: not in the words index", w.word_key));
            continue;
        };
        if let Some(u) = &f.rasm_uthmani {
            if !w.rasm_uthmani.is_empty() && u != &w.rasm_uthmani {
                warnings.push(format!("word {}: rasm_uthmani differs between page and words index", w.word_key));
            } else if w.rasm_uthmani.is_empty() {
                w.rasm_uthmani = u.clone();
            }
        }
        let fill = |slot: &mut String, v: &Option<String>| {
            if slot.is_empty() {
                if let Some(v) = v {
                    *slot = v.clone();
                }
            }
        };
        fill(&mut w.rasm_imlai, &f.rasm_imlai);
        fill(&mut w.qpc, &f.qpc);
        fill(&mut w.rasm, &f.rasm);
        fill(&mut w.search, &f.search);
        n += 1;
    }
    n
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

pub fn words_json(words: &[WordText]) -> String {
    let mut s = String::from("{");
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&json_str(&w.word_key));
        s.push_str(":{\"rasm_uthmani\":");
        s.push_str(&json_str(&w.rasm_uthmani));
        s.push_str(",\"rasm_imlai\":");
        s.push_str(&json_str(&w.rasm_imlai));
        s.push_str(",\"qpc\":");
        s.push_str(&json_str(&w.qpc));
        s.push_str(",\"rasm\":");
        s.push_str(&json_str(&w.rasm));
        s.push_str(",\"search\":");
        s.push_str(&json_str(&w.search));
        if let Some(n) = w.w {
            s.push_str(",\"w\":");
            s.push_str(&n.to_string());
        }
        s.push('}');
    }
    s.push('}');
    s
}

#[cfg(test)]
mod words_number_tests {
    use super::*;

    const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" data-page="3">
      <g class="line" data-line="1">
        <g class="ayah-fragment" data-ayah-key="2:6" data-fragment="1" data-ayah-fragments="1">
          <g class="word" data-word-key="2:6:2" data-w="67" data-rasm-uthmani="ٱلَّذِينَ">
            <path data-kind="body" d="M10 10H20V20H10Z"/>
          </g>
          <g class="word" data-word-key="2:6:3" data-rasm-uthmani="كَفَرُواْ">
            <path data-kind="body" d="M30 10H40V20H30Z"/>
          </g>
        </g>
      </g>
    </svg>"#;

    #[test]
    fn the_word_number_reaches_the_sidecar() {
        let c = convert(SVG).expect("convert");
        assert_eq!(c.words_text[0].w, Some(67));
        assert_eq!(c.words_text[1].w, None);
        let json = words_json(&c.words_text);
        assert!(json.contains(r#""search":"","w":67}"#), "{json}");
        // a word with no number writes no field
        assert!(json.ends_with(r#""search":""}}"#), "{json}");
    }

    #[test]
    fn a_reader_that_does_not_know_the_number_reads_the_sidecar() {
        let c = convert(SVG).expect("convert");
        let json = words_json(&c.words_text);
        let forms = qvp_core::text::parse_words_sidecar(json.as_bytes()).expect("the sidecar parses");
        assert_eq!(forms.len(), 2);
        assert_eq!(forms[0].0, "2:6:2");
        assert_eq!(forms[0].1.rasm_uthmani.as_deref(), Some("ٱلَّذِينَ"));
        // the word after the number still parses
        assert_eq!(forms[1].0, "2:6:3");
        assert_eq!(forms[1].1.rasm_uthmani.as_deref(), Some("كَفَرُواْ"));
    }

    #[test]
    fn a_number_that_does_not_parse_is_reported_and_not_written() {
        let good = convert(SVG).expect("convert");
        assert!(!good.report.warnings.iter().any(|w| w.contains("data-w")), "{:?}", good.report.warnings);

        let bad = convert(&SVG.replace(r#"data-w="67""#, r#"data-w="6x""#)).expect("convert");
        assert_eq!(bad.words_text[0].w, None);
        let found: Vec<_> = bad.report.warnings.iter().filter(|w| w.contains("data-w")).collect();
        assert_eq!(found.len(), 1, "{:?}", bad.report.warnings);
        assert!(found[0].contains("2:6:2") && found[0].contains(r#""6x""#), "{}", found[0]);
    }
}
