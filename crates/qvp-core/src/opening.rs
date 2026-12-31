//! The two opening pages inside a page frame.
//!
//! The print sets their few short lines inside a decorated page of its own: a small block with
//! the surah name far above it. Under an ordinary page frame, the frame of every other page,
//! that block would leave a hole under the name and the lower part of the frame empty. So the
//! name in its band and the text are set as one block in the middle of the frame, a row apart,
//! and the text is enlarged by one scale, the same on both pages.
//!
//! The frame and the band keep the size and the place they have on every page. Only the text
//! moves, each printed line under its own placement, so what follows the text (hit areas,
//! highlights, medallions, letters) follows it there.
use crate::dress::ayah_mark_box;
use crate::reflow::Placement;
use crate::surround::Surround;
use crate::Page;
use qvp_format::ornaments::{Extra, Ornament, OrnamentKind, Outlines};

/// How much bigger the text of an opening page stands in a page frame than on the other pages.
/// The widest line of the two pages of the Hafs mushafs of 1441 AH and of 1405 AH then fills
/// the text column. A page that would not fit its frame at this size takes less.
pub(crate) const OPENING_SCALE: f32 = 1.38;
/// The air between the band and the first line of text, against the space between two lines.
pub(crate) const OPENING_BAND_AIR: f32 = 0.25;
/// The least air kept above and below the block inside the frame, in page units.
const LEAST_AIR: f32 = 2.0;

/// How far the text of the print's own page may differ from the one its places were measured
/// with, in page units.
const SAME_PAGE: f32 = 1.5;
/// The text of a page that is fitted into the window of a frame takes the scale of a block this
/// wide at least, against the page's width, so that both pages take the same.
const WINDOW_TEXT_W: f32 = 0.70;
/// The share of its window that a fitted surah name fills.
const NAME_FILL: f32 = 0.92;

/// The decorated frame of an opening page where a layout has it.
pub(crate) struct Art {
    /// Page units for a unit of the drawing, and where the drawing's origin stands.
    pub scale: f32,
    pub x: f32,
    pub y: f32,
    pub outlines: Outlines,
}

/// The surah name of an opening page and the room its band takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OpeningBand {
    /// The printed line the name is on.
    pub line: usize,
    /// The middle of the name's ink on the printed page: the band is centred on it.
    pub center: f32,
    /// How far the band reaches above and below that middle.
    pub above: f32,
    pub below: f32,
}

impl Page {
    /// True when this page is one of the two opening pages and wears a page frame.
    pub(crate) fn is_framed_opening(&self) -> bool {
        self.is_opening_page() && self.dress.as_ref().and_then(|d| d.worn.frame()).is_some_and(|o| o.border().is_some())
    }

    /// The band of the surah name on a column `column_w` page units wide: the band the page
    /// wears, or the printed name's own ink when it wears none.
    pub(crate) fn opening_band(&self, column_w: f32) -> Option<OpeningBand> {
        let title = *self.surah_headers_cached().first()?;
        let line = title.line as usize;
        if line >= self.data().lines.len() {
            return None;
        }
        let center = (title.title_y0 + title.title_y1) / 2.0;
        let worn = &self.dress.as_ref()?.worn;
        if let Some(o) = worn.ornament(worn.spec.surah_header, OrnamentKind::SurahHeader) {
            let k = (column_w - 2.0 * worn.spec.band_gap).max(f32::EPSILON) / o.asset.width().max(f32::EPSILON);
            let (_, slot_y) = o.asset.slot_center();
            let [_, top, _, height] = o.asset.view_box;
            return Some(OpeningBand { line, center, above: (slot_y - top) * k, below: (top + height - slot_y) * k });
        }
        let q = self.quant();
        let mut ink = qvp_format::IBox::EMPTY;
        for d in self.data().decorations.iter().filter(|d| d.line as usize == line) {
            ink.union(&d.bbox);
        }
        let (top, bottom) = (ink.y0 as f32 / q, ink.y1 as f32 / q);
        Some(OpeningBand { line, center, above: center - top, below: bottom - center })
    }

