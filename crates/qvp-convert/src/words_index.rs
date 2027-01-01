//! The words index of quran-svg-elements 5.0.0, `index/by-page/NNN.json`: the text of each
//! word of a page and the signs quran-text writes beside it; and the two attributes a page
//! puts on a path that draws a sign. Every name read from the upstream release that says
//! something of a sign is read here.
use crate::json::Json;
use qvp_format::SignKind;
use std::collections::HashMap;

/// The word's index of a path's sign, on a path that draws a sign.
pub const SIGN_ATTR: &str = "data-sign";
/// The keys of the words a drawn sign belongs to, when the drawing is outside their element.
pub const SIGN_WORD_ATTR: &str = "data-sign-word";

/// One sign of a word, as the index lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexSign {
    pub kind: SignKind,
    pub before: bool,
    pub sign: u16,
}

/// One word of the index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexWord {
    pub text: String,
    pub text_standard: String,
    pub search: String,
    pub signs: Vec<IndexSign>,
}

/// Each riwayah that a mushaf id can start with.
pub const RIWAYAH_IDS: [&str; 8] = ["hafs", "shubah", "warsh", "qalun", "duri", "susi", "bazzi", "qunbul"];

/// The riwayah of one page's index: the first part of the id of its mushaf, `edition`
/// (`hafs-kfgqpc-1441`). `None` where the index names no mushaf; an id that starts with no
/// riwayah of [`RIWAYAH_IDS`] is an error, so that no text passes for Hafs by a spelling.
pub fn riwayah(json: &[u8]) -> Result<Option<String>, String> {
    let v = Json::parse(json)?;
    let edition = v.s("edition");
    if edition.is_empty() {
        return Ok(None);
    }
    let first = edition.split('-').next().unwrap_or_default();
    match RIWAYAH_IDS.contains(&first) {
        true => Ok(Some(first.to_owned())),
        false => Err(format!("edition {edition:?}: {first:?} is not a riwayah id")),
    }
}

/// Parse one page's index, by word key.
pub fn parse(json: &[u8]) -> Result<HashMap<String, IndexWord>, String> {
    let v = Json::parse(json)?;
    let words = v.get("words").ok_or("no words")?.arr();
    words
        .iter()
        .map(|w| {
            let key = w.s("word_key").to_owned();
            let need = |name: &str| match w.s(name) {
                "" => Err(format!("word {key}: no {name}")),
                t => Ok(t.to_owned()),
            };
            let signs = w
                .get("signs")
                .map(|s| s.arr())
                .unwrap_or_default()
                .iter()
                .map(|s| {
                    let kind = [SignKind::Division, SignKind::Waqf, SignKind::Sajdah, SignKind::SajdahLine]
                        .into_iter()
                        .find(|k| k.as_str() == s.s("kind"))
                        .ok_or_else(|| format!("word {key}: sign kind {:?}", s.s("kind")))?;
                    let before = match s.s("side") {
                        "before" => true,
                        "after" => false,
                        other => return Err(format!("word {key}: sign side {other:?}")),
                    };
                    let mut chars = s.s("sign").chars();
                    let sign = match (chars.next(), chars.next()) {
                        (Some(c), None) => u16::try_from(c as u32).ok(),
                        _ => None,
                    }
                    .ok_or_else(|| format!("word {key}: sign {:?} is not one character", s.s("sign")))?;
                    Ok(IndexSign { kind, before, sign })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let word = IndexWord {
                text: need("text")?,
                text_standard: need("text_standard")?,
                search: need("search")?,
                signs,
            };
            Ok((key, word))
        })
        .collect()
}
