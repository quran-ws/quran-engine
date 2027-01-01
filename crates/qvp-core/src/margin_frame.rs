//! The ornament around the words of a mark in the margin, put together from the pieces of its
//! design ([`MarginFrame`]).
//!
//! A frame is as wide as the medallion the print has in its place, and wider only for words
//! that need it. The straight lines between its two ends take up its height, so no ornament
//! changes its shape.
//!
//! Lengths are in units of the design. A length in units of the lettering says so.
use crate::dress::Tf;
use qvp_format::ornaments::{Lettering, MarginFrame, MarginMark, MarginWindow, MarkKind, Outlines, BAR_LENGTH};
use qvp_format::{HAND_LOWER, HAND_UPPER};

/// The size of a margin mark, in units of the lettering: the width of the widest medallion, and
/// the height of the one for a quarter.
pub(crate) const MARK_SIZE: [f32; 2] = [34.4, 71.0];
/// The height of the medallion where a juz or a hizb begins.
const TALL_MARK: f32 = 110.5;

/// What a mark asks of the frame around it, in units of the lettering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Asked {
    /// The size of the medallion the print has there.
    size: [f32; 2],
    /// The size of the words. (0, 0) when the host writes them.
    words: [f32; 2],
    has_two_caps: bool,
    /// What the mark is: a print may set a juz in a round window, and a saktah in a box.
    kind: MarkKind,
}

impl Asked {
    /// What the mark `kind` asks, from its drawing in the lettering. Without one it is as big as
    /// the Hafs mushaf of 1441 AH has it.
    pub fn of(kind: MarkKind, drawing: Option<&MarginMark>) -> Asked {
        let is_tall = matches!(kind, MarkKind::Juz | MarkKind::Hizb);
        let printed = [MARK_SIZE[0], if is_tall { TALL_MARK } else { MARK_SIZE[1] }];
        match drawing {
            Some(m) => Asked { size: [m.width, m.height], words: m.words_size, has_two_caps: m.has_two_caps, kind },
            None => Asked { size: printed, words: [0.0; 2], has_two_caps: is_tall, kind },
        }
    }
}

/// A frame that fits one mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    /// Units of the lettering for each unit of the design.
    pub unit: f32,
    /// From the tip of the cap to the other end.
    pub length: f32,
    pub has_two_caps: bool,
    /// The round window between two caps, at its printed length: half the width and the height
    /// of the place for the words in it, in units of the design.
    pub round: Option<[f32; 2]>,
    /// A box with no ornament: the foot at both ends.
    pub is_box: bool,
    /// Drawn from the print's saktah plate, not from the frame around the other marks.
    pub is_plate: bool,
    /// The ornaments' hands where the print states them: [`HAND_UPPER`] and [`HAND_LOWER`] for
    /// those it mirrors left to right from the design's drawing, the others as drawn. `None`
    /// leaves the frame as the design puts it together.
    pub hand: Option<u8>,
}

/// The second caps of a frame that has its own for two ends.
fn paired_caps(f: &MarginFrame) -> Option<&MarginWindow> {
    f.window.as_deref().filter(|w| w.cap2.count > 0)
}

/// The round window of a frame that has one.
fn round(f: &MarginFrame) -> Option<&MarginWindow> {
    f.window.as_deref().filter(|w| w.ring.count > 0)
}

/// The smallest frame that is as big as the printed medallion and has room for the words.
/// `None` for a mark of no size.
pub(crate) fn around(f: &MarginFrame, asked: &Asked) -> Option<Fit> {
    let [half, ..] = f.text;
    let has_two_caps = asked.has_two_caps;
    if f.boxed & (1 << asked.kind as u16) != 0 {
        return boxed(f, asked);
    }
    let unit = (asked.size[0] / f.width).max(asked.words[0] / (2.0 * half));
    if let Some(w) = round(f).filter(|_| asked.kind == MarkKind::Juz && has_two_caps) {
        // The round window is as wide as the straight one and keeps its printed length, so it
        // makes no page's text smaller. Words that do not fit its circle take the straight one.
        if let Some(window) = in_circle(w.ring_place, asked.words, unit) {
            let length = w.ring_length;
            return (unit > 0.0 && unit.is_finite() && length.is_finite()).then_some(Fit {
                unit,
                length,
                has_two_caps,
                round: Some(window),
                is_box: false,
                is_plate: false,
                hand: None,
            });
        }
    }
    let top = above(f, has_two_caps);
    let shortest = f.cap_length + last_length(f, has_two_caps);
    let around_words = top + asked.words[1] / unit + below(f, has_two_caps);
    let length = shortest.max(asked.size[1] / unit).max(around_words);
    (unit > 0.0 && unit.is_finite() && length.is_finite()).then_some(Fit {
        unit,
        length,
        has_two_caps,
        round: None,
        is_box: false,
        is_plate: false,
        hand: None,
    })
}