    /// The box of the text on the printed page, everything but the surah name: its words, the
    /// basmalah, and the medallions as they are drawn.
    fn opening_ink(&self, title: Option<usize>) -> Option<[f32; 4]> {
        let mut out = self.opening_source(title)?;
        let worn = &self.dress.as_ref()?.worn;
        if let Some(o) = worn.ornament(worn.spec.ayah_mark, OrnamentKind::AyahMark) {
            if let Some(mark) = ayah_mark_box(&worn.ornaments, o) {
                for m in self.ayah_marks().iter().filter(|m| m.r > 0.0) {
                    let (cx, cy) = self.numeral_centre(&self.data().decorations[m.decoration as usize], (m.cx, m.cy));
                    let tf = crate::dress::ayah_mark_tf(o, &worn.spec, cx, cy, m.r);
                    out[0] = out[0].min(tf.a * mark[0] + tf.e);
                    out[1] = out[1].min(tf.d * mark[1] + tf.f);
                    out[2] = out[2].max(tf.a * mark[2] + tf.e);
                    out[3] = out[3].max(tf.d * mark[3] + tf.f);
                }
            }
        }
        Some(out)
    }

    /// Where each printed line of a framed opening page goes, one placement a line: the block
    /// of the band and the text in the middle of the frame's opening, which runs `height` page
    /// units down from `top`, on the column from `column.0` to `column.1`. `leading` is added
    /// between two lines of text.
    ///
    /// `None` on a page with no text, which stays as printed.
    pub(crate) fn place_opening(
        &self,
        column: (f32, f32),
        top: f32,
        height: f32,
        leading: f32,
    ) -> Option<Vec<Placement>> {
        let column_w = column.1 - column.0;
        let band = self.opening_band(column_w);
        let title = band.map(|b| b.line);
        let [x0, y0, x1, y1] = self.opening_ink(title)?;
        let lines = self.data().lines.len();
        let text_lines = lines - title.map_or(0, |_| 1);
        let extra = leading * text_lines.saturating_sub(1) as f32;
        let (band_h, air) = band.map_or((0.0, 0.0), |b| (b.above + b.below, OPENING_BAND_AIR * self.line_spacing()));
        let room = height - band_h - extra - 2.0 * LEAST_AIR;
        let k = OPENING_SCALE.min(column_w / (x1 - x0).max(1.0)).min(room / (y1 - y0 + air).max(1.0)).max(0.25);
        let block = band_h + k * (air + y1 - y0) + extra;
        let block_top = top + (height - block) / 2.0;
        let text_top = block_top + band_h + k * air;
        let (dx, dy) = ((column.0 + column.1) / 2.0 - k * (x0 + x1) / 2.0, text_top - k * y0);
        let mut nth = 0.0;
        Some(
            (0..lines)
                .map(|i| match band.filter(|b| b.line == i) {
                    Some(b) => Placement::shifted(block_top + b.above - b.center),
                    None => {
                        let p = Placement::scaled(dx, dy + nth * leading, k);
                        nth += 1.0;
                        p
                    }
                })
                .collect(),
        )
    }

    /// The frame of this opening page where the page frame of every other page is: the drawing
    /// keeps its proportion and is as large as the box allows, in the middle of it. The box is as
    /// wide as that frame, to the same outer line, and also takes the rows of the labels above
    /// and below it, which an opening page leaves empty. `text` is the laid-out text box, left,
    /// top, width, height.
    pub(crate) fn opening_art(&self, o: &Ornament, around: &Surround, text: [f32; 4]) -> Option<Art> {
        let Extra::Opening(frame) = &o.extra else { return None };
        let [left, top, width, height] = text;
        let [a_left, a_top, a_right, a_bottom] = around.art;
        let [_, above, _, below] = around.room;
        let top = top - above;
        let (w, h) = (width + a_left + a_right, height + a_top + a_bottom + above + below);
        let [vb_x, vb_y, vb_w, vb_h] = o.asset.view_box;
        let scale = (w / vb_w.max(f32::EPSILON)).min(h / vb_h.max(f32::EPSILON));
        Some(Art {
            scale,
            x: left - a_left + (w - vb_w * scale) / 2.0 - vb_x * scale,
            y: top - a_top + (h - vb_h * scale) / 2.0 - vb_y * scale,
            outlines: if self.page_number() == 2 { frame.second } else { o.asset.outlines },
        })
    }

