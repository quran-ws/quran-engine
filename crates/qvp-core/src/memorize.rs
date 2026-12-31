//! Memorisation: masking words (hide / block / blur) with progressive reveal, and
//! the greyed-page reading position.
use crate::{Page, Rgba, Target, NONE};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MaskMode {
    /// ink alpha 0 — the page keeps its shape and spacing
    Hide = 0,
    /// host draws an opaque box over each hidden word (see `mask_boxes_view`)
    Block = 1,
    /// host blurs each hidden word's box
    Blur = 2,
}

#[derive(Clone, Debug)]
pub struct MaskState {
    /// every word under the mask, reading order
    pub words: Vec<u32>,
    pub hidden: BTreeSet<u32>,
    pub mode: MaskMode,
    pub block_color: Rgba,
    pub pad_x: f32,
    pub pad_y: f32,
    pub radius: f32,
    pub reverse: bool,
    /// `Hide` fade in ms when a word is hidden or revealed (0 = instant)
    pub transition_ms: u32,
}

impl Default for MaskState {
    fn default() -> Self {
        MaskState {
            words: vec![],
            hidden: BTreeSet::new(),
            mode: MaskMode::Hide,
            block_color: crate::defaults::MASK_BLOCK,
            pad_x: crate::defaults::MASK_PAD,
            pad_y: crate::defaults::MASK_PAD,
            radius: crate::defaults::MASK_RADIUS,
            reverse: false,
            transition_ms: 0,
        }
    }
}

/// The page greyed except a window of `lit` steps ending at `at`.
#[derive(Clone, Debug)]
pub struct Reveal {
    pub at: i64,
    pub lit: u32,
    pub by_ayah: bool,
    pub grey: Rgba,
    pub ink: Rgba,
    pub ayah_marks: bool,
    pub transition_ms: u32,
    /// step index per word
    pub(crate) step_of_word: Vec<u32>,
    pub steps: u32,
}

impl Reveal {
    pub(crate) fn color_for(&self, page: &Page, pi: u32) -> Option<Rgba> {
        let c = &page.path_ctx[pi as usize];
        let step = if c.word != NONE {
            self.step_of_word[c.word as usize] as i64
        } else if self.ayah_marks
            && c.decoration != NONE
            && c.ayah != 0
            && page.data().decorations[c.decoration as usize].kind == qvp_format::DecoKind::AyahMark
        {
            // a medallion lights with the ayah it closes: its last word's step
            match page.data().words.iter().rposition(|w| w.surah == c.surah && w.ayah == c.ayah) {
                Some(wi) => self.step_of_word[wi] as i64,
                None => return Some(self.grey),
            }
        } else {
            return Some(self.grey);
        };
        let lo = self.at - self.lit as i64;
        Some(if step > lo && step <= self.at { self.ink } else { self.grey })
    }
}

impl Page {
    /// Mask a target. Everything in it is hidden; reveal progressively.
    pub fn mask(&mut self, target: &Target, mode: MaskMode) {
        let words = self.target_words(target);
        self.mask.words = words.clone();
        self.mask.hidden = words.into_iter().collect();
        self.mask.mode = mode;
        self.state_dirty = true;
    }
    /// Mask everything from a word onward.
    pub fn mask_from(&mut self, wi: u32, mode: MaskMode) {
        let n = self.data().words.len() as u32;
        self.mask(&Target::Range(wi, n.saturating_sub(1)), mode);
    }
    pub fn mask_words(&self) -> &[u32] {
        &self.mask.words
    }
    pub fn mask_hidden(&self) -> Vec<u32> {
        self.mask.hidden.iter().copied().collect()
    }
    pub fn mask_hidden_count(&self) -> usize {
        self.mask.hidden.len()
    }
    /// Reveal the next `n` words in order (reverse order when `reverse`). Returns how many changed.
    pub fn unmask_next(&mut self, n: usize) -> usize {
        let order: Vec<u32> =
            if self.mask.reverse { self.mask.words.iter().rev().copied().collect() } else { self.mask.words.clone() };
        let mut done = 0;
        for w in order {
            if done >= n {
                break;
            }
            if self.mask.hidden.remove(&w) {
                done += 1;
            }
        }
        if done > 0 {
            self.state_dirty = true;
        }
        done
    }
    /// Hide again the last `n` shown words of the mask: walk back from its end (from its start
    /// when `reverse`) and hide the first `n` shown words it meets. Returns how many changed.
    pub fn mask_back(&mut self, n: usize) -> usize {
        let order: Vec<u32> =
            if self.mask.reverse { self.mask.words.clone() } else { self.mask.words.iter().rev().copied().collect() };
        let mut done = 0;
        for w in order {
            if done >= n {
                break;
            }
            if !self.mask.hidden.contains(&w) {
                self.mask.hidden.insert(w);
                done += 1;
            }
        }
        if done > 0 {
            self.state_dirty = true;
        }
        done
    }
    pub fn unmask_word(&mut self, wi: u32) -> bool {
        let r = self.mask.hidden.remove(&wi);
        self.state_dirty |= r;
        r
    }
    pub fn mask_word(&mut self, wi: u32) -> bool {
        if !self.mask.words.contains(&wi) {
            self.mask.words.push(wi);
            self.mask.words.sort_unstable();
        }
        let r = self.mask.hidden.insert(wi);
        self.state_dirty |= r;
        r
    }
    pub fn unmask_all(&mut self) {
        self.mask.hidden.clear();
        self.state_dirty = true;
    }
    pub fn mask_all(&mut self) {
        self.mask.hidden = self.mask.words.iter().copied().collect();
        self.state_dirty = true;
    }
    pub fn remove_mask(&mut self) {
        self.mask = MaskState::default();
        self.state_dirty = true;
    }
    pub fn set_mask_options(&mut self, block_color: Rgba, pad_x: f32, pad_y: f32, radius: f32, reverse: bool) {
        self.mask.block_color = block_color;
        self.mask.pad_x = pad_x;
        self.mask.pad_y = pad_y;
        self.mask.radius = radius;
        self.mask.reverse = reverse;
    }
    /// Fade `Hide` words in and out over `ms` on the engine clock (`tick`) instead of
    /// switching at once. A hidden word fades to its ink at alpha 0, never through black.
    /// Reset by `remove_mask`, like the other mask options.
    pub fn set_mask_transition(&mut self, ms: u32) {
        self.mask.transition_ms = ms;
    }
    pub fn mask_mode(&self) -> MaskMode {
        self.mask.mode
    }