/// A box with no ornament, as high as its words: it has no printed height of its own.
pub(crate) fn boxed(f: &MarginFrame, asked: &Asked) -> Option<Fit> {
    let unit = (asked.size[0] / f.width).max(asked.words[0] / (2.0 * f.text[0]));
    let length = (2.0 * f.foot_length).max(asked.words[1] / unit + 2.0 * f.text[2]);
    (unit > 0.0 && unit.is_finite() && length.is_finite()).then_some(Fit {
        unit,
        length,
        has_two_caps: false,
        round: None,
        is_box: true,
        is_plate: false,
        hand: None,
    })
}

/// The place for words of the size `words` in a round window, in units of the design: the largest
/// rectangle of their shape in the circle through the corners of `ring`, the rectangle that the
/// drawing gives. Without words it is `ring`. `None` when the words do not fit at `unit`.
fn in_circle([half, height]: [f32; 2], words: [f32; 2], unit: f32) -> Option<[f32; 2]> {
    let needed = words[0].hypot(words[1]);
    if needed <= 0.0 {
        return Some([half, height]);
    }
    let across = (2.0 * half).hypot(height);
    (needed <= across * unit).then(|| [words[0] * across / needed / 2.0, words[1] * across / needed])
}

/// How far the words stay off the tip of the cap.
fn above(f: &MarginFrame, has_two_caps: bool) -> f32 {
    match paired_caps(f) {
        Some(w) if has_two_caps => w.end,
        _ => f.text[1],
    }
}

/// The width of the widest mark of a lettering in this frame, in units of the lettering. It is
/// never less than that of a mark without a frame, so the frame alone makes no page smaller.
pub(crate) fn widest(f: &MarginFrame, lettering: Option<&Lettering>) -> f32 {
    let asked = |m: &MarginMark| Asked::of(m.kind, Some(m));
    let plate = f.plate_frame();
    let units = lettering.map_or(&[][..], |l| &l.marks).iter().filter_map(|m| {
        let f = plate.as_ref().filter(|_| m.kind == MarkKind::Saktah).unwrap_or(f);
        around(f, &asked(m)).map(|fit| fit.unit * f.width)
    });
    units.fold(widest_plain(lettering), f32::max)
}

/// The width of the widest medallion of a lettering without a frame, in units of the lettering:
/// as its print draws it, never less than that of the Hafs mushaf of 1441 AH.
pub(crate) fn widest_plain(lettering: Option<&Lettering>) -> f32 {
    lettering.map_or(&[][..], |l| &l.marks).iter().map(|m| m.width).fold(MARK_SIZE[0], f32::max)
}

/// The length of the piece at the lower end.
fn last_length(f: &MarginFrame, has_two_caps: bool) -> f32 {
    if has_two_caps {
        f.cap_length
    } else {
        f.foot_length
    }
}

/// How far the words stay off the lower end.
fn below(f: &MarginFrame, has_two_caps: bool) -> f32 {
    if has_two_caps {
        above(f, true)
    } else {
        f.text[2]
    }
}

impl Fit {
    /// The size of the artwork, in units of the lettering.
    pub fn size(&self, f: &MarginFrame) -> [f32; 2] {
        [f.width * self.unit, self.length * self.unit]
    }

    /// The free place for the words: `x0, y0, x1, y1` in units of the lettering, from the top left
    /// corner of the artwork.
    pub fn place(&self, f: &MarginFrame) -> [f32; 4] {
        let middle = f.width / 2.0;
        if let Some([half, height]) = self.round {
            let y = (self.length - height) / 2.0;
            return [middle - half, y, middle + half, y + height].map(|v| v * self.unit);
        }
        let [half, _, foot] = f.text;
        let (top, bottom) =
            if self.is_box { (foot, foot) } else { (above(f, self.has_two_caps), below(f, self.has_two_caps)) };
        [middle - half, top, middle + half, self.length - bottom].map(|v| v * self.unit)
    }

