//! Targets: anything that resolves to a list of word indices in reading order.
use crate::Page;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Page,
    Word(u32),
    Words(Vec<u32>),
    /// surah:ayah — all fragments on this page
    Ayah(u16, u16),
    /// inclusive range of ayahs (surah, from, to) on this page
    AyahRange(u16, u16, u16),
    /// printed line number (1-based, as in the file)
    Line(u8),
    Surah(u16),
    /// words from index a to b inclusive, either order
    Range(u32, u32),
}

/// What a target string names: a target, or a word by its key, which only a page can turn into
/// the word's index ([`Page::find_word`]).
#[derive(Clone, Debug, PartialEq)]
pub enum TargetKey {
    Target(Target),
    Word(u16, u16, u16),
}

/// A target written as text: `page`, `2:255`, `2:255:3`, `2:255-257`, `line:7` or `surah:2`.
/// `None` for any other string, and for a number that its field cannot hold.
pub fn parse_target(s: &str) -> Option<TargetKey> {
    fn number<T: std::str::FromStr>(s: &str) -> Option<T> {
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten()
    }
    let target = |t| Some(TargetKey::Target(t));
    if s == "page" {
        return target(Target::Page);
    }
    if let Some(n) = s.strip_prefix("line:") {
        return target(Target::Line(number(n)?));
    }
    if let Some(n) = s.strip_prefix("surah:") {
        return target(Target::Surah(number(n)?));
    }
    let mut parts = s.split(':');
    let (surah, rest, word) = (number(parts.next()?)?, parts.next()?, parts.next());
    if parts.next().is_some() {
        return None;
    }
    match (rest.split_once('-'), word) {
        (Some((from, to)), None) => target(Target::AyahRange(surah, number(from)?, number(to)?)),
        (None, Some(word)) => Some(TargetKey::Word(surah, number(rest)?, number(word)?)),
        (None, None) => target(Target::Ayah(surah, number(rest)?)),
        _ => None,
    }
}

impl Page {
    pub fn target_words(&self, t: &Target) -> Vec<u32> {
        let d = self.data();
        let n = d.words.len() as u32;
        let mut v: Vec<u32> = match t {
            Target::Page => (0..n).collect(),
            Target::Word(w) => {
                if *w < n {
                    vec![*w]
                } else {
                    vec![]
                }
            }
            Target::Words(ws) => ws.iter().copied().filter(|w| *w < n).collect(),
            Target::Ayah(s, a) => {
                (0..n).filter(|&i| d.words[i as usize].surah == *s && d.words[i as usize].ayah == *a).collect()
            }
            Target::AyahRange(s, a, b) => (0..n)
                .filter(|&i| {
                    let w = &d.words[i as usize];
                    w.surah == *s && w.ayah >= *a && w.ayah <= *b
                })
                .collect(),
            Target::Line(l) => d
                .lines
                .iter()
                .filter(|x| x.line_number == *l)
                .flat_map(|x| x.first_word as u32..(x.first_word + x.n_words) as u32)
                .collect(),
            Target::Surah(s) => (0..n).filter(|&i| d.words[i as usize].surah == *s).collect(),
            Target::Range(a, b) => {
                let (lo, hi) = (a.min(b), a.max(b));
                (*lo..=(*hi).min(n.saturating_sub(1))).filter(|_| n > 0).collect()
            }
        };
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Ayah keys present on the page in reading order, deduplicated.
    pub fn ayah_keys(&self) -> Vec<(u16, u16)> {
        let mut v = Vec::new();
        for a in &self.data().ayahs {
            if v.last() != Some(&(a.surah, a.ayah)) && !v.contains(&(a.surah, a.ayah)) {
                v.push((a.surah, a.ayah));
            }
        }
        v
    }

    /// Number of words of (surah, ayah) on this page, and whether the whole ayah is here.
    pub fn ayah_word_count(&self, surah: u16, ayah: u16) -> (u32, bool) {
        let d = self.data();
        let frags: Vec<_> = d.ayahs.iter().filter(|a| a.surah == surah && a.ayah == ayah).collect();
        let count: u32 = frags.iter().map(|a| a.n_words as u32).sum();
        let complete = frags.first().map(|a| frags.len() as u8 == a.fragments).unwrap_or(false);
        (count, complete)
    }

    /// Map recitation segments onto words: Some(words) when the segment count equals
    /// the ayah's word count and the whole ayah is on this page; None on mismatch
    /// (follow the ayah whole instead of drifting).
    pub fn recite_map(&self, surah: u16, ayah: u16, n_segments: u32) -> Option<Vec<u32>> {
        let (count, complete) = self.ayah_word_count(surah, ayah);
        if !complete || count != n_segments {
            return None;
        }
        Some(self.target_words(&Target::Ayah(surah, ayah)))
    }

    pub fn next_word(&self, wi: u32) -> Option<u32> {
        (wi + 1 < self.data().words.len() as u32).then_some(wi + 1)
    }
    pub fn prev_word(&self, wi: u32) -> Option<u32> {
        (wi > 0).then(|| wi - 1)
    }
}

#[cfg(test)]
mod key_tests {
    use super::{parse_target, Target, TargetKey};

    #[test]
    fn every_form_and_nothing_else() {
        let t = |t| Some(TargetKey::Target(t));
        assert_eq!(parse_target("page"), t(Target::Page));
        assert_eq!(parse_target("2:255"), t(Target::Ayah(2, 255)));
        assert_eq!(parse_target("2:255-257"), t(Target::AyahRange(2, 255, 257)));
        assert_eq!(parse_target("2:255:3"), Some(TargetKey::Word(2, 255, 3)));
        assert_eq!(parse_target("line:7"), t(Target::Line(7)));
        assert_eq!(parse_target("surah:2"), t(Target::Surah(2)));
        for bad in [
            "",
            "Page",
            "2",
            "2:",
            ":2",
            "2:255:",
            "2:255:3:1",
            "2:255-",
            "2:1-2:3",
            "2:-1",
            "+2:1",
            " 2:1",
            "2:1 ",
            "line:",
            "line:256",
            "surah:65536",
            "65538:1",
            "99999999999:1",
            "٢:٢٥٥",
        ] {
            assert_eq!(parse_target(bad), None, "{bad:?}");
        }
    }
}