    /// Boxes the host must draw over hidden words in Block/Blur mode (viewport px).
    pub fn mask_boxes_view(&self) -> Vec<crate::highlight::ViewBox> {
        let mut out = Vec::new();
        self.mask_boxes_view_into(&mut out);
        out
    }

    /// Write the same boxes into `out`, after clearing it. A host that asks every frame keeps
    /// one list and the engine allocates nothing once it is large enough.
    pub fn mask_boxes_view_into(&self, out: &mut Vec<crate::highlight::ViewBox>) {
        out.clear();
        if self.mask.mode == MaskMode::Hide || self.mask.hidden.is_empty() {
            return;
        }
        let q = self.quant();
        let (scale, ox, oy) = match self.current_layout() {
            Some(l) => (l.scale, l.offset_x, l.offset_y),
            None => (1.0, 0.0, 0.0),
        };
        let place = |wi: u32, li: usize| match self.current_layout() {
            Some(l) => l.word_placement(wi, li),
            None => crate::Placement::IDENTITY,
        };
        // Every box of a printed line has the same top and bottom: those of the tallest ink of
        // the line's words. A box as tall as its own word shows the reader how tall the hidden
        // word is, and makes a ragged row.
        let words = &self.data().words;
        let rows: Vec<(i32, i32)> = self
            .line_words
            .iter()
            .map(|ws| {
                ws.iter().fold((i32::MAX, i32::MIN), |(y0, y1), &(_, wi)| {
                    let b = &words[wi as usize].bbox;
                    (y0.min(b.y0), y1.max(b.y1))
                })
            })
            .collect();
        out.extend(self.mask.hidden.iter().map(|&wi| {
            let w = &words[wi as usize];
            let (row_y0, row_y1) = match rows.get(w.line_index as usize) {
                Some(&(y0, y1)) if y0 <= y1 => (y0 as f32, y1 as f32),
                _ => (w.bbox.y0 as f32, w.bbox.y1 as f32),
            };
            let p = place(wi, w.line_index as usize);
            let (bx0, by0) = p.apply(w.bbox.x0 as f32 / q - self.mask.pad_x, row_y0 / q - self.mask.pad_y);
            let (bx1, by1) = p.apply(w.bbox.x1 as f32 / q + self.mask.pad_x, row_y1 / q + self.mask.pad_y);
            crate::highlight::ViewBox {
                highlight: 0,
                line: w.line_index as u32,
                x0: ox + bx0 * scale,
                y0: oy + by0 * scale,
                x1: ox + bx1 * scale,
                y1: oy + by1 * scale,
                color: self.mask.block_color,
                radius: crate::highlight::clamp_radius(
                    self.mask.radius * scale,
                    (w.bbox.x1 - w.bbox.x0) as f32 / q + 2.0 * self.mask.pad_x,
                    (row_y1 - row_y0) / q + 2.0 * self.mask.pad_y,
                    scale,
                ),
            }
        }));
    }

    /// Start the greyed-page reveal. Steps are words (or ayahs) in reading order.
    pub fn reveal_start(
        &mut self,
        lit: u32,
        by_ayah: bool,
        grey: Rgba,
        ink: Rgba,
        ayah_marks: bool,
        transition_ms: u32,
    ) -> u32 {
        let d = self.data();
        let mut step_of_word = Vec::with_capacity(d.words.len());
        let mut steps = 0u32;
        let mut last = (u16::MAX, u16::MAX);
        for (i, w) in d.words.iter().enumerate() {
            if by_ayah {
                if (w.surah, w.ayah) != last {
                    if i > 0 {
                        steps += 1;
                    }
                    last = (w.surah, w.ayah);
                }
                step_of_word.push(steps);
            } else {
                step_of_word.push(i as u32);
            }
        }
        steps = if by_ayah { steps + 1 } else { d.words.len() as u32 };
        self.reveal = Some(Reveal {
            at: -1,
            lit: lit.max(1),
            by_ayah,
            grey,
            ink,
            ayah_marks,
            transition_ms,
            step_of_word,
            steps,
        });
        self.state_dirty = true;
        steps
    }
    pub fn reveal_goto(&mut self, at: i64) -> bool {
        match &mut self.reveal {
            Some(r) => {
                r.at = at.clamp(-1, r.steps as i64 - 1);
                self.state_dirty = true;
                true
            }
            None => false,
        }
    }
    pub fn reveal_position(&self) -> Option<i64> {
        self.reveal.as_ref().map(|r| r.at)
    }
    pub fn reveal_step_count(&self) -> u32 {
        self.reveal.as_ref().map(|r| r.steps).unwrap_or(0)
    }
    /// Step index of a word under the current reveal (word index when by word).
    pub fn reveal_step_of(&self, wi: u32) -> Option<u32> {
        self.reveal.as_ref().map(|r| r.step_of_word[wi as usize])
    }
    pub fn reveal_stop(&mut self) {
        if self.reveal.take().is_some() {
            self.state_dirty = true;
        }
    }
}