    /// Where the words of `mark` go in the frame, measured the same way. They stand halfway down
    /// the free place, and as far to one side as in the print, or as far as the place allows.
    pub fn words_at(&self, f: &MarginFrame, mark: &MarginMark) -> [f32; 2] {
        let [x0, y0, x1, y1] = self.place(f);
        let [w, h] = mark.words_size;
        let aside = mark.words_at[0] + (w - mark.width) / 2.0;
        let room = ((x1 - x0 - w) / 2.0).max(0.0);
        [(x0 + x1 - w) / 2.0 + aside.clamp(-room, room), (y0 + y1 - h) / 2.0]
    }

    /// Every piece of the frame and where it goes, from the tip of the cap.
    pub fn pieces(&self, f: &MarginFrame) -> Vec<(Outlines, Tf)> {
        let mut out = self.as_drawn(f);
        let Some(hand) = self.hand.filter(|_| !self.is_box) else { return out };
        // The design stands on its axis, so the sign of a piece's scale is its hand. A stated
        // hand is counted from the drawing, not from a pair of ends the design may mirror.
        let ends = [(HAND_UPPER, Some(0)), (HAND_LOWER, out.len().checked_sub(1).filter(|_| self.has_two_caps))];
        for (bit, at) in ends {
            if let Some((_, tf)) = at.and_then(|i| out.get_mut(i)) {
                tf.a = if hand & bit != 0 { -tf.a.abs() } else { tf.a.abs() };
            }
        }
        out
    }