    /// Where each printed line of an opening page goes in its decorated frame: at the place the
    /// print of the frame's mushaf gives it, when this page is that print's, and otherwise
    /// fitted into the frame's windows for the text and for the surah name.
    pub(crate) fn place_in_art(&self, around: &Surround, text: [f32; 4]) -> Option<Vec<Placement>> {
        let worn = &self.dress.as_ref()?.worn;
        let o = worn.ornament(worn.opening?, OrnamentKind::OpeningFrame)?;
        let Extra::Opening(frame) = &o.extra else { return None };
        let art = self.opening_art(o, around, text)?;
        let title = self.surah_headers_cached().first().copied();
        let title_line = title.map(|t| t.line as usize);
        let page = self.page_number();
        let source = self.opening_source(title_line)?;
        let print = frame.prints.iter().find(|p| {
            u16::from(p.page) == page && p.source.iter().zip(source).all(|(a, b)| (a - b).abs() <= SAME_PAGE)
        });
        let (words, name, rows) = match print {
            Some(p) => {
                let at = |[s, x, y]: [f32; 3]| {
                    Placement::scaled(art.x + art.scale * x, art.y + art.scale * y, art.scale * s)
                };
                // the words of each printed line at its own height, where the print moves them
                let [s, x, _] = p.text;
                let rows = p.rows.iter().map(|&y| at([s, x, y])).collect();
                (at(p.text), at(p.name), rows)
            }
            None => {
                let side = usize::from(page == 2);
                let window = |[x, y, w, h]: [f32; 4]| {
                    [art.x + art.scale * x, art.y + art.scale * y, art.scale * w, art.scale * h]
                };
                // the ink `x0, y0, x1, y1` at scale `k` in the middle of the window
                let fit = |[x, y, w, h]: [f32; 4], [x0, y0, x1, y1]: [f32; 4], k: f32| {
                    Placement::scaled(x + w / 2.0 - k * (x0 + x1) / 2.0, y + h / 2.0 - k * (y0 + y1) / 2.0, k)
                };
                let ink = self.opening_ink(title_line)?;
                let w = window(frame.text[side]);
                let k =
                    (w[2] / (ink[2] - ink[0]).max(self.width() * WINDOW_TEXT_W)).min(w[3] / (ink[3] - ink[1]).max(1.0));
                let words = fit(w, ink, k);
                let name = match title {
                    Some(t) => {
                        let w = window(frame.name[side]);
                        let ink = [t.title_x0, t.title_y0, t.title_x1, t.title_y1];
                        let k = (w[2] / (ink[2] - ink[0]).max(1.0)).min(w[3] / (ink[3] - ink[1]).max(1.0));
                        fit(w, ink, k * NAME_FILL)
                    }
                    None => Placement::IDENTITY,
                };
                (words, name, Vec::new())
            }
        };
        let mut nth = 0;
        let lines = (0..self.data().lines.len()).map(|i| {
            if Some(i) == title_line {
                return name;
            }
            nth += 1;
            *rows.get(nth - 1).unwrap_or(&words)
        });
        Some(lines.collect())
    }

    /// The box of an opening page's words and ayah rings, without the surah name: what tells the
    /// page a print's places were measured with.
    pub fn opening_source(&self, title: Option<usize>) -> Option<[f32; 4]> {
        let (d, q) = (self.data(), self.quant());
        let mut ink = qvp_format::IBox::EMPTY;
        for (_, l) in d.lines.iter().enumerate().filter(|(i, l)| Some(*i) != title && l.n_words > 0) {
            ink.union(&l.bbox);
        }
        for deco in d.decorations.iter().filter(|x| (x.line as usize) < d.lines.len() && Some(x.line as usize) != title)
        {
            ink.union(&deco.bbox);
        }
        (!ink.is_empty()).then_some([ink.x0 as f32 / q, ink.y0 as f32 / q, ink.x1 as f32 / q, ink.y1 as f32 / q])
    }

    /// The scale a framed opening page's text has on the printed layout, in its decorated frame
    /// or in the ordinary one, for its rows under zoom to start from: a step of zoom then grows
    /// the words by that step from the size the reader sees. 1 on every other page.
    pub(crate) fn opening_scale(&self, printed: &crate::surround::Printed) -> f32 {
        if !self.is_framed_opening() {
            return 1.0;
        }
        let height = printed.block_h - printed.text.head - printed.text.foot;
        let column = self.printed_column(&printed.text);
        let text = [printed.text.left, 0.0, printed.text.width, height];
        let placed = self.place_in_art(&printed.around, text).or_else(|| self.place_opening(column, 0.0, height, 0.0));
        // the words' own scale: the surah name's can be another
        let words = self.data().words.first().map(|w| w.line_index as usize);
        placed.zip(words).and_then(|(p, line)| p.get(line).map(|p| p.ky)).unwrap_or(1.0)
    }
}
