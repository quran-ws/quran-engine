//! Whole-word range selection and citations.
use crate::highlight::HighlightStyle;
use crate::target::Target;
use crate::Page;
use std::fmt::Write;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: Option<u32>,
    pub focus: Option<u32>,
}

impl Selection {
    pub fn words(&self) -> Vec<u32> {
        match (self.anchor, self.focus) {
            (Some(a), Some(f)) => (a.min(f)..=a.max(f)).collect(),
            (Some(a), None) => vec![a],
            _ => vec![],
        }
    }
    pub fn is_empty(&self) -> bool {
        self.anchor.is_none()
    }
}

impl Page {
    /// Selects the words from `anchor` to `focus`, both included. `None` for both clears.
    pub fn select(&mut self, anchor: Option<u32>, focus: Option<u32>) {
        self.selection = Selection { anchor, focus };
        self.follow_selection();
    }
    /// The band that follows the selection from now on, or `None` for no band.
    pub fn set_selection_band(&mut self, style: Option<HighlightStyle>) {
        if self.selection_band.1 != 0 {
            self.remove_highlight(self.selection_band.1);
        }
        self.selection_band = (style, 0);
        self.follow_selection();
    }
    fn follow_selection(&mut self) {
        let (style, handle) = self.selection_band;
        let Some(style) = style else { return };
        let words = self.selection.words();
        if words.is_empty() {
            if handle != 0 {
                self.remove_highlight(handle);
                self.selection_band.1 = 0;
            }
            return;
        }
        let target = Target::Words(words);
        // a host may have cleared the highlights since
        if handle == 0 || !self.move_highlight(handle, &target) {
            self.selection_band.1 = self.highlight(&target, style);
        }
    }

    /// "2:255", "2:255-257", "2:286, 3:1-2" for a word list in reading order.
    pub fn citation(&self, words: &[u32]) -> String {
        let d = self.data();
        let mut out = String::new();
        let mut i = 0;
        while i < words.len() {
            let w = &d.words[words[i] as usize];
            let (s, a0) = (w.surah, w.ayah);
            let mut a1 = a0;
            let mut j = i + 1;
            while j < words.len() {
                let x = &d.words[words[j] as usize];
                if x.surah != s || x.ayah > a1 + 1 {
                    break;
                }
                a1 = a1.max(x.ayah);
                j += 1;
            }
            if !out.is_empty() {
                out.push_str(", ");
            }
            if a1 == a0 {
                write!(out, "{s}:{a0}").unwrap();
            } else {
                write!(out, "{s}:{a0}-{a1}").unwrap();
            }
            i = j;
        }
        out
    }
}