    fn as_drawn(&self, f: &MarginFrame) -> Vec<(Outlines, Tf)> {
        let last = last_length(f, self.has_two_caps);
        let down = |y: f32, by: f32| Tf { d: by, f: y, ..Tf::IDENTITY };
        if self.is_box {
            let run = self.length - 2.0 * f.foot_length;
            let mut out = vec![(f.foot, down(f.foot_length, -1.0))];
            out.extend((run > 0.0).then(|| (f.bar, down(f.foot_length, run / BAR_LENGTH))));
            out.push((f.foot, down(self.length - f.foot_length, 1.0)));
            return out;
        }
        // A frame with two ends may have caps of its own, and they may be drawn mirrored.
        let pair = f.window.as_deref().filter(|w| self.has_two_caps && (w.cap2.count > 0 || self.round.is_some()));
        if let Some(w) = pair {
            let cap = if w.cap2.count > 0 { w.cap2 } else { f.cap };
            let hand = if w.is_paired { -1.0 } else { 1.0 };
            let at = |y: f32, by: f32| Tf { a: hand, ..down(y, by) };
            let middle = match self.round.is_some() {
                true => Some((w.ring, down(f.cap_length, 1.0))),
                false => {
                    // the straight lines start under the ornament, which has none of its own
                    let run = self.length - 2.0 * w.join;
                    (run > 0.0).then(|| (f.bar, down(w.join, run / BAR_LENGTH)))
                }
            };
            let mut out = vec![(cap, at(0.0, 1.0))];
            out.extend(middle);
            out.push((cap, at(self.length, -1.0)));
            return out;
        }
        let mut out = vec![(f.cap, Tf::IDENTITY)];
        let bar = self.length - f.cap_length - last;
        if bar > 0.0 {
            out.push((f.bar, down(f.cap_length, bar / BAR_LENGTH)));
        }
        out.push(match self.has_two_caps {
            true => (f.cap, down(self.length, -1.0)),
            false => (f.foot, down(self.length - last, 1.0)),
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qvp_format::testing::{ornament_set, LETTERING, MARGIN_FRAME};

    /// The numbers of the frame of the Hafs mushaf, without its pieces.
    fn hafs() -> MarginFrame {
        let text = [51.0, 177.5, 23.7];
        MarginFrame { width: 137.3, cap_length: 196.21, foot_length: 17.95, text, ..MarginFrame::default() }
    }
    fn asked(size: [f32; 2], words: [f32; 2], has_two_caps: bool) -> Asked {
        Asked { size, words, has_two_caps, kind: MarkKind::Sajdah }
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn a_frame_is_the_smallest_one_around_its_medallion_and_its_words() {
        let f = hafs();
        // the same numbers as the layout of `quran-assets` gives for these words
        let fit = around(&f, &asked([34.4, 0.0], [22.0, 18.0], true)).unwrap();
        assert!(near(fit.unit, 0.250546) && (fit.length - 426.843).abs() < 1e-2, "{fit:?}");
        let [w, h] = fit.size(&f);
        assert!(near(w, 34.4) && near(h, 106.944), "{w} x {h}");
        let [x0, y0, x1, y1] = fit.place(&f);
        assert!(near(x0, 4.4221) && near(y0, 44.4720) && near(x1 - x0, 25.5557) && near(y1 - y0, 18.0));
        // a taller medallion makes the walls longer, and nothing else
        let tall = around(&f, &asked([34.4, 110.5], [22.0, 18.0], true)).unwrap();
        assert!(near(tall.unit, fit.unit) && near(tall.size(&f)[1], 110.5));
        // words wider than their place make the whole frame bigger
        let wide = around(&f, &asked([34.4, 0.0], [30.0, 18.0], false)).unwrap();
        assert!(near(wide.unit, 30.0 / 102.0) && near(wide.place(&f)[2] - wide.place(&f)[0], 30.0));
        // no words at all leave the cap and the foot
        let bare = around(&f, &asked([34.4, 0.0], [0.0; 2], false)).unwrap();
        assert!(near(bare.length, 196.21 + 17.95), "{bare:?}");
        for size in [[0.0, 0.0], [0.0, 71.0], [f32::MAX, 71.0]] {
            assert!(around(&MarginFrame { width: 1e-9, ..hafs() }, &asked(size, [0.0; 2], false)).is_none());
        }
    }

    #[test]
    fn the_pieces_of_a_frame_meet() {
        let (set, f) = (ornament_set(), hafs());
        for has_two_caps in [true, false] {
            let fit = around(&f, &asked([34.4, 200.0], [22.0, 18.0], has_two_caps)).unwrap();
            let [(_, cap), (_, bar), (_, last)] = fit.pieces(&f)[..] else { panic!() };
            assert_eq!(cap, Tf::IDENTITY);
            assert_eq!(bar.f, f.cap_length);
            let end = bar.f + bar.d * BAR_LENGTH;
            let joint = if has_two_caps { last.d * f.cap_length + last.f } else { last.f };
            assert!(near(end, joint), "{end} {joint}");
            assert!(near(if has_two_caps { last.f } else { last.f + f.foot_length }, fit.length));
        }
        // a frame with no room between its ends has no walls to draw
        let f = set.ornaments[MARGIN_FRAME as usize].margin_frame().unwrap();
        let fit = around(f, &asked([34.0, 0.0], [0.0; 2], true)).unwrap();
        assert_eq!((fit.length, fit.pieces(f).len()), (2.0 * f.cap_length, 2));
    }

    #[test]
    fn a_frame_with_two_ends_takes_the_windows_of_its_print() {
        let window = MarginWindow {
            join: 636.152,
            end: 667.948,
            ring_place: [165.0, 298.08],
            ring_length: 1646.803,
            is_paired: true,
            cap2: Outlines { first: 0, count: 1 },
            ring: Outlines { first: 1, count: 1 },
        };
        let text = [181.0, 721.602, 41.731];
        let f = MarginFrame {
            width: 519.0,
            cap_length: 745.448,
            foot_length: 74.719,
            text,
            window: Some(Box::new(window)),
            ..MarginFrame::default()
        };
        let asked = |is_juz, has_two_caps| {
            let kind = if is_juz { MarkKind::Juz } else { MarkKind::Hizb };
            Asked { size: [34.4, 0.0], words: [22.0, 18.0], has_two_caps, kind }
        };
        // a juz: two caps with the round window between them, at the printed length
        let juz = around(&f, &asked(true, true)).unwrap();
        assert!(juz.round.is_some() && juz.length == 1646.803);
        let [(first, top), (ring, middle), (last, bottom)] = juz.pieces(&f)[..] else { panic!() };
        assert_eq!((first.first, ring.first, last.first), (0, 1, 0));
        assert_eq!(
            (top.a, top.d, middle.f, bottom.a, bottom.d, bottom.f),
            (-1.0, 1.0, 745.448, -1.0, -1.0, juz.length)
        );
        let [_, y0, _, y1] = juz.place(&f);
        // as wide as the straight window, and the words stand in the circle of the drawing's
        assert_eq!(juz.unit, 34.4 / 519.0);
        assert!(near(y0 + y1, juz.length * juz.unit) && (18.0..22.0).contains(&(y1 - y0)));
        let [x0, _, x1, _] = juz.place(&f);
        assert!(near((x1 - x0).hypot(y1 - y0), 330.0_f32.hypot(298.08) * juz.unit));
        // words too large for that circle: the straight window, no wider
        let large = around(&f, &Asked { words: [21.0, 26.0], ..asked(true, true) }).unwrap();
        assert!(large.round.is_none() && large.unit == juz.unit);
        // a hizb: the same caps, straight lines from where they leave them, and words between
        let kind = MarkKind::Hizb;
        let hizb = around(&f, &Asked { size: [34.4, 0.0], words: [22.0, 40.0], has_two_caps: true, kind }).unwrap();
        let [_, (_, bar), _] = hizb.pieces(&f)[..] else { panic!() };
        assert!(
            hizb.round.is_none() && near(bar.f, 636.152) && near(bar.f + bar.d * BAR_LENGTH, hizb.length - 636.152)
        );
        assert!(near(hizb.place(&f)[1], 667.948 * hizb.unit));
        // a stated hand is counted from the drawing, whatever the design does with its pair
        let ends = |hand| {
            let [(_, top), _, (_, bottom)] = Fit { hand, ..juz }.pieces(&f)[..] else { panic!() };
            (top.a, bottom.a)
        };
        assert_eq!(ends(None), (-1.0, -1.0));
        assert_eq!(ends(Some(0)), (1.0, 1.0));
        assert_eq!(ends(Some(HAND_UPPER)), (-1.0, 1.0));
        assert_eq!(ends(Some(HAND_UPPER | HAND_LOWER)), (-1.0, -1.0));
        // one end: the single cap and the foot, as before
        let quarter = around(&f, &asked(false, false)).unwrap();
        let [(cap, tf), _, (_, foot)] = quarter.pieces(&f)[..] else { panic!() };
        assert_eq!((cap, tf, foot.a), (f.cap, Tf::IDENTITY, 1.0));
        // a mark its print boxes: the foot at both ends, as high as the words, and no cap
        let boxed = MarginFrame { boxed: 1 << MarkKind::Saktah as u16, ..f.clone() };
        let saktah =
            around(&boxed, &Asked { words: [22.0, 30.0], kind: MarkKind::Saktah, ..asked(false, false) }).unwrap();
        let [(top, upper), (_, bar), (bottom, lower)] = saktah.pieces(&boxed)[..] else { panic!() };
        assert_eq!((top, bottom, upper.d, lower.d), (f.foot, f.foot, -1.0, 1.0));
        assert!(
            near(upper.f, f.foot_length) && near(bar.f, f.foot_length) && near(lower.f + f.foot_length, saktah.length)
        );
        let [_, y0, _, y1] = saktah.place(&boxed);
        assert!(near(y1 - y0, 30.0) && near(y0, f.text[2] * saktah.unit));
    }

    #[test]
    fn words_stand_in_the_middle_and_as_far_aside_as_there_is_room() {
        let set = ornament_set();
        let f = set.ornaments[MARGIN_FRAME as usize].margin_frame().unwrap();
        let mark = &set.ornaments[LETTERING as usize].lettering().unwrap().marks[0];
        let fit = around(f, &Asked::of(mark.kind, Some(mark))).unwrap();
        let [x0, y0, x1, y1] = fit.place(f);
        let at = |x: f32, w: f32| {
            let m = MarginMark { words_at: [x, 0.0], words_size: [w, 16.0], ..mark.clone() };
            fit.words_at(f, &m)
        };
        // 20 units of words in a medallion of 34, one to the left of its middle
        let [x, y] = at(6.0, 20.0);
        assert!(near(x + 10.0, (x0 + x1) / 2.0 - 1.0) && near(y + 8.0, (y0 + y1) / 2.0), "{x} {y}");
        assert!(near(at(0.0, 20.0)[0], x0) && near(at(30.0, 20.0)[0], x1 - 20.0));
        // words that fill the place cannot stand aside
        assert!(near(at(0.0, x1 - x0)[0], x0));
    }

    #[test]
    fn a_mark_without_a_drawing_has_the_size_of_the_print() {
        let f = hafs();
        for (kind, has_two_caps, height) in [(MarkKind::Juz, true, 110.5), (MarkKind::Sajdah, false, 71.0)] {
            let fit = around(&f, &Asked::of(kind, None)).unwrap();
            assert!(fit.has_two_caps == has_two_caps && near(fit.size(&f)[1], height), "{kind:?}: {fit:?}");
        }
        assert_eq!(widest(&f, None), MARK_SIZE[0]);
    }
}
